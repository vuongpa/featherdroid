use std::path::Path;

use crate::engine::{Engine, LaunchSpec, Started, Status, Wording};
use crate::failure::Failure;
use crate::redroid::engine::{NOT_RUNNING, RedroidEngine};
use crate::shell::Shell;
use crate::vm::machine::{Resources, State, Vm};
use crate::vm::{MIRROR_INSTALL, VM, trim};

static WORDING: Wording = Wording {
    created: "Container created",
    stopped_while_starting: "The Android container stopped while starting.",
    stopped_status: "Stopped. Run featherdroid up to start it again.",
    shut_down: "Android is shut down. Your data is still in the featherdroid VM.",
    mirror_install: MIRROR_INSTALL,
    setup_usage: "create the Linux VM and download Android",
    screen_hint: "Open the screen with: featherdroid screen",
    reused: "Android is already running, reusing it. To change settings, run featherdroid down, then featherdroid up.",
};

pub struct VmEngine<'a> {
    vm: Vm<'a>,
    redroid: RedroidEngine<'a>,
}

impl<'a> VmEngine<'a> {
    pub fn new(host: &'a dyn Shell, guest: &'a dyn Shell) -> VmEngine<'a> {
        VmEngine {
            vm: Vm::new(host),
            redroid: RedroidEngine::new(guest, Path::new("/")),
        }
    }

    fn boot_vm(&self, spec: &LaunchSpec) -> Result<(), Failure> {
        let resources = Resources::of(spec.tier, spec.host.cores);
        match self.vm.state()? {
            State::Absent => self.vm.create(resources),
            State::Stopped => {
                self.vm.resize(resources)?;
                self.vm.start()
            }
            State::Running => Ok(()),
        }
    }
}

