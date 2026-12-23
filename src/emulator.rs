use std::fs;
use std::path::PathBuf;

use crate::avd::{AVD_NAME, Avd, memory_mb};
use crate::device::Device;
use crate::doctor::{Check, Problem, program_version};
use crate::engine::{Engine, EngineKind, LaunchSpec, Provision, Screen, Started, Status, Wording};
use crate::failure::Failure;
use crate::host::Host;
use crate::os::Os;
use crate::process::TrackedProcess;
use crate::sdk::AndroidSdk;
use crate::shell::Shell;
use crate::tier::{Profile, Tier};
use crate::wait::WaitPolicy;

const SERIAL: &str = "emulator-5580";
const CONSOLE_PORT: &str = "5580";
const DEVICE_PROFILE: &str = "pixel";
const IDENTITY: &[[&str; 2]] = &[["-avd", AVD_NAME], ["-port", CONSOLE_PORT]];
const HEADLESS_FLAG: &str = "-no-window";

const BLOAT_PACKAGES: [&str; 44] = [
    "com.google.android.youtube",
    "com.google.android.apps.youtube.music",
    "com.google.android.apps.maps",
    "com.google.android.apps.photos",
    "com.google.android.apps.messaging",
    "com.google.android.dialer",
    "com.google.android.gm",
    "com.google.android.apps.docs",
    "com.google.android.videos",
    "com.google.android.calendar",
    "com.google.android.apps.wellbeing",
    "com.google.android.googlequicksearchbox",
    "com.google.android.apps.tachyon",
    "com.google.android.projection.gearhead",
    "com.android.bluetooth",
    "com.google.android.ims",
    "com.android.service.ims",
    "com.android.service.ims.presence",
    "com.google.android.apps.wallpaper",
    "com.google.android.apps.wallpaper.nexus",
    "com.breel.wallpapers18",
    "com.android.wallpaper.livepicker",
    "com.android.dreams.basic",
    "com.android.egg",
    "com.android.dialer",
    "com.android.contacts",
    "com.android.camera2",
    "com.google.android.deskclock",
    "com.android.printspooler",
    "com.google.android.printservice.recommendation",
    "com.android.bips",
    "com.google.android.tts",
    "com.google.android.markup",
    "com.google.android.feedback",
    "com.google.android.soundpicker",
    "com.android.musicfx",
    "com.google.android.apps.restore",
    "com.google.android.apps.pixelmigrate",
    "com.android.stk",
    "com.android.emergency",
    "com.android.cellbroadcastreceiver",
    "com.google.android.cellbroadcastreceiver",
    "com.android.traceur",
    "org.chromium.webview_shell",
];

const WORDING: Wording = Wording {
    started: "Emulator started",
    crashed: "The emulator stopped while starting.",
    exited: "Stopped. Run featherdroid up to start it.",
    shut_down: "Android is shut down. Your data is still in the featherdroid virtual device.",
};

pub fn abi_for(arch: &str) -> &'static str {
    if arch == "aarch64" {
        "arm64-v8a"
    } else {
        "x86_64"
    }
}

fn vcpus(host_cores: usize) -> usize {
    host_cores.saturating_sub(2).clamp(2, 4)
}

pub struct Installation {
    pub os: Os,
    pub abi: &'static str,
    pub sdk: AndroidSdk,
    pub avd: Avd,
    pub state_directory: PathBuf,
}

pub struct EmulatorEngine<'a> {
    shell: &'a dyn Shell,
    os: Os,
    abi: &'static str,
    sdk: AndroidSdk,
    avd: Avd,
    process: TrackedProcess<'a>,
    shutdown: WaitPolicy,
}

