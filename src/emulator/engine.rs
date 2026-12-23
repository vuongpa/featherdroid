use std::fs;
use std::ops::RangeInclusive;
use std::thread;
use std::time::{Duration, Instant};

use crate::emulator::MIRROR_INSTALL;
use crate::emulator::avd::{AVD_NAME, Avd};
use crate::emulator::process::{Instance, instances};
use crate::emulator::sdk::{ImageId, Locations, Package, Sdk};
use crate::engine::{Engine, LaunchSpec, Started, Status, Wording};
use crate::failure::Failure;
use crate::shell::Shell;

const DEFAULT_PORT: u16 = 5585;

const ADB_PORTS: RangeInclusive<u16> = 5555..=5585;
const LOG_LINES: usize = 30;

static WORDING: Wording = Wording {
    created: "Emulator started",
    stopped_while_starting: "The Android emulator stopped while starting.",
    stopped_status: "Stopped. Run featherdroid up to start it again.",
    shut_down: "Android is shut down. Your data is still in the featherdroid AVD.",
    mirror_install: MIRROR_INSTALL,
    setup_usage: "download the system image and create the AVD",
};

#[derive(Debug, Clone, Copy)]
pub struct ShutdownPolicy {
    pub deadline: Duration,
    pub interval: Duration,
}

impl Default for ShutdownPolicy {
    fn default() -> ShutdownPolicy {
        ShutdownPolicy {
            deadline: Duration::from_secs(30),
            interval: Duration::from_millis(500),
        }
    }
}

pub struct EmulatorEngine<'a> {
    shell: &'a dyn Shell,
    sdk: Sdk,
    avd: Avd,
    shutdown: ShutdownPolicy,
}

impl<'a> EmulatorEngine<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        locations: &Locations,
        shutdown: ShutdownPolicy,
    ) -> EmulatorEngine<'a> {
        EmulatorEngine {
            shell,
            sdk: Sdk::new(&locations.sdk),
            avd: Avd::new(&locations.avd_home),
            shutdown,
        }
    }

    fn launch(&self, port: u16) -> Result<(), Failure> {
        let program = self.sdk.emulator();
        let ports = format!("{},{port}", port - 1);
        let args = [
            "-avd",
            AVD_NAME,
            "-ports",
            &ports,
            "-no-window",
            "-no-audio",
            "-no-boot-anim",
            "-no-snapshot",
            "-camera-back",
            "none",
            "-camera-front",
            "none",
            "-gpu",
            "host",
            "-no-metrics",
        ];
        self.shell
            .detach(&program, &args, &self.avd.log())
            .map_err(|error| Failure(format!("Could not run {program}: {error}")))
    }

    fn power_off(&self, serial: &str) -> bool {
        self.shell
            .capture("adb", &["-s", serial, "shell", "reboot", "-p"])
            .is_ok_and(|output| output.success)
    }

    fn wait_for_exit(&self, mut pending: Option<&str>) -> Result<Vec<Instance>, Failure> {
        let began = Instant::now();
        loop {
            pending = pending.filter(|serial| !self.power_off(serial));
            let alive = instances(self.shell)?;
            if alive.is_empty() || began.elapsed() >= self.shutdown.deadline {
                return Ok(alive);
            }
            thread::sleep(self.shutdown.interval);
        }
    }

    fn kill(&self, signal: &[&str], alive: &[Instance]) {
        let pids: Vec<String> = alive.iter().map(|i| i.pid.to_string()).collect();
        let mut args = signal.to_vec();
        args.extend(pids.iter().map(String::as_str));
        let _ = self.shell.capture("kill", &args);
    }
}

