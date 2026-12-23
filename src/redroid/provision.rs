use std::path::Path;

use crate::doctor::{Check, Problem, program_version};
use crate::failure::Failure;
use crate::host::Host;
use crate::provision::Provision;
use crate::redroid::MIRROR_INSTALL;
use crate::redroid::kernel::{Kernel, probe_host};
use crate::redroid::setup::setup;
use crate::shell::Shell;
use crate::tier::Tier;

pub struct RedroidProvision<'a> {
    shell: &'a dyn Shell,
    root: &'a Path,
}

impl<'a> RedroidProvision<'a> {
    pub fn new(shell: &'a dyn Shell, root: &'a Path) -> RedroidProvision<'a> {
        RedroidProvision { shell, root }
    }
}

impl Provision for RedroidProvision<'_> {
    fn host(&self) -> Result<Host, Failure> {
        probe_host(self.root)
    }

    fn required_checks(&self, _host: &Host) -> Vec<Check> {
        vec![
            Check::required("docker", docker(self.shell)),
            Check::required("binder", binder(&Kernel::probe(self.root))),
            Check::required(
                "adb",
                program_version(self.shell, "adb", "version", "sudo apt install adb"),
            ),
        ]
    }

    fn optional_checks(&self, host: &Host) -> Vec<Check> {
        vec![
            Check::optional(
                "scrcpy",
                program_version(self.shell, "scrcpy", "--version", MIRROR_INSTALL),
            ),
            Check::optional("machine", Ok(machine(host, &Kernel::probe(self.root)))),
        ]
    }

    fn setup(&self) -> Result<(), Failure> {
        setup(self.shell)
    }
}

fn docker(shell: &dyn Shell) -> Result<String, Problem> {
    let args = ["version", "--format", "{{.Server.Version}}"];
    let output = shell.capture("docker", &args).map_err(|error| Problem {
        reason: format!("could not run docker: {error}"),
        fix: "sudo apt install docker.io && sudo usermod -aG docker $USER \
              (then log out and back in)"
            .to_string(),
    })?;
    if output.success {
        return Ok(format!("server {}", output.stdout.trim()));
    }
    let reason = output.stderr.trim().to_string();
    let fix = if reason.contains("permission denied") {
        "sudo usermod -aG docker $USER (then log out and back in)"
    } else {
        "sudo systemctl enable --now docker"
    };
    Err(Problem {
        reason,
        fix: fix.to_string(),
    })
}

fn binder(kernel: &Kernel) -> Result<String, Problem> {
    if kernel.binder {
        Ok("the kernel provides binderfs".to_string())
    } else {
        Err(Problem {
            reason: "the kernel has not loaded binder".to_string(),
            fix: "featherdroid setup".to_string(),
        })
    }
}

fn machine(host: &Host, kernel: &Kernel) -> String {
    format!(
        "RAM {} MB, {} cores, GPU {} -> tier {}, graphics {}",
        host.mem_mb,
        host.cores,
        kernel.gpu_driver.as_deref().unwrap_or("none"),
        Tier::of(host).name(),
        kernel.gpu_mode().name()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doctor::{examine, preflight};
    use crate::testing::{FakeRoot, FakeShell, fail, host, ok};
    use std::io;

    fn linux_with_binder() -> FakeRoot {
        let root = FakeRoot::new();
        root.file("proc/filesystems", "nodev\tbinder\n");
        root
    }

    #[test]
    fn a_ready_machine_passes_even_without_scrcpy() {
        let shell = FakeShell::new(|call| match call {
            "scrcpy --version" => Err(io::ErrorKind::NotFound.into()),
            _ => ok("1.0\n"),
        });
        let root = linux_with_binder();

        let checks = examine(&RedroidProvision::new(&shell, root.path()), &host());

        assert!(checks.iter().all(|check| !check.blocks()));
        let scrcpy = checks.iter().find(|c| c.name == "scrcpy").unwrap();
        assert!(scrcpy.render().contains("sudo apt install scrcpy"));
    }

    #[test]
    fn the_machine_line_reports_the_tier_and_graphics() {
        let shell = FakeShell::new(|_| ok("1.0\n"));
        let root = linux_with_binder();
        root.render_node("renderD128", "i915");

        let checks = examine(&RedroidProvision::new(&shell, root.path()), &host());

        assert_eq!(
            checks.last().unwrap().render(),
            "[ok]      machine: RAM 4096 MB, 2 cores, GPU i915 -> tier lite, graphics host"
        );
    }

    #[test]
    fn every_required_failure_names_its_fix() {
        let shell = FakeShell::new(|call| {
            if call.starts_with("docker") {
                fail("permission denied while trying to connect")
            } else {
                Err(io::ErrorKind::NotFound.into())
            }
        });
        let root = FakeRoot::new();

        let report: Vec<String> = examine(&RedroidProvision::new(&shell, root.path()), &host())
            .iter()
            .filter(|check| check.blocks())
            .map(Check::render)
            .collect();

        assert_eq!(report.len(), 3);
        assert!(report[0].contains("usermod -aG docker"));
        assert!(report[1].contains("featherdroid setup"));
        assert!(report[2].contains("sudo apt install adb"));
    }

    #[test]
    fn a_stopped_docker_daemon_suggests_starting_it() {
        let shell = FakeShell::new(|call| {
            if call.starts_with("docker") {
                fail("Cannot connect to the Docker daemon")
            } else {
                ok("")
            }
        });
        let root = linux_with_binder();

        let failure = preflight(&RedroidProvision::new(&shell, root.path()), &host()).unwrap_err();

        assert!(failure.0.contains("systemctl enable --now docker"));
        assert!(failure.0.contains("Cannot connect to the Docker daemon"));
    }
}