impl<'a> EmulatorEngine<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        installation: Installation,
        shutdown: WaitPolicy,
    ) -> EmulatorEngine<'a> {
        EmulatorEngine {
            shell,
            os: installation.os,
            abi: installation.abi,
            sdk: installation.sdk,
            avd: installation.avd,
            process: TrackedProcess::new(shell, installation.state_directory, "emulator", IDENTITY),
            shutdown,
        }
    }

    fn graphics(&self, host: &Host) -> &'static str {
        if self.os == Os::MacOs || host.accelerated_gpu() {
            "host"
        } else {
            "swiftshader_indirect"
        }
    }

    fn scrcpy_install(&self) -> &'static str {
        match self.os {
            Os::MacOs => "brew install scrcpy",
            Os::Linux => "sudo apt install scrcpy",
        }
    }

    fn command(&self, name: &str) -> String {
        if EngineKind::default_for(self.os) == EngineKind::Emulator {
            format!("featherdroid {name}")
        } else {
            format!("featherdroid {name} --engine emulator")
        }
    }

    fn not_running(&self) -> Failure {
        Failure(format!(
            "Android is not running. Run this first: {}",
            self.command("up")
        ))
    }

    fn environment(&self) -> [String; 3] {
        let root = self.sdk.root().display();
        [
            format!("ANDROID_HOME={root}"),
            format!("ANDROID_SDK_ROOT={root}"),
            format!("ANDROID_AVD_HOME={}", self.avd.home().display()),
        ]
    }

    fn run_with_environment(&self, program: &str, args: &[&str]) -> Vec<String> {
        self.environment()
            .into_iter()
            .chain([program.to_string()])
            .chain(args.iter().map(|arg| arg.to_string()))
            .collect()
    }

    fn launch(&self, host: &Host, spec: &LaunchSpec, profile: &Profile) -> Result<(), Failure> {
        let memory = memory_mb(profile).to_string();
        let cores = vcpus(host.cores).to_string();
        let mut flags = vec![
            "-avd",
            AVD_NAME,
            "-port",
            CONSOLE_PORT,
            "-no-audio",
            "-no-boot-anim",
            "-camera-back",
            "none",
            "-camera-front",
            "none",
            "-no-metrics",
            "-no-location-ui",
            "-no-passive-gps",
            "-gpu",
            self.graphics(host),
            "-no-sim",
            "-memory",
            &memory,
            "-cores",
            &cores,
        ];
        if spec.headless {
            flags.push(HEADLESS_FLAG);
        }
        let args = self.run_with_environment(&self.sdk.emulator().display().to_string(), &flags);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.process.launch("env", &args)
    }

    fn exited(&self) -> bool {
        self.shutdown.until(|| self.process.running().is_none())
    }

    fn system_image(&self) -> String {
        format!(
            "system-images;android-30;google_apis_playstore;{}",
            self.abi
        )
    }

    fn missing_sdkmanager(&self) -> Failure {
        let fix = match self.os {
            Os::MacOs => "brew install --cask android-commandlinetools temurin".to_string(),
            Os::Linux => format!(
                "install the Android command-line tools into {}/cmdline-tools/latest, or set ANDROID_HOME",
                self.sdk.root().display()
            ),
        };
        Failure(format!(
            "sdkmanager not found at {}\nFix: {fix}",
            self.sdk.sdkmanager().display()
        ))
    }

    fn install_packages(&self) -> Result<(), Failure> {
        let sdkmanager = self.sdk.sdkmanager();
        if !sdkmanager.is_file() {
            return Err(self.missing_sdkmanager());
        }
        let sdkmanager = sdkmanager.display().to_string();
        let sdk_root = format!("--sdk_root={}", self.sdk.root().display());
        for package in ["platform-tools", "emulator", &self.system_image()] {
            self.shell
                .run_attached(&sdkmanager, &[&sdk_root, package])?;
        }
        Ok(())
    }

    fn create_virtual_device(&self) -> Result<(), Failure> {
        if self.avd.exists() {
            println!("The {AVD_NAME} virtual device already exists.");
            return Ok(());
        }
        fs::create_dir_all(self.avd.home()).map_err(|error| {
            Failure(format!(
                "Could not create {}: {error}",
                self.avd.home().display()
            ))
        })?;
        let image = self.system_image();
        let create = [
            "create",
            "avd",
            "--name",
            AVD_NAME,
            "--package",
            &image,
            "--device",
            DEVICE_PROFILE,
        ];
        let args = self.run_with_environment(&self.sdk.avdmanager().display().to_string(), &create);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.shell.run_attached("env", &args).map_err(|failure| {
            Failure(format!(
                "{failure}\nIf Java is missing: brew install --cask temurin"
            ))
        })?;
        if self.avd.exists() {
            Ok(())
        } else {
            Err(Failure(format!(
                "avdmanager did not create the virtual device in {}",
                self.avd.home().display()
            )))
        }
    }

    fn file_check(&self, name: &'static str, present: bool, location: String) -> Check {
        Check {
            name,
            required: true,
            outcome: if present {
                Ok(location)
            } else {
                Err(Problem {
                    reason: format!("not found at {location}"),
                    fix: self.command("setup"),
                })
            },
        }
    }
}

