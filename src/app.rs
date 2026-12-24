use std::path::Path;

use crate::cli::{Command, usage};
use crate::device::Device;
use crate::doctor;
use crate::engine::{Engine, LaunchSpec, Status};
use crate::failure::Failure;
use crate::provision::Provision;
use crate::shell::Shell;
use crate::tier::Tier;
use crate::up::{BootPolicy, up};

pub struct App<'a> {
    shell: &'a dyn Shell,
    engine: &'a dyn Engine,
    provision: &'a dyn Provision,
    boot: BootPolicy,
}

impl<'a> App<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        engine: &'a dyn Engine,
        provision: &'a dyn Provision,
        boot: BootPolicy,
    ) -> App<'a> {
        App {
            shell,
            engine,
            provision,
            boot,
        }
    }

    pub fn run(&self, command: Command) -> Result<(), Failure> {
        match command {
            Command::Help => {
                println!("{}", usage(self.engine.wording().setup_usage));
                Ok(())
            }
            Command::Doctor => self.doctor(),
            Command::Setup => self.provision.setup(),
            Command::Up {
                tier,
                image,
                port,
                memory,
            } => self.up(tier, image, port, memory),
            Command::Screen => self
                .connected_device()?
                .mirror(self.engine.wording().mirror_install),
            Command::Install { apk } => self.install(&apk),
            Command::Status => self.status(),
            Command::Down => self.down(),
        }
    }

    fn doctor(&self) -> Result<(), Failure> {
        let checks = doctor::examine(self.provision, &self.provision.host()?);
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

    fn up(
        &self,
        tier: Option<Tier>,
        image: Option<String>,
        port: Option<u16>,
        memory: Option<u32>,
    ) -> Result<(), Failure> {
        let host = self.provision.host()?;
        doctor::preflight(self.provision, &host)?;
        let tier = tier.unwrap_or_else(|| Tier::of(&host));
        let spec = LaunchSpec {
            host,
            tier,
            image,
            port,
            memory,
        };
        up(self.shell, self.engine, &spec, self.boot)
    }

    fn connected_device(&self) -> Result<Device<'a>, Failure> {
        let device = Device::new(self.shell, self.engine.adb_serial()?);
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
            Status::Running => println!("Running (adb {}).", self.engine.adb_serial()?),
            Status::Exited => println!("{}", self.engine.wording().stopped_status),
        }
        Ok(())
    }

    fn down(&self) -> Result<(), Failure> {
        if let Ok(serial) = self.engine.adb_serial() {
            Device::new(self.shell, serial).disconnect();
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
    use crate::redroid::engine::RedroidEngine;
    use crate::redroid::provision::RedroidProvision;
    use crate::testing::{FakeDocker, FakeMac, FakeRoot, FakeShell, fail, ok};
    use crate::vm::engine::VmEngine;
    use crate::vm::machine::State;
    use crate::vm::provision::VmProvision;
    use crate::vm::shell::VmShell;
    use std::cell::Cell;
    use std::io;
    use std::time::Duration;

    const INSTANT: BootPolicy = BootPolicy {
        deadline: Duration::ZERO,
        interval: Duration::ZERO,
    };

    const PATIENT: BootPolicy = BootPolicy {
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
        boot: BootPolicy,
        command: Command,
    ) -> Result<(), Failure> {
        let engine = RedroidEngine::new(shell, root.path());
        let provision = RedroidProvision::new(shell, root.path());
        App::new(shell, &engine, &provision, boot).run(command)
    }

    fn up_on(port: u16) -> Command {
        Command::Up {
            tier: None,
            image: None,
            port: Some(port),
            memory: None,
        }
    }

    const UP: Command = Command::Up {
        tier: Some(Tier::Test),
        image: None,
        port: None,
        memory: None,
    };

    fn run_on_mac(shell: &FakeShell, command: Command) {
        let guest = VmShell::new(shell);
        let engine = VmEngine::new(shell, &guest);
        let provision = VmProvision::new(shell, &guest);
        App::new(shell, &engine, &provision, PATIENT)
            .run(command)
            .unwrap();
    }

    #[test]
    fn up_on_the_mac_trims_unused_apps_after_boot() {
        let shell = FakeMac::new(State::Absent).shell();

        run_on_mac(&shell, UP);

        let calls = shell.calls();
        let position = |needle: &str| calls.iter().position(|call| call.contains(needle));
        let booted = position("getprop sys.boot_completed").unwrap();
        let trim = position(
            "adb -s 127.0.0.1:5599 shell [ -f /data/local/tmp/featherdroid-trim-1 ] || { for p in com.android.bluetooth ",
        )
        .unwrap();
        assert!(booted < trim);
        assert!(calls[trim].ends_with(
            " com.android.mtp; do pm disable-user --user 0 $p >/dev/null 2>&1; done; \
             touch /data/local/tmp/featherdroid-trim-1; }"
        ));
    }

    #[test]
    fn up_twice_on_the_mac_creates_one_vm_and_one_container() {
        let shell = FakeMac::new(State::Absent).shell();

        run_on_mac(&shell, UP);
        run_on_mac(&shell, UP);

        assert_eq!(shell.calls_starting_with("limactl start").len(), 1);
        assert_eq!(
            shell
                .calls_starting_with("limactl shell --workdir / featherdroid sudo docker run")
                .len(),
            1
        );
    }

    #[test]
    fn down_on_the_mac_disconnects_adb_and_releases_the_vm() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();

        run_on_mac(&shell, UP);
        run_on_mac(&shell, Command::Down);
        run_on_mac(&shell, Command::Down);

        assert_eq!(
            shell.calls_starting_with("adb disconnect"),
            ["adb disconnect 127.0.0.1:5599"]
        );
        assert_eq!(shell.calls_starting_with("limactl stop").len(), 1);
        assert_eq!(mac.state(), State::Stopped);
    }

    #[test]
    fn up_boots_android_and_disables_animations() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = android(&docker, "1\n");

        run(&shell, &weak_machine(), PATIENT, up_on(5599)).unwrap();

        assert_eq!(docker.status(), Status::Running);
        assert_eq!(
            shell
                .calls_starting_with("adb -s 127.0.0.1:5599 shell")
                .into_iter()
                .filter(|call| !call.contains("getprop"))
                .collect::<Vec<_>>(),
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
        run(&shell, &root, PATIENT, Command::Screen).unwrap();
        run(
            &shell,
            &root,
            PATIENT,
            Command::Install { apk: apk.clone() },
        )
        .unwrap();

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

        run(&shell, &weak_machine(), PATIENT, Command::Screen).unwrap();

        assert!(shell.calls_starting_with("scrcpy -s")[0].ends_with("--no-audio"));
    }

    #[test]
    fn install_of_a_missing_file_touches_nothing() {
        let docker = FakeDocker::new(Status::Running);
        let shell = docker.shell();
        let command = Command::Install {
            apk: "/nonexistent.apk".into(),
        };

        assert!(run(&shell, &weak_machine(), PATIENT, command).is_err());
        assert!(shell.calls().is_empty());
    }

    #[test]
    fn down_succeeds_when_nothing_is_running() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();

        run(&shell, &weak_machine(), PATIENT, Command::Down).unwrap();

        assert!(shell.calls_starting_with("docker rm").is_empty());
    }
}
