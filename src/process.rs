use std::fs;
use std::path::PathBuf;

use crate::failure::Failure;
use crate::shell::Shell;

const LOG_TAIL_LINES: usize = 30;

pub struct Running {
    pub pid: u32,
    command: String,
}

impl Running {
    pub fn has_flag(&self, flag: &str) -> bool {
        self.command.split_whitespace().any(|word| word == flag)
    }
}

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

    pub fn running(&self) -> Option<Running> {
        let pid = fs::read_to_string(self.pid_path())
            .ok()?
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|pid| *pid != 0)?;
        let args = ["-ww", "-p", &pid.to_string(), "-o", "command="];
        let command = self.shell.run("ps", &args).ok()?;
        self.is_ours(&command).then_some(Running { pid, command })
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