impl Engine for EmulatorEngine<'_> {
    fn start(&self, host: &Host, spec: &LaunchSpec) -> Result<Started, Failure> {
        if spec.image.is_some() || spec.port.is_some() {
            return Err(Failure(
                "--image and --port apply to the redroid engine only.".into(),
            ));
        }
        if self.process.running().is_some() {
            return Ok(Started::Reused);
        }
        if !self.avd.exists() {
            return Err(Failure(format!(
                "The {AVD_NAME} virtual device does not exist. Run: {}",
                self.command("setup")
            )));
        }
        let profile = spec.profile();
        self.avd.configure(&profile, vcpus(host.cores))?;
        let adb = self.sdk.adb().display().to_string();
        self.shell.run(&adb, &["start-server"])?;
        self.launch(host, spec, &profile)?;
        Ok(Started::Created)
    }

    fn stop(&self) -> Result<bool, Failure> {
        let Some(running) = self.process.running() else {
            self.process.forget();
            return Ok(false);
        };
        let adb = self.sdk.adb().display().to_string();
        let asked = self
            .shell
            .capture(&adb, &["-s", SERIAL, "emu", "kill"])
            .is_ok_and(|output| output.success);
        let mut stopped = asked && self.exited();
        for signal in ["-TERM", "-KILL"] {
            if !stopped {
                self.process.signal(running.pid, signal);
                stopped = self.exited();
            }
        }
        if !stopped {
            return Err(Failure(format!(
                "Could not stop the emulator (pid {}).",
                running.pid
            )));
        }
        self.process.forget();
        Ok(true)
    }

    fn status(&self) -> Result<Status, Failure> {
        Ok(if self.process.running().is_some() {
            Status::Running
        } else if self.avd.exists() {
            Status::Exited
        } else {
            Status::Absent
        })
    }

    fn device(&self) -> Result<Device<'_>, Failure> {
        if self.process.running().is_none() {
            return Err(self.not_running());
        }
        Ok(Device::local(
            self.shell,
            SERIAL.to_string(),
            self.sdk.adb().display().to_string(),
        ))
    }

    fn screen(&self) -> Result<Screen<'_>, Failure> {
        let running = self.process.running().ok_or_else(|| self.not_running())?;
        if !running.has_flag(HEADLESS_FLAG) {
            return Ok(Screen::Window);
        }
        Ok(Screen::Mirror {
            device: self.device()?,
            install_hint: self.scrcpy_install(),
        })
    }

    fn tune(&self, device: &Device<'_>) {
        for package in BLOAT_PACKAGES {
            let _ = device.disable_package(package);
        }
    }

    fn diagnostics(&self) -> String {
        format!(
            "Emulator log ({}):\n{}",
            self.process.log_path().display(),
            self.process.log_tail().trim_end()
        )
    }

    fn wording(&self) -> &'static Wording {
        &WORDING
    }
}

