use std::path::Path;

use crate::doctor::{Check, Problem, program_version};
use crate::failure::Failure;
use crate::host::{Host, available_cores};
use crate::provision::Provision;
use crate::redroid::engine::{DEFAULT_IMAGE, RedroidEngine};
use crate::shell::Shell;
use crate::tier::Tier;
use crate::vm::machine::{Resources, State, Vm};
use crate::vm::{MIRROR_INSTALL, VM};

pub struct VmProvision<'a> {
    host: &'a dyn Shell,
    vm: Vm<'a>,
    redroid: RedroidEngine<'a>,
}

impl<'a> VmProvision<'a> {
    pub fn new(host: &'a dyn Shell, guest: &'a dyn Shell) -> VmProvision<'a> {
        VmProvision {
            host,
            vm: Vm::new(host),
            redroid: RedroidEngine::new(guest, Path::new("/")),
        }
    }

    fn virtual_machine(&self) -> Result<String, Problem> {
        let problem = |reason| Problem {
            reason,
            fix: "featherdroid setup".to_string(),
        };
        match self.vm.state() {
            Ok(State::Absent) => Err(problem(format!("{VM} is not created yet"))),
            Ok(_) => Ok(format!("{VM} exists")),
            Err(failure) => Err(problem(failure.0)),
        }
    }

    fn wake_vm(&self) -> Result<bool, Failure> {
        match self.vm.state()? {
            State::Absent => self
                .vm
                .create(Resources::of(Tier::Test, available_cores()))?,
            State::Stopped => self.vm.start()?,
            State::Running => return Ok(false),
        }
        Ok(true)
    }
}

impl Provision for VmProvision<'_> {
    fn host(&self) -> Result<Host, Failure> {
        let bytes = self.host.run("sysctl", &["-n", "hw.memsize"])?;
        let mem_mb = bytes
            .parse::<u64>()
            .ok()
            .and_then(|bytes| u32::try_from(bytes / 1024 / 1024).ok())
            .ok_or_else(|| Failure(format!("Unexpected output of sysctl hw.memsize: {bytes}")))?;
        Ok(Host {
            mem_mb,
            cores: available_cores(),
        })
    }

    fn required_checks(&self, _host: &Host) -> Vec<Check> {
        vec![
            Check::required(
                "limactl",
                program_version(self.host, "limactl", "--version", "brew install lima"),
            ),
            Check::required(
                "adb",
                program_version(
                    self.host,
                    "adb",
                    "version",
                    "brew install android-platform-tools",
                ),
            ),
        ]
    }

    fn optional_checks(&self, host: &Host) -> Vec<Check> {
        let machine = format!(
            "RAM {} MB, {} cores -> tier {}",
            host.mem_mb,
            host.cores,
            Tier::of(host).name()
        );
        vec![
            Check::optional("virtual machine", self.virtual_machine()),
            Check::optional(
                "scrcpy",
                program_version(self.host, "scrcpy", "--version", MIRROR_INSTALL),
            ),
            Check::optional("machine", Ok(machine)),
        ]
    }

    fn setup(&self) -> Result<(), Failure> {
        let woken = self.wake_vm()?;
        let pulled = self.redroid.ensure_image(DEFAULT_IMAGE);
        if woken {
            self.vm.stop()?;
        }
        pulled?;
        println!("Everything is ready. Start Android with: featherdroid up");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doctor::{examine, preflight};
    use crate::testing::{FakeMac, FakeShell, host};
    use crate::vm::shell::VmShell;
    use std::io;

    #[test]
    fn setup_creates_and_downloads_once_and_leaves_the_vm_stopped() {
        let mac = FakeMac::new(State::Absent).without_image();
        let shell = mac.shell();
        let guest = VmShell::new(&shell);
        let provision = VmProvision::new(&shell, &guest);

        provision.setup().unwrap();
        provision.setup().unwrap();

        assert_eq!(
            shell
                .calls_starting_with("limactl start --name=featherdroid")
                .len(),
            1
        );
        assert_eq!(
            shell.calls_starting_with("limactl shell --workdir / featherdroid sudo docker pull"),
            [format!(
                "limactl shell --workdir / featherdroid sudo docker pull {DEFAULT_IMAGE}"
            )]
        );
        assert_eq!(shell.calls_starting_with("limactl stop").len(), 2);
        assert_eq!(mac.state(), State::Stopped);
        assert!(mac.config().contains("memory: \"768MiB\""));
    }

    #[test]
    fn setup_leaves_a_running_vm_running() {
        let mac = FakeMac::new(State::Running);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        VmProvision::new(&shell, &guest).setup().unwrap();

        assert!(shell.calls_starting_with("limactl stop").is_empty());
        assert_eq!(mac.state(), State::Running);
    }

    #[test]
    fn a_failed_download_still_stops_the_vm_that_setup_started() {
        let mac = FakeMac::new(State::Stopped).with_broken_docker();
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        assert!(VmProvision::new(&shell, &guest).setup().is_err());
        assert_eq!(mac.state(), State::Stopped);
    }

    #[test]
    fn every_required_failure_names_its_fix() {
        let shell = FakeShell::new(|_| Err(io::ErrorKind::NotFound.into()));
        let guest = VmShell::new(&shell);

        let report: Vec<String> = examine(&VmProvision::new(&shell, &guest), &host())
            .iter()
            .filter(|check| check.blocks())
            .map(Check::render)
            .collect();

        assert_eq!(report.len(), 2);
        assert!(report[0].contains("brew install lima"));
        assert!(report[1].contains("brew install android-platform-tools"));
    }

    #[test]
    fn a_missing_vm_does_not_block_up() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);
        let provision = VmProvision::new(&shell, &guest);

        preflight(&provision, &host()).unwrap();

        let checks = examine(&provision, &host());
        let vm = checks.iter().find(|c| c.name == "virtual machine").unwrap();
        assert!(vm.render().starts_with("[missing]"), "{}", vm.render());
        assert!(vm.render().contains("Fix: featherdroid setup"));
    }

    #[test]
    fn the_host_memory_comes_from_sysctl() {
        let mac = FakeMac::new(State::Absent);
        let shell = mac.shell();
        let guest = VmShell::new(&shell);

        let host = VmProvision::new(&shell, &guest).host().unwrap();

        assert_eq!(host.mem_mb, 16384);
    }
}
