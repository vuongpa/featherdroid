use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crate::failure::Failure;

#[derive(Debug, Clone)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Heard {
    Line(String),
    Silence,
    Closed,
}

pub trait Conversation {
    fn hear(&mut self, wait: Duration) -> Heard;

    fn say(&mut self, line: &str);

    fn finish(&mut self) -> bool;
}

pub trait Shell {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output>;

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool>;

    fn spawn(&self, program: &str, args: &[&str], log: &Path) -> io::Result<u32>;

    fn converse(&self, program: &str, args: &[&str]) -> io::Result<Box<dyn Conversation>>;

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

pub fn restart_with_log(program: &Path, argument: &str, log: &Path) -> io::Error {
    let restart = || -> io::Result<()> {
        if let Some(directory) = log.parent() {
            fs::create_dir_all(directory)?;
        }
        let stdout = File::create(log)?;
        let stderr = stdout.try_clone()?;
        Err(Command::new(program)
            .arg(argument)
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(stderr)
            .exec())
    };
    restart()
        .err()
        .unwrap_or_else(|| io::ErrorKind::Other.into())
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

    fn converse(&self, program: &str, args: &[&str]) -> io::Result<Box<dyn Conversation>> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let output = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Box::new(ChildConversation {
            child,
            lines,
            closed: false,
        }))
    }
}

struct ChildConversation {
    child: Child,
    lines: Receiver<String>,
    closed: bool,
}

impl Conversation for ChildConversation {
    fn hear(&mut self, wait: Duration) -> Heard {
        match self.lines.recv_timeout(wait) {
            Ok(line) => Heard::Line(line),
            Err(RecvTimeoutError::Timeout) => Heard::Silence,
            Err(RecvTimeoutError::Disconnected) => {
                self.closed = true;
                Heard::Closed
            }
        }
    }

    fn say(&mut self, line: &str) {
        if let Some(input) = self.child.stdin.as_mut() {
            let _ = writeln!(input, "{line}");
        }
    }

    fn finish(&mut self) -> bool {
        if !self.closed {
            let _ = self.child.kill();
        }
        self.child.wait().is_ok_and(|status| status.success())
    }
}

impl Drop for ChildConversation {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATIENCE: Duration = Duration::from_secs(10);

    fn script(text: &str) -> Box<dyn Conversation> {
        ProcessShell.converse("sh", &["-c", text]).unwrap()
    }

    #[test]
    fn a_child_is_heard_line_by_line_until_it_exits() {
        let mut child = script("echo one; echo two");

        assert_eq!(child.hear(PATIENCE), Heard::Line("one".into()));
        assert_eq!(child.hear(PATIENCE), Heard::Line("two".into()));
        assert_eq!(child.hear(PATIENCE), Heard::Closed);
        assert!(child.finish());
    }

    #[test]
    fn a_child_hears_what_is_said_to_it() {
        let mut child = script("read line; echo \"got $line\"");

        child.say("renderer Test GPU");

        assert_eq!(
            child.hear(PATIENCE),
            Heard::Line("got renderer Test GPU".into())
        );
    }

    #[test]
    fn a_child_that_fails_is_told_apart() {
        let mut child = script("exit 3");

        assert_eq!(child.hear(PATIENCE), Heard::Closed);
        assert!(!child.finish());
    }

    #[test]
    fn a_quiet_child_is_killed_when_finished_with() {
        let mut child = script("exec sleep 60");

        assert_eq!(child.hear(Duration::ZERO), Heard::Silence);
        assert!(!child.finish());
    }
}
