use std::io;
use std::process::Command;

use crate::failure::Failure;

#[derive(Debug, Clone)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub trait Shell {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output>;

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool>;

    fn run(&self, program: &str, args: &[&str]) -> Result<String, Failure> {
        let output = self
            .capture(program, args)
            .map_err(|error| cannot_start(program, &error))?;
        if output.success {
            return Ok(output.stdout.trim().to_string());
        }
        Err(Failure(format!(
            "Command failed: {program} {}\n{}{}",
            args.join(" "),
            output.stdout,
            output.stderr.trim_end()
        )))
    }

    fn run_attached(&self, program: &str, args: &[&str]) -> Result<(), Failure> {
        let success = self
            .attach(program, args)
            .map_err(|error| cannot_start(program, &error))?;
        if success {
            Ok(())
        } else {
            Err(Failure(format!(
                "Command failed: {program} {}",
                args.join(" ")
            )))
        }
    }
}

fn cannot_start(program: &str, error: &io::Error) -> Failure {
    Failure(format!("Could not run {program}: {error}"))
}

pub struct ProcessShell;

impl Shell for ProcessShell {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output> {
        let output = Command::new(program).args(args).output()?;
        Ok(Output {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool> {
        Ok(Command::new(program).args(args).status()?.success())
    }
}
