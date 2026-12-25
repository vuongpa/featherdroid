use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Instant;

use crate::emulator::Installation;
use crate::emulator::avd::{AVD_NAME, memory_mb};
use crate::emulator::process::TrackedProcess;
use crate::emulator::settings::{Graphics, Settings};
use crate::emulator::trim;
use crate::engine::{Engine, LaunchSpec, Started, Status, Wording};
use crate::failure::Failure;
use crate::shell::Shell;
use crate::tier::Profile;
use crate::up::BootPolicy;

const SERIAL: &str = "emulator-5580";
const CONSOLE_PORT: &str = "5580";
const IDENTITY: &[[&str; 2]] = &[["-avd", AVD_NAME], ["-port", CONSOLE_PORT]];
const SHARE_SCREEN: &str = "-share-vid";
const STAY_IN_BACKGROUND: &str = "QT_MAC_DISABLE_FOREGROUND_APPLICATION_TRANSFORM=1";
pub const SHARED_SCREEN: &str = "videmulator5580";
pub const CONSOLE_ADDRESS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 5580);
const NOT_RUNNING: &str = "Android is not running. Start it with: featherdroid up --game";

static WORDING: Wording = Wording {
    created: "Emulator started",
    stopped_while_starting: "The emulator stopped while starting.",
    stopped_status: "Stopped. Run featherdroid up --game to start it again.",
    shut_down: "Android is shut down. Your data is still in the featherdroid virtual device.",
    mirror_install: "brew install scrcpy (macOS) or sudo apt install scrcpy (Linux)",
    setup_usage: "download the Android Emulator and create the virtual device",
    screen_hint: "The game screen is the emulator window.",
    reused: "The emulator is already running, reusing it. To change settings, run featherdroid down --game, then featherdroid up --game.",
};

fn vcpus(host_cores: usize) -> usize {
    host_cores.saturating_sub(2).clamp(2, 4)
}

fn gpu_mode(graphics: Graphics, mac: bool) -> &'static str {
    match graphics {
        Graphics::Gpu if mac => "host",
        Graphics::Gpu => "auto",
        Graphics::Software => "swiftshader_indirect",
    }
}

pub struct EmulatorEngine<'a> {
    shell: &'a dyn Shell,
    installation: Installation,
    process: TrackedProcess<'a>,
    shutdown: BootPolicy,
    viewer: Option<PathBuf>,
}

impl<'a> EmulatorEngine<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        installation: Installation,
        shutdown: BootPolicy,
    ) -> EmulatorEngine<'a> {
        let state = installation.state_directory.clone();
        EmulatorEngine {
            shell,
            installation,
            process: TrackedProcess::new(shell, state, "emulator", IDENTITY),
            shutdown,
            viewer: None,
        }
    }

    pub fn sharing_screen(mut self, viewer: &Path) -> EmulatorEngine<'a> {
        self.viewer = Some(viewer.to_path_buf());
        self
    }

    fn discard_stale_screen(&self) -> Result<(), Failure> {
        if let Some(viewer) = &self.viewer {
            let viewer = viewer.display().to_string();
            self.shell.run(&viewer, &["--discard", SHARED_SCREEN])?;
        }
        Ok(())
    }

    fn launch(&self, profile: &Profile, cores: usize, graphics: Graphics) -> Result<(), Failure> {
        let sdk = &self.installation.sdk;
        let root = sdk.root().display();
        let environment = [
            format!("ANDROID_HOME={root}"),
            format!("ANDROID_SDK_ROOT={root}"),
            format!(
                "ANDROID_AVD_HOME={}",
                self.installation.avd.home().display()
            ),
        ];
        let emulator = sdk.emulator().display().to_string();
        let memory = memory_mb(profile).to_string();
        let cores = cores.to_string();
        let graphics = gpu_mode(graphics, self.installation.mac);
        let mut args: Vec<&str> = environment.iter().map(String::as_str).collect();
        if self.viewer.is_some() && self.installation.mac {
            args.push(STAY_IN_BACKGROUND);
        }
        args.extend([
            emulator.as_str(),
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
            "-no-sim",
            "-gpu",
            graphics,
            "-memory",
            &memory,
            "-cores",
            &cores,
        ]);
        if self.viewer.is_some() {
            let hidden = if self.installation.mac {
                "-qt-hide-window"
            } else {
                "-no-window"
            };
            args.extend([hidden, SHARE_SCREEN]);
        }
        self.process.launch("env", &args)
    }

    fn exited(&self) -> bool {
        let began = Instant::now();
        loop {
            if self.process.running().is_none() {
                return true;
            }
            if began.elapsed() >= self.shutdown.deadline {
                return false;
            }
            thread::sleep(self.shutdown.interval);
        }
    }
}