impl Engine for EmulatorEngine<'_> {
    fn start(&self, spec: &LaunchSpec) -> Result<Started, Failure> {
        let port = adb_port(spec.port)?;
        let requested = spec.image.as_deref().map(ImageId::parse).transpose()?;
        if !instances(self.shell)?.is_empty() {
            return Ok(Started::Reused);
        }
        let image = self.avd.select_image(requested)?;
        self.sdk
            .install_missing(self.shell, &[Package::Image(&image)])?;
        self.avd.write(&image, spec.tier, spec.host.cores)?;
        self.launch(port)?;
        Ok(Started::Created)
    }

    fn stop(&self) -> Result<bool, Failure> {
        let running = instances(self.shell)?;
        if running.is_empty() {
            return Ok(false);
        }
        let serial = running.iter().find_map(Instance::serial);
        let mut alive = self.wait_for_exit(serial.as_deref())?;
        for signal in [&[][..], &["-9"][..]] {
            if alive.is_empty() {
                break;
            }
            self.kill(signal, &alive);
            alive = self.wait_for_exit(None)?;
        }
        match alive.first() {
            None => Ok(true),
            Some(instance) => Err(Failure(format!(
                "The Android emulator (process {}) is still running after kill -9.",
                instance.pid
            ))),
        }
    }

    fn status(&self) -> Result<Status, Failure> {
        Ok(if !instances(self.shell)?.is_empty() {
            Status::Running
        } else if self.avd.exists() {
            Status::Exited
        } else {
            Status::Absent
        })
    }

    fn adb_serial(&self) -> Result<String, Failure> {
        instances(self.shell)?
            .iter()
            .find_map(Instance::serial)
            .ok_or_else(|| {
                Failure("Android is not running. Run this first: featherdroid up".to_string())
            })
    }

    fn diagnostics(&self) -> String {
        let path = self.avd.log();
        let tail = match fs::read(&path) {
            Ok(bytes) => {
                let log = String::from_utf8_lossy(&bytes);
                let lines: Vec<&str> = log.lines().collect();
                lines[lines.len().saturating_sub(LOG_LINES)..].join("\n")
            }
            Err(error) => format!("could not read it: {error}"),
        };
        format!("Emulator log ({}):\n{tail}", path.display())
    }

    fn boot_properties(&self) -> &'static [(&'static str, &'static str)] {
        &[("debug.hwui.drawing_enabled", "1")]
    }

    fn wording(&self) -> &'static Wording {
        &WORDING
    }
}