impl Provision for EmulatorEngine<'_> {
    fn default_tier(&self, _host: &Host) -> Tier {
        Tier::Game
    }

    fn requirements(&self, _host: &Host) -> Vec<Check> {
        let emulator = self.sdk.emulator();
        let adb = self.sdk.adb().display().to_string();
        let setup = self.command("setup");
        vec![
            self.file_check(
                "emulator",
                emulator.is_file(),
                emulator.display().to_string(),
            ),
            Check {
                name: "adb",
                required: true,
                outcome: program_version(self.shell, &adb, "version", &setup),
            },
            self.file_check(
                "virtual device",
                self.avd.exists(),
                self.avd.home().display().to_string(),
            ),
        ]
    }

    fn extras(&self) -> Vec<Check> {
        vec![Check {
            name: "scrcpy",
            required: false,
            outcome: program_version(self.shell, "scrcpy", "--version", self.scrcpy_install()),
        }]
    }

    fn summary(&self, host: &Host) -> String {
        format!(
            "RAM {} MB, {} cores -> tier {}, graphics {}",
            host.mem_mb,
            host.cores,
            self.default_tier(host).name(),
            self.graphics(host)
        )
    }

    fn setup(&self) -> Result<(), Failure> {
        self.install_packages()?;
        self.create_virtual_device()?;
        println!("Setup is done. Start Android with: {}", self.command("up"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeMac, host};

    const EMULATOR_ARGS: &str = "-avd featherdroid -port 5580 -no-audio -no-boot-anim \
        -camera-back none -camera-front none -no-metrics -no-location-ui -no-passive-gps \
        -gpu host -no-sim -memory 2048 -cores 4";

    fn game() -> LaunchSpec {
        LaunchSpec {
            tier: Tier::Game,
            image: None,
            port: None,
            headless: false,
            memory: None,
        }
    }

    fn strong_host() -> Host {
        Host {
            cores: 10,
            ..host()
        }
    }

    fn graphics_on(os: Os, host: &Host) -> String {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        mac.engine_on(os, &shell).start(host, &game()).unwrap();
        let launch = shell.calls_starting_with("spawn ").remove(0);
        let mut words = launch.split_whitespace().skip_while(|word| *word != "-gpu");
        words.nth(1).unwrap().to_string()
    }

    #[test]
    fn start_configures_the_device_and_launches_the_emulator() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);

        let started = engine.start(&strong_host(), &game()).unwrap();

        assert_eq!(started, Started::Created);
        assert_eq!(engine.status().unwrap(), Status::Running);
        let root = mac.sdk_root();
        assert_eq!(
            shell.calls_starting_with("spawn "),
            [format!(
                "spawn env ANDROID_HOME={root} ANDROID_SDK_ROOT={root} ANDROID_AVD_HOME={} \
                 {root}/emulator/emulator {EMULATOR_ARGS}",
                mac.avd_home()
            )]
        );
        assert!(mac.config().contains("hw.cpu.ncore=4\n"));
        assert!(mac.config().contains("hw.lcd.width=640\n"));
    }

    #[test]
    fn cores_stay_between_two_and_four() {
        assert_eq!(vcpus(1), 2);
        assert_eq!(vcpus(4), 2);
        assert_eq!(vcpus(5), 3);
        assert_eq!(vcpus(12), 4);
    }

    #[test]
    fn graphics_follow_the_system_and_the_gpu() {
        let accelerated = Host {
            gpu_driver: Some("amdgpu".into()),
            ..host()
        };

        assert_eq!(graphics_on(Os::MacOs, &host()), "host");
        assert_eq!(graphics_on(Os::Linux, &accelerated), "host");
        assert_eq!(graphics_on(Os::Linux, &host()), "swiftshader_indirect");
    }

    #[test]
    fn the_adb_server_is_up_before_the_emulator_boots() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();

        mac.engine(&shell).start(&host(), &game()).unwrap();

        let calls = shell.calls();
        let server = calls
            .iter()
            .position(|call| call.ends_with("adb start-server"));
        let launch = calls.iter().position(|call| call.starts_with("spawn "));
        assert!(server.is_some() && server < launch, "{calls:?}");
    }

    #[test]
    fn a_running_emulator_is_reused() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);

        engine.start(&host(), &game()).unwrap();
        let second = engine.start(&host(), &game()).unwrap();

        assert_eq!(second, Started::Reused);
        assert_eq!(shell.calls_starting_with("spawn ").len(), 1);
    }

    #[test]
    fn a_dead_process_behind_the_pid_file_is_replaced() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);
        engine.start(&host(), &game()).unwrap();
        mac.emulator.die();

        assert_eq!(engine.status().unwrap(), Status::Exited);
        assert_eq!(engine.start(&host(), &game()).unwrap(), Started::Created);
        assert_eq!(shell.calls_starting_with("spawn ").len(), 2);
    }

    #[test]
    fn a_reused_pid_is_neither_trusted_nor_killed() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);
        engine.start(&host(), &game()).unwrap();
        mac.emulator
            .replace_with("qemu-system-aarch64 -avd Pixel_8 -port 5580");

        assert_eq!(engine.status().unwrap(), Status::Exited);
        assert!(!engine.stop().unwrap());
        assert!(shell.calls_starting_with("kill").is_empty());
    }

    #[test]
    fn only_a_headless_emulator_needs_a_mirror() {
        for headless in [false, true] {
            let mac = FakeMac::ready();
            let shell = mac.emulator.shell();
            let engine = mac.engine(&shell);
            let spec = LaunchSpec { headless, ..game() };
            engine.start(&host(), &spec).unwrap();

            let screen = engine.screen().unwrap();

            assert_eq!(matches!(screen, Screen::Mirror { .. }), headless);
            assert_eq!(
                shell.calls_starting_with("spawn ")[0].ends_with(" -no-window"),
                headless
            );
        }
    }

    #[test]
    fn stop_asks_the_emulator_to_quit_and_keeps_the_device() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);
        engine.start(&host(), &game()).unwrap();

        assert!(engine.stop().unwrap());
        assert!(!engine.stop().unwrap());

        let adb = format!("{}/platform-tools/adb", mac.sdk_root());
        assert_eq!(
            shell.calls_starting_with(&adb),
            [
                format!("{adb} start-server"),
                format!("{adb} -s emulator-5580 emu kill")
            ]
        );
        assert!(shell.calls_starting_with("kill").is_empty());
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn stop_kills_an_emulator_that_ignores_the_request() {
        let mac = FakeMac::ready();
        mac.emulator.ignore_quit_requests();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);
        engine.start(&host(), &game()).unwrap();

        assert!(engine.stop().unwrap());

        assert_eq!(shell.calls_starting_with("kill"), ["kill -TERM 4242"]);
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn redroid_options_are_rejected_before_launching() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let spec = LaunchSpec {
            port: Some(5599),
            ..game()
        };

        let failure = mac.engine(&shell).start(&host(), &spec).unwrap_err();

        assert!(failure.0.contains("redroid engine only"), "{failure}");
        assert!(shell.calls().is_empty());
    }

    #[test]
    fn start_without_a_virtual_device_points_to_setup() {
        let mac = FakeMac::with_tools();
        let shell = mac.emulator.shell();

        let failure = mac.engine(&shell).start(&host(), &game()).unwrap_err();

        assert!(failure.0.ends_with("featherdroid setup"), "{failure}");
        assert!(shell.calls_starting_with("spawn ").is_empty());
    }

    #[test]
    fn setup_installs_packages_and_creates_the_device_once() {
        let mac = FakeMac::with_tools();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);

        engine.setup().unwrap();
        engine.setup().unwrap();

        let root = mac.sdk_root();
        let sdkmanager = format!("{root}/cmdline-tools/latest/bin/sdkmanager --sdk_root={root}");
        let installs = shell.calls_starting_with(&sdkmanager);
        assert_eq!(
            installs[..3],
            [
                format!("{sdkmanager} platform-tools"),
                format!("{sdkmanager} emulator"),
                format!("{sdkmanager} system-images;android-30;google_apis_playstore;arm64-v8a"),
            ]
        );
        let creations = shell.calls_starting_with("env ");
        assert_eq!(creations.len(), 1);
        assert!(creations[0].ends_with(
            "avdmanager create avd --name featherdroid \
             --package system-images;android-30;google_apis_playstore;arm64-v8a --device pixel"
        ));
    }

    #[test]
    fn setup_without_command_line_tools_names_the_fix() {
        let mac = FakeMac::empty();
        let shell = mac.emulator.shell();

        let failure = mac.engine(&shell).setup().unwrap_err();

        assert!(
            failure
                .0
                .contains("brew install --cask android-commandlinetools temurin"),
            "{failure}"
        );
        assert!(shell.calls().is_empty());
    }

    #[test]
    fn the_system_image_matches_the_processor() {
        assert_eq!(abi_for("aarch64"), "arm64-v8a");
        assert_eq!(abi_for("x86_64"), "x86_64");
    }

    #[test]
    fn tuning_disables_bloat_but_keeps_essentials() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();
        let engine = mac.engine(&shell);
        engine.start(&host(), &game()).unwrap();

        engine.tune(&engine.device().unwrap());

        let disabled: Vec<String> = shell
            .calls()
            .iter()
            .filter_map(|call| call.split_once("pm disable-user --user 0 "))
            .map(|(_, package)| package.to_string())
            .collect();
        assert_eq!(disabled, BLOAT_PACKAGES);
        for essential in ["vending", "gms", "chrome", "inputmethod", "launcher"] {
            assert!(
                disabled.iter().all(|package| !package.contains(essential)),
                "{essential}"
            );
        }
    }
}
