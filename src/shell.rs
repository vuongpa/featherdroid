use std::fs::File;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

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

    fn spawn(&self, program: &str, args: &[&str], log: &Path) -> io::Result<u32>;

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

    fn spawn(&self, program: &str, args: &[&str], log: &Path) -> io::Result<u32> {
        let stdout = File::create(log)?;
        let stderr = stdout.try_clone()?;
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr)
            .process_group(0)
            .spawn()?;
        let pid = child.id();
        thread::spawn(move || child.wait());
        Ok(pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;
    use std::fs;
    use std::time::{Duration, Instant};

    #[test]
    fn a_spawned_process_leads_its_own_group_and_logs_both_streams() {
        let root = FakeRoot::new();
        let log = root.path().join("child.log");
        let script = "echo out; echo err >&2; ps -o pgid= -p $$; echo end";

        let pid = ProcessShell.spawn("sh", &["-c", script], &log).unwrap();

        let began = Instant::now();
        let mut written = String::new();
        while !written.ends_with("end\n") && began.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(10));
            written = fs::read_to_string(&log).unwrap();
        }
        let lines: Vec<&str> = written.lines().map(str::trim).collect();
        assert_eq!(lines, ["out", "err", &pid.to_string(), "end"]);
    }
}
