use std::io;

use crate::engine::GpuMode;
use crate::failure::Failure;
use crate::host::Host;
use crate::shell::Shell;
use crate::tier::Tier;

#[derive(Debug)]
pub struct Problem {
    pub reason: String,
    pub fix: String,
}

#[derive(Debug)]
pub struct Check {
    pub name: &'static str,
    pub required: bool,
    pub outcome: Result<String, Problem>,
}

impl Check {
    pub fn render(&self) -> String {
        match &self.outcome {
            Ok(detail) => format!("[ok]      {}: {detail}", self.name),
            Err(problem) => {
                let level = if self.required {
                    "[error]  "
                } else {
                    "[missing]"
                };
                format!(
                    "{level} {}: {}\n          Fix: {}",
                    self.name, problem.reason, problem.fix
                )
            }
        }
    }

    pub fn blocks(&self) -> bool {
        self.required && self.outcome.is_err()
    }
}

pub fn examine(shell: &dyn Shell, host: &Host) -> Vec<Check> {
    let mut checks = required_checks(shell, host);
    checks.push(Check {
        name: "scrcpy",
        required: false,
        outcome: program_version(shell, "scrcpy", "--version", "sudo apt install scrcpy"),
    });
    checks.push(machine(host));
    checks
}

pub fn preflight(shell: &dyn Shell, host: &Host) -> Result<(), Failure> {
    match required_checks(shell, host).iter().find(|c| c.blocks()) {
        Some(check) => Err(Failure(check.render())),
        None => Ok(()),
    }
}

fn required_checks(shell: &dyn Shell, host: &Host) -> Vec<Check> {
    vec![
        Check {
            name: "docker",
            required: true,
            outcome: docker(shell),
        },
        Check {
            name: "binder",
            required: true,
            outcome: binder(host),
        },
        Check {
            name: "adb",
            required: true,
            outcome: program_version(shell, "adb", "version", "sudo apt install adb"),
        },
    ]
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

fn binder(host: &Host) -> Result<String, Problem> {
    if host.binder {
        Ok("the kernel provides binderfs".to_string())
    } else {
        Err(Problem {
            reason: "the kernel has not loaded binder".to_string(),
            fix: "featherdroid setup".to_string(),
        })
    }
}

fn program_version(
    shell: &dyn Shell,
    program: &str,
    version_arg: &str,
    install: &str,
) -> Result<String, Problem> {
    let problem = |reason: String| Problem {
        reason,
        fix: install.to_string(),
    };
    let output = shell.capture(program, &[version_arg]).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            problem("not installed".to_string())
        } else {
            problem(error.to_string())
        }
    })?;
    if !output.success {
        return Err(problem(output.stderr.trim().to_string()));
    }
    Ok(output.stdout.lines().next().unwrap_or_default().to_string())
}

fn machine(host: &Host) -> Check {
    let detail = format!(
        "RAM {} MB, {} cores, GPU {} -> tier {}, graphics {}",
        host.mem_mb,
        host.cores,
        host.gpu_driver.as_deref().unwrap_or("none"),
        Tier::of(host).name(),
        GpuMode::of(host).name()
    );
    Check {
        name: "machine",
        required: false,
        outcome: Ok(detail),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeShell, fail, host, ok};

    #[test]
    fn a_ready_machine_passes_even_without_scrcpy() {
        let shell = FakeShell::new(|call| match call {
            "scrcpy --version" => Err(io::ErrorKind::NotFound.into()),
            _ => ok("1.0\n"),
        });

        let checks = examine(&shell, &host());

        assert!(checks.iter().all(|check| !check.blocks()));
        let scrcpy = checks.iter().find(|c| c.name == "scrcpy").unwrap();
        assert!(scrcpy.render().contains("sudo apt install scrcpy"));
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
        let host = Host {
            binder: false,
            ..host()
        };

        let report: Vec<String> = examine(&shell, &host)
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

        let failure = preflight(&shell, &host()).unwrap_err();

        assert!(failure.0.contains("systemctl enable --now docker"));
        assert!(failure.0.contains("Cannot connect to the Docker daemon"));
    }
}
