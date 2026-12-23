use std::path::Path;

use crate::cli::{Action, UpOptions};
use crate::device::Device;
use crate::doctor;
use crate::engine::{Backend, LaunchSpec, Screen, Status};
use crate::failure::Failure;
use crate::host::Host;
use crate::shell::Shell;
use crate::up::up;
use crate::wait::WaitPolicy;

pub struct App<'a> {
    shell: &'a dyn Shell,
    engine: &'a dyn Backend,
    root: &'a Path,
    boot: WaitPolicy,
}

impl<'a> App<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        engine: &'a dyn Backend,
        root: &'a Path,
        boot: WaitPolicy,
    ) -> App<'a> {
        App {
            shell,
            engine,
            root,
            boot,
        }
    }

    pub fn run(&self, action: Action) -> Result<(), Failure> {
        match action {
            Action::Doctor => self.doctor(),
            Action::Setup => self.engine.setup(),
            Action::Up(options) => self.up(options),
            Action::Screen => self.screen(),
            Action::Install { apk } => self.install(&apk),
            Action::Status => self.status(),
            Action::Down => self.down(),
        }
    }

    fn doctor(&self) -> Result<(), Failure> {
        let checks = doctor::examine(self.engine, &Host::probe(self.root, self.shell)?);
        for check in &checks {
            println!("{}", check.render());
        }
        if checks.iter().any(doctor::Check::blocks) {
            return Err(Failure(
                "This machine is not ready. Fix the [error] items above.".into(),
            ));
        }
        Ok(())
    }

    fn up(&self, options: UpOptions) -> Result<(), Failure> {
        let host = Host::probe(self.root, self.shell)?;
        doctor::preflight(self.engine, &host)?;
        let spec = LaunchSpec {
            tier: options
                .tier
                .unwrap_or_else(|| self.engine.default_tier(&host)),
            image: options.image,
            port: options.port,
            headless: options.headless,
            memory: options.memory,
        };
        up(self.engine, &host, &spec, self.boot)
    }

    fn screen(&self) -> Result<(), Failure> {
        match self.engine.screen()? {
            Screen::Window => {
                println!("The emulator window is already open.");
                Ok(())
            }
            Screen::Mirror {
                device,
                install_hint,
            } => {
                device.connect()?;
                device.mirror(install_hint)
            }
        }
    }

    fn connected_device(&self) -> Result<Device<'a>, Failure> {
        let device = self.engine.device()?;
        device.connect()?;
        Ok(device)
    }

    fn install(&self, apk: &str) -> Result<(), Failure> {
        if !Path::new(apk).is_file() {
            return Err(Failure(format!("APK file not found: {apk}")));
        }
        self.connected_device()?.install(apk)?;
        println!("Installed {apk}");
        Ok(())
    }

    fn status(&self) -> Result<(), Failure> {
        match self.engine.status()? {
            Status::Absent => println!("Not created."),
            Status::Running => println!("Running (adb {}).", self.engine.device()?.serial()),
            Status::Exited => println!("{}", self.engine.wording().exited),
        }
        Ok(())
    }

    fn down(&self) -> Result<(), Failure> {
        if let Ok(device) = self.engine.device() {
            device.disconnect();
        }
        if self.engine.stop()? {
            println!("{}", self.engine.wording().shut_down);
        } else {
            println!("Nothing is running.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::redroid::RedroidEngine;
    use crate::testing::{FakeDocker, FakeMac, FakeRoot, FakeShell, fail, ok};
    use std::cell::Cell;
    use std::io;
    use std::time::Duration;

    const INSTANT: WaitPolicy = WaitPolicy {
        deadline: Duration::ZERO,
        interval: Duration::ZERO,
    };

    const PATIENT: WaitPolicy = WaitPolicy {
        deadline: Duration::from_secs(5),
        interval: Duration::ZERO,
    };

    fn weak_machine() -> FakeRoot {
        let root = FakeRoot::new();
        root.file("proc/meminfo", "MemTotal: 4000000 kB\n");
        root.file("proc/filesystems", "nodev\tbinder\n");
        root
    }

    fn android(docker: &FakeDocker, getprop: &'static str) -> FakeShell {
        let docker = docker.clone();
        FakeShell::new(move |call| {
            if call.contains("getprop") {
                ok(getprop)
            } else if call == "scrcpy --version" {
                ok("scrcpy 1.25 <https://github.com/Genymobile/scrcpy>\n")
            } else {
                docker.respond(call)
            }
        })
    }

    fn run(
        shell: &FakeShell,
        root: &FakeRoot,
        boot: WaitPolicy,
        action: Action,
    ) -> Result<(), Failure> {
        let engine = RedroidEngine::new(shell);
        App::new(shell, &engine, root.path(), boot).run(action)
    }

    fn up_on(port: u16) -> Action {
        Action::Up(UpOptions {
            port: Some(port),
            ..UpOptions::default()
        })
    }

    #[test]
    fn up_boots_android_and_disables_animations() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = android(&docker, "1\n");

        run(&shell, &weak_machine(), PATIENT, up_on(5599)).unwrap();

        assert_eq!(docker.status(), Status::Running);
        assert_eq!(
            shell.calls_starting_with("adb -s 127.0.0.1:5599 shell settings"),
            [
                "adb -s 127.0.0.1:5599 shell settings put global window_animation_scale 0",
                "adb -s 127.0.0.1:5599 shell settings put global transition_animation_scale 0",
                "adb -s 127.0.0.1:5599 shell settings put global animator_duration_scale 0",
            ]
        );
    }

    #[test]
    fn up_keeps_retrying_while_adb_cannot_connect_yet() {
        let docker = FakeDocker::new(Status::Absent);
        let attempts = Cell::new(0);
        let backend = docker.clone();
        let shell = FakeShell::new(move |call| {
            if call.starts_with("adb connect") {
                attempts.set(attempts.get() + 1);
            }
            if call.starts_with("adb connect") && attempts.get() < 3 {
                fail("failed to connect")
            } else if call.contains("getprop") && attempts.get() < 3 {
                fail("device offline")
            } else if call.contains("getprop") {
                ok("1\n")
            } else {
                backend.respond(call)
            }
        });

        run(&shell, &weak_machine(), PATIENT, up_on(5599)).unwrap();

        assert_eq!(shell.calls_starting_with("adb connect").len(), 3);
        assert_eq!(shell.calls_starting_with("adb disconnect").len(), 2);
    }

    #[test]
    fn up_without_binder_fails_before_starting_anything() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = android(&docker, "1\n");
        let root = weak_machine();
        root.file("proc/filesystems", "nodev\tsysfs\n");

        let failure = run(&shell, &root, PATIENT, up_on(5599)).unwrap_err();

        assert!(failure.0.contains("featherdroid setup"));
        assert_eq!(docker.status(), Status::Absent);
    }

    #[test]
    fn up_reports_container_logs_when_android_crashes() {
        let docker = FakeDocker::new(Status::Absent);
        let crashing = docker.clone();
        let shell = FakeShell::new(move |call| {
            if call.contains("getprop") {
                crashing.respond("docker rm -f featherdroid")?;
                return Err(io::ErrorKind::ConnectionReset.into());
            }
            crashing.respond(call)
        });

        let failure = run(&shell, &weak_machine(), PATIENT, up_on(5599)).unwrap_err();

        assert!(failure.0.contains("container stopped"), "{failure}");
        assert!(failure.0.contains("critical service crashed"));
    }

    #[test]
    fn up_gives_up_at_the_boot_deadline() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = android(&docker, "\n");

        let failure = run(&shell, &weak_machine(), INSTANT, up_on(5599)).unwrap_err();

        assert!(failure.0.contains("did not finish booting"), "{failure}");
        assert!(
            shell
                .calls_starting_with("adb -s 127.0.0.1:5599 shell settings")
                .is_empty()
        );
    }

    #[test]
    fn screen_and_install_target_the_published_port() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = android(&docker, "1\n");
        let root = weak_machine();
        root.file("app.apk", "");
        let apk = root.path().join("app.apk").display().to_string();

        run(&shell, &root, PATIENT, up_on(6200)).unwrap();
        run(&shell, &root, PATIENT, Action::Screen).unwrap();
        run(&shell, &root, PATIENT, Action::Install { apk: apk.clone() }).unwrap();

        assert_eq!(
            shell.calls_starting_with("scrcpy -s"),
            ["scrcpy -s 127.0.0.1:6200 --window-title featherdroid -b 4M --no-mipmaps"]
        );
        assert_eq!(
            shell.calls_starting_with("adb -s 127.0.0.1:6200 install"),
            [format!("adb -s 127.0.0.1:6200 install -r {apk}")]
        );
    }

    #[test]
    fn newer_scrcpy_runs_without_audio() {
        let docker = FakeDocker::new(Status::Running);
        let shell = FakeShell::new(move |call| {
            if call == "scrcpy --version" {
                ok("scrcpy 3.1 <https://github.com/Genymobile/scrcpy>\n")
            } else {
                docker.respond(call)
            }
        });

        run(&shell, &weak_machine(), PATIENT, Action::Screen).unwrap();

        assert!(shell.calls_starting_with("scrcpy -s")[0].ends_with("--no-audio"));
    }

    #[test]
    fn install_of_a_missing_file_touches_nothing() {
        let docker = FakeDocker::new(Status::Running);
        let shell = docker.shell();
        let action = Action::Install {
            apk: "/nonexistent.apk".into(),
        };

        assert!(run(&shell, &weak_machine(), PATIENT, action).is_err());
        assert!(shell.calls().is_empty());
    }

    #[test]
    fn down_succeeds_when_nothing_is_running() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();

        run(&shell, &weak_machine(), PATIENT, Action::Down).unwrap();

        assert!(shell.calls_starting_with("docker rm").is_empty());
    }

    fn run_on_mac(
        mac: &FakeMac,
        shell: &FakeShell,
        boot: WaitPolicy,
        action: Action,
    ) -> Result<(), Failure> {
        let engine = mac.engine(shell);
        App::new(shell, &engine, weak_machine().path(), boot).run(action)
    }

    fn headless_up() -> Action {
        Action::Up(UpOptions {
            headless: true,
            ..UpOptions::default()
        })
    }

    #[test]
    fn emulator_up_boots_the_game_tier_and_strips_android() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();

        run_on_mac(&mac, &shell, PATIENT, Action::Up(UpOptions::default())).unwrap();

        assert!(mac.config().contains("hw.lcd.width=640\n"));
        let adb = format!("{}/platform-tools/adb -s emulator-5580", mac.sdk_root());
        assert_eq!(
            shell
                .calls_starting_with(&format!("{adb} shell settings"))
                .len(),
            3
        );
        assert!(shell.calls().contains(&format!(
            "{adb} shell pm disable-user --user 0 com.google.android.youtube"
        )));
        assert!(shell.calls().iter().all(|call| !call.contains("connect")));
    }

    #[test]
    fn emulator_up_fails_with_the_log_when_the_process_dies() {
        let mac = FakeMac::ready();
        mac.emulator.crash_while_booting("PANIC: broken emulator");
        let shell = mac.emulator.shell();

        let failure =
            run_on_mac(&mac, &shell, PATIENT, Action::Up(UpOptions::default())).unwrap_err();

        assert!(
            failure.0.contains("emulator stopped while starting"),
            "{failure}"
        );
        assert!(failure.0.contains("PANIC: broken emulator"), "{failure}");
    }

    #[test]
    fn a_windowed_emulator_screen_needs_no_scrcpy() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();

        run_on_mac(&mac, &shell, PATIENT, Action::Up(UpOptions::default())).unwrap();
        run_on_mac(&mac, &shell, PATIENT, Action::Screen).unwrap();

        assert!(shell.calls().iter().all(|call| !call.contains("scrcpy")));
    }

    #[test]
    fn a_headless_emulator_screen_points_scrcpy_at_the_sdk_adb() {
        let mac = FakeMac::ready();
        let shell = mac.emulator.shell();

        run_on_mac(&mac, &shell, PATIENT, headless_up()).unwrap();
        run_on_mac(&mac, &shell, PATIENT, Action::Screen).unwrap();

        let mirror = format!(
            "env ADB={}/platform-tools/adb scrcpy -s emulator-5580",
            mac.sdk_root()
        );
        assert_eq!(shell.calls_starting_with(&mirror).len(), 1);
    }

    #[test]
    fn redroid_rejects_headless() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = android(&docker, "1\n");

        let failure = run(&shell, &weak_machine(), PATIENT, headless_up()).unwrap_err();

        assert!(failure.0.contains("emulator engine only"), "{failure}");
        assert_eq!(docker.status(), Status::Absent);
    }
}
