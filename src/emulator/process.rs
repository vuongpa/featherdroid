use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use crate::failure::Failure;
use crate::shell::Shell;

const LOG_TAIL_LINES: usize = 30;
const EXEC_CHECKS: usize = 20;
const EXEC_PAUSE: Duration = Duration::from_millis(50);

pub struct TrackedProcess<'a> {
    shell: &'a dyn Shell,
    directory: PathBuf,
    name: &'static str,
    identity: &'static [[&'static str; 2]],
}

impl<'a> TrackedProcess<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        directory: PathBuf,
        name: &'static str,
        identity: &'static [[&'static str; 2]],
    ) -> TrackedProcess<'a> {
        TrackedProcess {
            shell,
            directory,
            name,
            identity,
        }
    }

    pub fn running(&self) -> Option<u32> {
        self.find().map(|(pid, _)| pid)
    }

    pub fn runs_with(&self, flag: &str) -> bool {
        self.find()
            .is_some_and(|(_, command)| command.split_whitespace().any(|word| word == flag))
    }

    fn find(&self) -> Option<(u32, String)> {
        let pid = fs::read_to_string(self.pid_path())
            .ok()?
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|pid| *pid != 0)?;
        let args = ["-ww", "-p", &pid.to_string(), "-o", "command="];
        for _ in 0..EXEC_CHECKS {
            let command = self.shell.run("ps", &args).ok()?;
            if !hides_arguments(&command) {
                return self.is_ours(&command).then_some((pid, command));
            }
            thread::sleep(EXEC_PAUSE);
        }
        None
    }

    pub fn launch(&self, program: &str, args: &[&str]) -> Result<(), Failure> {
        let failed = |error: std::io::Error| {
            Failure(format!(
                "Could not start the {} in {}: {error}",
                self.name,
                self.directory.display()
            ))
        };
        fs::create_dir_all(&self.directory).map_err(failed)?;
        let pid = self
            .shell
            .spawn(program, args, &self.log_path())
            .map_err(failed)?;
        fs::write(self.pid_path(), format!("{pid}\n")).map_err(failed)
    }

    pub fn signal(&self, pid: u32, signal: &str) {
        let _ = self.shell.capture("kill", &[signal, &pid.to_string()]);
    }

    pub fn forget(&self) {
        let _ = fs::remove_file(self.pid_path());
    }

    pub fn log_path(&self) -> PathBuf {
        self.directory.join(format!("{}.log", self.name))
    }

    pub fn log_tail(&self) -> String {
        match fs::read(self.log_path()) {
            Ok(bytes) => {
                let log = String::from_utf8_lossy(&bytes);
                let lines: Vec<&str> = log.lines().collect();
                lines[lines.len().saturating_sub(LOG_TAIL_LINES)..].join("\n")
            }
            Err(error) => error.to_string(),
        }
    }

    fn pid_path(&self) -> PathBuf {
        self.directory.join(format!("{}.pid", self.name))
    }

    fn is_ours(&self, command: &str) -> bool {
        let words: Vec<&str> = command.split_whitespace().collect();
        self.identity
            .iter()
            .all(|pair| words.windows(2).any(|window| window == pair))
    }
}

fn hides_arguments(command: &str) -> bool {
    command.starts_with('[') || command.starts_with('(')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeRoot, FakeShell, ok};
    use std::cell::Cell;

    const IDENTITY: &[[&str; 2]] = &[["-avd", "featherdroid"]];

    #[test]
    fn a_process_caught_between_two_programs_is_still_found() {
        let root = FakeRoot::new();
        root.file("emulator.pid", "4242\n");
        let checks = Cell::new(0);
        let shell = FakeShell::new(move |_| {
            checks.set(checks.get() + 1);
            ok(match checks.get() {
                1 => "[emulator]",
                2 => "(qemu-system-aarc)",
                _ => "qemu-system-aarch64 -avd featherdroid",
            })
        });
        let process = TrackedProcess::new(&shell, root.path().into(), "emulator", IDENTITY);

        assert_eq!(process.running(), Some(4242));
    }
}
