use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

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

    fn detach(&self, program: &str, args: &[&str], log: &Path) -> io::Result<()>;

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

#[derive(Debug, Default)]
pub struct ProcessShell {
    search_path: Option<OsString>,
}

impl ProcessShell {
    pub fn with_extra_path(directory: &Path) -> ProcessShell {
        let current = env::var_os("PATH").unwrap_or_default();
        let directories = env::split_paths(&current).chain([directory.to_path_buf()]);
        ProcessShell {
            search_path: env::join_paths(directories).ok(),
        }
    }

    fn command(&self, program: &str, args: &[&str]) -> Command {
        let mut command = Command::new(program);
        command.args(args);
        if let Some(path) = &self.search_path {
            command.env("PATH", path);
        }
        command
    }
}

impl Shell for ProcessShell {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output> {
        let output = self.command(program, args).output()?;
        Ok(Output {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool> {
        Ok(self.command(program, args).status()?.success())
    }

    fn detach(&self, program: &str, args: &[&str], log: &Path) -> io::Result<()> {
        let output = File::create(log)?;
        self.command(program, args)
            .stdin(Stdio::null())
            .stdout(output.try_clone()?)
            .stderr(output)
            .process_group(0)
            .spawn()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::thread;
    use std::time::{Duration, Instant};

    fn wait_for_content(path: &Path, expected: &str) -> String {
        let began = Instant::now();
        loop {
            let content = fs::read_to_string(path).unwrap_or_default();
            if content == expected || began.elapsed() > Duration::from_secs(5) {
                return content;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_detached_program_writes_both_streams_to_a_truncated_log() {
        let root = FakeRoot::new();
        root.file("run.log", "a previous and much longer run\n");
        let log = root.path().join("run.log");

        ProcessShell::default()
            .detach("sh", &["-c", "echo out; echo err >&2"], &log)
            .unwrap();

        assert_eq!(wait_for_content(&log, "out\nerr\n"), "out\nerr\n");
    }

    #[test]
    fn a_detached_program_leads_its_own_process_group() {
        let root = FakeRoot::new();
        let log = root.path().join("group.log");

        ProcessShell::default()
            .detach(
                "sh",
                &["-c", "ps -o pgid= -p $$ | tr -d ' '; echo $$"],
                &log,
            )
            .unwrap();

        let began = Instant::now();
        let mut lines = Vec::new();
        while lines.len() < 2 && began.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(10));
            let content = fs::read_to_string(&log).unwrap_or_default();
            lines = content.lines().map(String::from).collect();
        }
        assert_eq!(lines[0], lines[1]);
    }

    #[test]
    fn programs_in_the_extra_path_are_found() {
        let root = FakeRoot::new();
        root.file("tools/featherdroid-probe", "#!/bin/sh\necho found\n");
        let script = root.path().join("tools/featherdroid-probe");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        let shell = ProcessShell::with_extra_path(&root.path().join("tools"));

        assert_eq!(shell.run("featherdroid-probe", &[]).unwrap(), "found");
    }
}