impl Engine for EmulatorEngine<'_> {
    fn start(&self, spec: &LaunchSpec) -> Result<Started, Failure> {
        if self.process.running().is_some() {
            if self.viewer.is_none() || self.process.runs_with(SHARE_SCREEN) {
                return Ok(Started::Reused);
            }
            self.stop()?;
        }
        if !self.installation.avd.exists() {
            return Err(Failure(format!(
                "The {AVD_NAME} virtual device does not exist. Run: featherdroid setup --game"
            )));
        }
        let settings = Settings::load(&self.installation.state_directory);
        let profile = settings.apply(spec.profile());
        let cores = vcpus(spec.host.cores);
        self.installation.avd.configure(&profile, cores)?;
        self.shell.run("adb", &["start-server"])?;
        self.discard_stale_screen()?;
        self.launch(&profile, cores, settings.graphics)?;
        Ok(Started::Created)
    }

    fn stop(&self) -> Result<bool, Failure> {
        let Some(pid) = self.process.running() else {
            self.process.forget();
            return Ok(false);
        };
        let asked = self
            .shell
            .capture("adb", &["-s", SERIAL, "emu", "kill"])
            .is_ok_and(|output| output.success);
        let mut stopped = asked && self.exited();
        for signal in ["-TERM", "-KILL"] {
            if !stopped {
                self.process.signal(pid, signal);
                stopped = self.exited();
            }
        }
        if !stopped {
            return Err(Failure(format!("Could not stop the emulator (pid {pid}).")));
        }
        self.process.forget();
        Ok(true)
    }

    fn status(&self) -> Result<Status, Failure> {
        Ok(if self.process.running().is_some() {
            Status::Running
        } else if self.installation.avd.exists() {
            Status::Exited
        } else {
            Status::Absent
        })
    }

    fn adb_serial(&self) -> Result<String, Failure> {
        if self.process.running().is_none() {
            return Err(Failure(NOT_RUNNING.to_string()));
        }
        Ok(SERIAL.to_string())
    }

    fn diagnostics(&self) -> String {
        format!(
            "Emulator log ({}):\n{}",
            self.process.log_path().display(),
            self.process.log_tail().trim_end()
        )
    }

    fn boot_commands(&self) -> &'static [&'static [&'static str]] {
        trim::BOOT_COMMANDS
    }

    fn wording(&self) -> &'static Wording {
        &WORDING
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Status;
    use crate::testing::{FakeSdk, game};

    const EMULATOR_ARGS: &str = "-avd featherdroid -port 5580 -no-audio -no-boot-anim \
        -camera-back none -camera-front none -no-metrics -no-location-ui -no-passive-gps \
        -no-sim -gpu host -memory 2048 -cores 4";

    #[test]
    fn start_configures_the_device_and_launches_the_emulator() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell);

        let started = engine.start(&game(10, None)).unwrap();

        assert_eq!(started, Started::Created);
        assert_eq!(engine.status().unwrap(), Status::Running);
        let root = sdk.root();
        assert_eq!(
            shell.calls_starting_with("spawn "),
            [format!(
                "spawn env ANDROID_HOME={root} ANDROID_SDK_ROOT={root} ANDROID_AVD_HOME={} \
                 {root}/emulator/emulator {EMULATOR_ARGS}",
                sdk.avd_home()
            )]
        );
        assert!(sdk.config().contains("hw.cpu.ncore=4\n"));
        assert!(sdk.config().contains("hw.lcd.width=640\n"));
    }

    #[test]
    fn a_shared_screen_hides_the_emulator_window_and_drops_the_stale_frames_first() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell).sharing_screen(Path::new("/app/viewer"));

        engine.start(&game(4, None)).unwrap();
        let second = engine.start(&game(4, None)).unwrap();

        assert_eq!(second, Started::Reused);
        let calls = shell.calls();
        let discard = calls
            .iter()
            .position(|call| call == "/app/viewer --discard videmulator5580");
        let launch = calls.iter().position(|call| call.starts_with("spawn "));
        assert!(discard.is_some() && discard < launch, "{calls:?}");
        assert!(
            shell.calls_starting_with("spawn ")[0].ends_with(" -qt-hide-window -share-vid"),
            "{calls:?}"
        );
        assert!(
            shell.calls_starting_with("spawn ")[0]
                .contains(" QT_MAC_DISABLE_FOREGROUND_APPLICATION_TRANSFORM=1 "),
            "{calls:?}"
        );
    }

    #[test]
    fn an_emulator_with_its_own_window_is_restarted_to_share_its_screen() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        sdk.engine(&shell).start(&game(4, None)).unwrap();

        let started = sdk
            .engine(&shell)
            .sharing_screen(Path::new("/app/viewer"))
            .start(&game(4, None))
            .unwrap();

        assert_eq!(started, Started::Created);
        let launches = shell.calls_starting_with("spawn ");
        assert!(launches[1].ends_with(" -share-vid"), "{launches:?}");
        assert!(shell.calls().iter().any(|call| call.ends_with("emu kill")));
    }

    #[test]
    fn a_memory_override_reaches_the_device_and_the_emulator() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();

        sdk.engine(&shell).start(&game(4, Some(3072))).unwrap();

        assert!(sdk.config().contains("hw.ramSize=3072\n"));
        assert!(shell.calls_starting_with("spawn ")[0].contains(" -memory 3072 "));
    }

    #[test]
    fn saved_settings_reach_the_device_and_the_emulator() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        Settings {
            width: 1280,
            height: 720,
            fps: 60,
            graphics: Graphics::Software,
        }
        .save(&sdk.state())
        .unwrap();

        sdk.engine(&shell).start(&game(4, None)).unwrap();

        for line in [
            "hw.lcd.width=1280",
            "hw.lcd.height=720",
            "hw.lcd.density=240",
            "hw.lcd.vsync=60",
            "skin.name=1280x720",
        ] {
            assert!(sdk.config().contains(&format!("{line}\n")), "{line}");
        }
        assert!(shell.calls_starting_with("spawn ")[0].contains(" -gpu swiftshader_indirect "));
    }

    #[test]
    fn cores_stay_between_two_and_four() {
        assert_eq!([1, 4, 5, 12].map(vcpus), [2, 2, 3, 4]);
    }

    #[test]
    fn the_adb_server_is_up_before_the_emulator_boots() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();

        sdk.engine(&shell).start(&game(4, None)).unwrap();

        let calls = shell.calls();
        let server = calls.iter().position(|call| call == "adb start-server");
        let launch = calls.iter().position(|call| call.starts_with("spawn "));
        assert!(server.is_some() && server < launch, "{calls:?}");
    }

    #[test]
    fn a_running_emulator_is_reused() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell);

        engine.start(&game(4, None)).unwrap();
        let second = engine.start(&game(4, None)).unwrap();

        assert_eq!(second, Started::Reused);
        assert_eq!(shell.calls_starting_with("spawn ").len(), 1);
    }

    #[test]
    fn a_dead_process_behind_the_pid_file_is_replaced() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell);
        engine.start(&game(4, None)).unwrap();
        sdk.die();

        assert_eq!(engine.status().unwrap(), Status::Exited);
        assert_eq!(engine.start(&game(4, None)).unwrap(), Started::Created);
        assert_eq!(shell.calls_starting_with("spawn ").len(), 2);
    }

    #[test]
    fn a_reused_pid_is_neither_trusted_nor_killed() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell);
        engine.start(&game(4, None)).unwrap();
        sdk.replace_with("qemu-system-aarch64 -avd Pixel_8 -port 5580");

        assert_eq!(engine.status().unwrap(), Status::Exited);
        assert!(!engine.stop().unwrap());
        assert!(shell.calls_starting_with("kill").is_empty());
    }

    #[test]
    fn stop_asks_the_emulator_to_quit_and_keeps_the_device() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell);
        engine.start(&game(4, None)).unwrap();

        assert!(engine.stop().unwrap());
        assert!(!engine.stop().unwrap());

        assert_eq!(
            shell.calls_starting_with("adb "),
            ["adb start-server", "adb -s emulator-5580 emu kill"]
        );
        assert!(shell.calls_starting_with("kill").is_empty());
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn stop_kills_an_emulator_that_ignores_the_request() {
        let sdk = FakeSdk::ready();
        sdk.ignore_quit_requests();
        let shell = sdk.shell();
        let engine = sdk.engine(&shell);
        engine.start(&game(4, None)).unwrap();

        assert!(engine.stop().unwrap());

        assert_eq!(shell.calls_starting_with("kill"), ["kill -TERM 4242"]);
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn start_without_a_virtual_device_points_to_setup() {
        let sdk = FakeSdk::with_tools();
        let shell = sdk.shell();

        let failure = sdk.engine(&shell).start(&game(4, None)).unwrap_err();

        assert!(
            failure.0.ends_with("featherdroid setup --game"),
            "{failure}"
        );
        assert!(shell.calls_starting_with("spawn ").is_empty());
    }
}
