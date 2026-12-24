use std::io;

use crate::failure::Failure;
use crate::host::Host;
use crate::provision::Provision;
use crate::shell::Shell;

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
    pub fn required(name: &'static str, outcome: Result<String, Problem>) -> Check {
        Check {
            name,
            required: true,
            outcome,
        }
    }

    pub fn optional(name: &'static str, outcome: Result<String, Problem>) -> Check {
        Check {
            name,
            required: false,
            outcome,
        }
    }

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

pub fn examine(provision: &dyn Provision, host: &Host) -> Vec<Check> {
    let mut checks = provision.required_checks(host);
    checks.extend(provision.optional_checks(host));
    checks
}

pub fn preflight(provision: &dyn Provision, host: &Host) -> Result<(), Failure> {
    match provision.required_checks(host).iter().find(|c| c.blocks()) {
        Some(check) => Err(Failure(check.render())),
        None => Ok(()),
    }
}

pub fn program_version(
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