fn adb_port(requested: Option<u16>) -> Result<u16, Failure> {
    let port = requested.unwrap_or(DEFAULT_PORT);
    if port % 2 == 1 && ADB_PORTS.contains(&port) {
        return Ok(port);
    }
    Err(Failure(format!(
        "Invalid port for the Android emulator: {port} (choose an odd port from {} to {})",
        ADB_PORTS.start(),
        ADB_PORTS.end()
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeEmulator, FakeShell, IMMEDIATE_SHUTDOWN, Stubbornness, host};
    use crate::tier::Tier;

    fn spec(image: Option<&str>, port: Option<u16>) -> LaunchSpec {
        LaunchSpec {
            host: host(),
            tier: Tier::Test,
            image: image.map(String::from),
            port,
        }
    }

    fn engine<'a>(shell: &'a FakeShell, mac: &FakeEmulator) -> EmulatorEngine<'a> {
        EmulatorEngine::new(shell, &mac.locations(), IMMEDIATE_SHUTDOWN)
    }

    #[test]
    fn launches_the_test_tier_headless_on_the_default_port() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();

        let started = engine(&shell, &mac).start(&spec(None, None));

        assert_eq!(started.unwrap(), Started::Created);
        let root = mac.root();
        assert_eq!(
            mac.launches(&shell),
            [format!(
                "{0}/sdk/emulator/emulator -avd featherdroid -ports 5584,5585 -no-window -no-audio \
                 -no-boot-anim -no-snapshot -camera-back none -camera-front none -gpu host \
                 -no-metrics > {0}/avd/featherdroid.avd/featherdroid-emulator.log",
                root.display()
            )]
        );
        assert_eq!(engine(&shell, &mac).adb_serial().unwrap(), "emulator-5584");
    }

    #[test]
    fn writes_an_avd_for_the_test_tier() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let abi = if cfg!(target_arch = "x86_64") {
            "x86_64"
        } else {
            "arm64-v8a"
        };
        let arch = if cfg!(target_arch = "x86_64") {
            "x86_64"
        } else {
            "arm64"
        };

        engine(&shell, &mac).start(&spec(None, None)).unwrap();

        let root = mac.root();
        assert_eq!(
            fs::read_to_string(root.join("avd/featherdroid.ini")).unwrap(),
            format!(
                "avd.ini.encoding=UTF-8\npath={}/avd/featherdroid.avd\ntarget=android-31\n",
                root.display()
            )
        );
        assert_eq!(
            fs::read_to_string(root.join("avd/featherdroid.avd/config.ini")).unwrap(),
            format!(
                "AvdId=featherdroid\nPlayStore.enabled=false\nabi.type={abi}\nhw.cpu.arch={arch}\n\
                 hw.cpu.ncore=2\nimage.sysdir.1=system-images/android-31/aosp_atd/{abi}/\n\
                 tag.id=aosp_atd\nhw.lcd.width=270\nhw.lcd.height=480\nhw.lcd.density=120\n\
                 hw.lcd.vsync=15\nhw.ramSize=2048\ndisk.dataPartition.size=4G\nhw.audioInput=no\n\
                 hw.audioOutput=no\nhw.camera.back=none\nhw.camera.front=none\nhw.sdCard=no\n\
                 hw.keyboard=yes\n"
            )
        );
    }

    #[test]
    fn starting_twice_launches_one_emulator() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);

        engine.start(&spec(None, None)).unwrap();
        let second = engine.start(&spec(None, None)).unwrap();

        assert_eq!(second, Started::Reused);
        assert_eq!(mac.launches(&shell).len(), 1);
    }

    #[test]
    fn a_missing_image_is_downloaded_once() {
        let mac = FakeEmulator::installed().without_image();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);

        engine.start(&spec(None, None)).unwrap();
        engine.stop().unwrap();
        engine.start(&spec(None, None)).unwrap();

        assert_eq!(
            mac.downloads(&shell),
            [format!(
                "sdkmanager --sdk_root={}/sdk {}",
                mac.root().display(),
                ImageId::native().package()
            )]
        );
        assert_eq!(mac.launches(&shell).len(), 2);
    }

    #[test]
    fn status_distinguishes_absent_running_and_exited() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);

        assert_eq!(engine.status().unwrap(), Status::Absent);
        engine.start(&spec(None, None)).unwrap();
        assert_eq!(engine.status().unwrap(), Status::Running);
        engine.stop().unwrap();
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn stopping_powers_android_off_and_keeps_the_avd() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        engine.start(&spec(None, None)).unwrap();
        let userdata = mac.root().join("avd/featherdroid.avd/userdata-qemu.img");
        fs::write(&userdata, "apps").unwrap();

        assert!(engine.stop().unwrap());
        assert!(!engine.stop().unwrap());

        assert_eq!(
            shell.calls_starting_with("adb"),
            ["adb -s emulator-5584 shell reboot -p"]
        );
        assert!(shell.calls_starting_with("kill").is_empty());
        assert_eq!(fs::read_to_string(&userdata).unwrap(), "apps");
        assert!(mac.root().join("avd/featherdroid.avd/config.ini").is_file());
    }

    #[test]
    fn a_power_off_refused_during_boot_is_sent_again() {
        let mac = FakeEmulator::installed().offline_for(2);
        let shell = mac.shell();
        let policy = ShutdownPolicy {
            deadline: Duration::from_secs(5),
            interval: Duration::ZERO,
        };
        let engine = EmulatorEngine::new(&shell, &mac.locations(), policy);
        engine.start(&spec(None, None)).unwrap();

        assert!(engine.stop().unwrap());

        assert_eq!(shell.calls_starting_with("adb").len(), 3);
        assert!(shell.calls_starting_with("kill").is_empty());
    }

    #[test]
    fn stopping_kills_an_emulator_that_ignores_the_power_off() {
        let mac = FakeEmulator::installed().ignoring(Stubbornness::PowerOff);
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        engine.start(&spec(None, None)).unwrap();

        assert!(engine.stop().unwrap());

        assert_eq!(shell.calls_starting_with("kill"), ["kill 4242"]);
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn stopping_forces_an_emulator_that_ignores_termination() {
        let mac = FakeEmulator::installed().ignoring(Stubbornness::Termination);
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        engine.start(&spec(None, None)).unwrap();

        assert!(engine.stop().unwrap());

        assert_eq!(
            shell.calls_starting_with("kill"),
            ["kill 4242", "kill -9 4242"]
        );
    }

    #[test]
    fn an_emulator_that_survives_everything_is_reported() {
        let mac = FakeEmulator::installed().ignoring(Stubbornness::Everything);
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        engine.start(&spec(None, None)).unwrap();

        let failure = engine.stop().unwrap_err();

        assert!(failure.0.contains("still running"), "{failure}");
    }

    #[test]
    fn only_ports_that_adb_detects_are_accepted() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();

        for port in [5553, 5570, 5587, 6001] {
            let failure = engine(&shell, &mac)
                .start(&spec(None, Some(port)))
                .unwrap_err();

            assert!(failure.0.contains("5555 to 5585"), "{port}: {failure}");
        }
        assert!(mac.launches(&shell).is_empty());

        engine(&shell, &mac).start(&spec(None, Some(5555))).unwrap();
        assert_eq!(engine(&shell, &mac).adb_serial().unwrap(), "emulator-5554");
    }

    #[test]
    fn a_different_image_for_an_existing_avd_is_refused() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        engine.start(&spec(None, None)).unwrap();
        engine.stop().unwrap();
        let other = "system-images;android-33;default;x86_64";

        let failure = engine.start(&spec(Some(other), None)).unwrap_err();

        assert!(failure.0.contains(other), "{failure}");
        assert!(
            failure.0.contains(&ImageId::native().package()),
            "{failure}"
        );
        assert!(failure.0.contains("erases Android data"), "{failure}");
        assert_eq!(mac.launches(&shell).len(), 1);
    }

    #[test]
    fn the_avd_keeps_its_image_when_up_names_none() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        let chosen = "system-images;android-33;default;arm64-v8a";

        engine.start(&spec(Some(chosen), None)).unwrap();
        engine.stop().unwrap();
        engine.start(&spec(None, None)).unwrap();

        let config =
            fs::read_to_string(mac.root().join("avd/featherdroid.avd/config.ini")).unwrap();
        assert!(
            config.contains("image.sysdir.1=system-images/android-33/default/arm64-v8a/"),
            "{config}"
        );
        assert!(config.contains("tag.id=default"), "{config}");
    }

    #[test]
    fn diagnostics_show_the_end_of_the_emulator_log() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();
        let engine = engine(&shell, &mac);
        engine.start(&spec(None, None)).unwrap();
        let log = mac
            .root()
            .join("avd/featherdroid.avd/featherdroid-emulator.log");
        let lines: String = (1..=40).map(|n| format!("line {n}\n")).collect();
        fs::write(&log, lines).unwrap();

        let report = engine.diagnostics();

        assert!(report.contains(&log.display().to_string()), "{report}");
        assert!(report.contains("\nline 11\n"), "{report}");
        assert!(!report.contains("\nline 10\n"), "{report}");
        assert!(report.ends_with("line 40"), "{report}");
    }

    #[test]
    fn the_serial_is_unavailable_when_nothing_runs() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();

        let failure = engine(&shell, &mac).adb_serial().unwrap_err();

        assert_eq!(
            failure.0,
            "Android is not running. Run this first: featherdroid up"
        );
    }
}