impl Engine for VmEngine<'_> {
    fn start(&self, spec: &LaunchSpec) -> Result<Started, Failure> {
        self.boot_vm(spec)?;
        self.redroid.start(spec)
    }

    fn stop(&self) -> Result<bool, Failure> {
        if self.vm.state()? != State::Running {
            return Ok(false);
        }
        let removed = self.redroid.stop();
        self.vm.stop()?;
        removed?;
        Ok(true)
    }

    fn status(&self) -> Result<Status, Failure> {
        Ok(match self.vm.state()? {
            State::Absent => Status::Absent,
            State::Stopped => Status::Exited,
            State::Running => match self.redroid.status()? {
                Status::Absent => Status::Exited,
                status => status,
            },
        })
    }

    fn adb_serial(&self) -> Result<String, Failure> {
        if self.vm.state()? != State::Running {
            return Err(Failure(NOT_RUNNING.to_string()));
        }
        self.redroid.adb_serial()
    }

    fn diagnostics(&self) -> String {
        format!(
            "{}\nFor kernel logs: limactl shell {VM} sudo dmesg | tail -n 30",
            self.redroid.container_report()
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
    use crate::testing::{FakeMac, host};
    use crate::tier::Tier;
    use crate::vm::shell::VmShell;

    fn spec(tier: Tier) -> LaunchSpec {
        LaunchSpec {
            host: host(),
            tier,
            image: None,
            port: None,
            memory: None,
        }
    }

    #[test]
    fn a_missing_vm_is_created_once_and_reused() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);
        let engine = VmEngine::new(&shell, &guest);

        let first = engine.start(&spec(Tier::Test)).unwrap();
        let second = engine.start(&spec(Tier::Test)).unwrap();

        assert_eq!((first, second), (Started::Created, Started::Reused));
        assert_eq!(shell.calls_starting_with("limactl start").len(), 1);
        assert!(shell.calls_starting_with("limactl edit").is_empty());
    }

    #[test]
    fn the_test_tier_vm_is_minimal_and_shares_nothing() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        VmEngine::new(&shell, &guest)
            .start(&spec(Tier::Test))
            .unwrap();

        let config = mac.config();
        assert!(
            config.starts_with(
                "base: template:_images/ubuntu-24.04\nvmType: vz\ncpus: 1\nmemory: \"768MiB\"\n\
                 disk: \"12GiB\"\nmounts: []\ncontainerd: {system: false, user: false}\n\
                 provision:\n  - mode: system\n    script: |\n      #!/bin/sh\n"
            ),
            "{config}"
        );
        for step in [
            "apt-get install -y docker.io",
            "linux-modules-extra-$(uname -r)",
            "modprobe binder_linux devices=binder,hwbinder,vndbinder",
            "DefaultTasksMax=infinity",
            "echo zstd > /sys/block/zram0/comp_algorithm",
            "echo 1G > /sys/block/zram0/disksize",
            "swapon -p 100 /dev/zram0",
            "sysctl -w vm.swappiness=100",
            "unattended-upgrades.service",
            "systemctl mask --now polkit.service",
        ] {
            assert!(config.contains(step), "{step}");
        }
        assert!(!config.contains("arch:"), "{config}");
        assert!(!mac.config_file().exists());
    }

    #[test]
    fn a_stopped_vm_is_resized_to_the_tier_and_started() {
        let mac = FakeMac::new(State::Stopped);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        VmEngine::new(&shell, &guest)
            .start(&spec(Tier::Standard))
            .unwrap();

        assert_eq!(
            shell.calls()[1..3],
            [
                "limactl edit featherdroid --tty=false --set .memory=\"3GiB\" | .cpus=2",
                "limactl start --tty=false featherdroid",
            ]
        );
    }

    #[test]
    fn docker_only_runs_inside_the_vm() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);
        let engine = VmEngine::new(&shell, &guest);

        engine.start(&spec(Tier::Test)).unwrap();
        assert_eq!(engine.adb_serial().unwrap(), "127.0.0.1:5599");
        engine.stop().unwrap();

        assert!(shell.calls_starting_with("docker").is_empty());
        let inside = "limactl shell --workdir / featherdroid sudo docker";
        for command in ["run", "port", "rm"] {
            assert_eq!(
                shell
                    .calls_starting_with(&format!("{inside} {command} "))
                    .len(),
                1,
                "{command}"
            );
        }
    }

    #[test]
    fn stopping_removes_the_container_then_stops_the_vm() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);
        let engine = VmEngine::new(&shell, &guest);
        engine.start(&spec(Tier::Test)).unwrap();

        assert!(engine.stop().unwrap());
        assert!(!engine.stop().unwrap());

        let calls = shell.calls();
        let position = |needle: &str| calls.iter().position(|call| call.contains(needle));
        assert!(position("docker rm -f featherdroid") < position("limactl stop featherdroid"));
        assert_eq!(shell.calls_starting_with("limactl stop").len(), 1);
        assert_eq!(mac.state(), State::Stopped);
    }

    #[test]
    fn the_vm_is_stopped_even_when_the_container_cannot_be_removed() {
        let mac = FakeMac::new(State::Running).with_broken_docker();
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        assert!(VmEngine::new(&shell, &guest).stop().is_err());
        assert_eq!(mac.state(), State::Stopped);
    }

    #[test]
    fn nothing_is_stopped_without_a_vm() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        assert!(!VmEngine::new(&shell, &guest).stop().unwrap());
        assert_eq!(shell.calls().len(), 1);
    }

    #[test]
    fn status_distinguishes_absent_running_and_exited() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);
        let engine = VmEngine::new(&shell, &guest);

        assert_eq!(engine.status().unwrap(), Status::Absent);
        engine.start(&spec(Tier::Test)).unwrap();
        assert_eq!(engine.status().unwrap(), Status::Running);
        engine.stop().unwrap();
        assert_eq!(engine.status().unwrap(), Status::Exited);
    }

    #[test]
    fn a_running_vm_without_a_container_counts_as_exited() {
        let mac = FakeMac::new(State::Running);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        let status = VmEngine::new(&shell, &guest).status().unwrap();

        assert_eq!(status, Status::Exited);
    }

    #[test]
    fn the_serial_is_unavailable_while_the_vm_is_down() {
        let mac = FakeMac::new(State::Stopped);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        let failure = VmEngine::new(&shell, &guest).adb_serial().unwrap_err();

        assert_eq!(failure.0, NOT_RUNNING);
    }

    #[test]
    fn diagnostics_point_at_the_kernel_logs_of_the_vm() {
        let mac = FakeMac::new(State::Running);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        assert_eq!(
            VmEngine::new(&shell, &guest).diagnostics(),
            "Container logs (docker logs featherdroid):\ninit: critical service crashed\n\
             For kernel logs: limactl shell featherdroid sudo dmesg | tail -n 30"
        );
    }
}
