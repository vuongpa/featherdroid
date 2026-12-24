use std::cell::Cell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::emulator::frontend::{Frontend, Step};
use crate::emulator::packages::License;
use crate::failure::Failure;
use crate::shell::Shell;

const LICENSE_SCRIPT: &str = include_str!("scripts/license.applescript");
const FAILURE_SCRIPT: &str = include_str!("scripts/failure.applescript");
const PROGRESS_SCRIPT: &str = include_str!("scripts/progress.js");

const LICENSE_QUESTION: &str = "Featherdroid needs to download the Android Emulator and Android \
with Google Play from Google (about 1.7 GB).\n\nBy clicking Accept you agree to Google's Android \
SDK license and its ARM translation license. Read licenses opens both texts.";

const DETAIL_LINES: usize = 6;
const LINE_CHARACTERS: usize = 160;

pub struct NativeDialogs<'a> {
    shell: &'a dyn Shell,
    directory: PathBuf,
    icon: String,
    shown: Cell<bool>,
    declined: Cell<bool>,
}

impl<'a> NativeDialogs<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        directory: PathBuf,
        icon: Option<PathBuf>,
    ) -> NativeDialogs<'a> {
        NativeDialogs {
            shell,
            directory,
            icon: icon.map_or_else(String::new, |path| path.display().to_string()),
            shown: Cell::new(false),
            declined: Cell::new(false),
        }
    }

    pub fn close(&self) {
        let _ = fs::remove_file(self.status_path());
    }

    pub fn report(&self, failure: &Failure, log: &Path) {
        self.close();
        let message = format!(
            "Featherdroid ran into a problem.\n\n{}\n\nLog: {}",
            shortened(&failure.0),
            log.display()
        );
        let outcome = self.ask(FAILURE_SCRIPT, &message).and_then(|answer| {
            if answer == "Open log" {
                self.open(log)?;
            }
            Ok(())
        });
        if let Err(dialog) = outcome {
            eprintln!("{dialog}");
        }
    }

    fn ask(&self, script: &str, message: &str) -> Result<String, Failure> {
        self.shell
            .run("osascript", &["-e", script, message, &self.icon])
    }

    fn open(&self, file: &Path) -> Result<(), Failure> {
        self.shell
            .run("open", &["-e", &file.display().to_string()])?;
        Ok(())
    }

    fn show(&self, step: &Step<'_>) -> io::Result<()> {
        fs::create_dir_all(&self.directory)?;
        let file = step
            .file
            .map_or_else(String::new, |path| path.display().to_string());
        let status = format!("{}\n{}\n{}\n{file}\n", step.message, step.done, step.total);
        let staged = self.directory.join("progress.new");
        fs::write(&staged, status)?;
        fs::rename(staged, self.status_path())?;
        if self.shown.get() {
            return Ok(());
        }
        let _ = fs::remove_file(self.cancel_path());
        self.shell.spawn(
            "osascript",
            &[
                "-l",
                "JavaScript",
                "-e",
                PROGRESS_SCRIPT,
                &self.status_path().display().to_string(),
                &self.cancel_path().display().to_string(),
                &self.icon,
            ],
            &self.directory.join("progress.log"),
        )?;
        self.shown.set(true);
        Ok(())
    }

    fn status_path(&self) -> PathBuf {
        self.directory.join("progress.txt")
    }

    fn cancel_path(&self) -> PathBuf {
        self.directory.join("progress.cancel")
    }
}

impl Frontend for NativeDialogs<'_> {
    fn accept_licenses(&self, licenses: &[&License]) -> Result<bool, Failure> {
        let text: String = licenses
            .iter()
            .map(|license| format!("--- {} ---\n\n{}\n", license.id, license.text))
            .collect();
        let path = self.directory.join("licenses.txt");
        fs::create_dir_all(&self.directory)
            .and_then(|()| fs::write(&path, text))
            .map_err(|error| Failure(format!("Could not write {}: {error}", path.display())))?;
        loop {
            match self.ask(LICENSE_SCRIPT, LICENSE_QUESTION)?.as_str() {
                "Accept" => return Ok(true),
                "Read licenses" => self.open(&path)?,
                _ => {
                    self.declined.set(true);
                    return Ok(false);
                }
            }
        }
    }

    fn progress(&self, step: &Step<'_>) {
        println!("{}", step.message);
        if let Err(error) = self.show(step) {
            eprintln!("Could not show the progress window: {error}");
        }
    }

    fn cancelled(&self) -> bool {
        self.declined.get() || self.shown.get() && self.cancel_path().is_file()
    }
}

impl Drop for NativeDialogs<'_> {
    fn drop(&mut self) {
        self.close();
    }
}

fn shortened(reason: &str) -> String {
    let mut lines = reason.lines().map(clipped);
    let headline = lines.next().unwrap_or_default();
    let details: Vec<&str> = lines.collect();
    let latest = &details[details.len().saturating_sub(DETAIL_LINES)..];
    [&[headline], latest].concat().join("\n")
}

fn clipped(line: &str) -> &str {
    line.char_indices()
        .nth(LINE_CHARACTERS)
        .map_or(line, |(end, _)| &line[..end])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emulator::packages::SDK_LICENSE;
    use crate::testing::{FakeRoot, FakeShell, fail, ok};
    use std::cell::RefCell;

    fn answering(answers: &'static [&'static str]) -> FakeShell {
        let remaining = RefCell::new(answers.iter());
        FakeShell::new(move |call| match call {
            _ if call.starts_with("spawn ") => ok("7"),
            _ if call.starts_with("osascript ") => ok(remaining.borrow_mut().next().unwrap()),
            _ => ok(""),
        })
    }

    fn dialogs<'a>(shell: &'a FakeShell, root: &FakeRoot) -> NativeDialogs<'a> {
        NativeDialogs::new(shell, root.path().join("state"), None)
    }

    fn accept(shell: &FakeShell, root: &FakeRoot) -> Result<bool, Failure> {
        dialogs(shell, root).accept_licenses(&[&SDK_LICENSE])
    }

    #[test]
    fn reading_the_licenses_opens_the_text_and_asks_again() {
        let root = FakeRoot::new();
        let shell = answering(&["Read licenses", "Accept"]);

        assert!(accept(&shell, &root).unwrap());

        let file = root.path().join("state/licenses.txt");
        assert_eq!(
            shell.calls_starting_with("open "),
            [format!("open -e {}", file.display())]
        );
        assert!(fs::read_to_string(file).unwrap().contains(SDK_LICENSE.text));
    }

    #[test]
    fn quitting_declines_and_counts_as_cancelled() {
        let root = FakeRoot::new();
        let shell = answering(&["Quit"]);
        let dialogs = dialogs(&shell, &root);

        assert!(!dialogs.accept_licenses(&[&SDK_LICENSE]).unwrap());
        assert!(dialogs.cancelled());
    }

    #[test]
    fn a_dialog_that_cannot_be_shown_is_not_an_acceptance() {
        let root = FakeRoot::new();
        let shell = FakeShell::new(|_| fail("no window server"));

        assert!(accept(&shell, &root).is_err());
    }

    #[test]
    fn progress_opens_one_window_and_updates_its_status_until_closed() {
        let root = FakeRoot::new();
        let shell = answering(&[]);
        let dialogs = dialogs(&shell, &root);
        let status = root.path().join("state/progress.txt");

        dialogs.progress(&Step {
            message: "Downloading...".into(),
            done: 5,
            total: 10,
            file: Some(Path::new("/tmp/archive")),
        });

        assert_eq!(
            fs::read_to_string(&status).unwrap(),
            "Downloading...\n5\n10\n/tmp/archive\n"
        );

        dialogs.progress(&Step::untimed("Starting..."));

        assert_eq!(
            fs::read_to_string(&status).unwrap(),
            "Starting...\n0\n0\n\n"
        );
        assert_eq!(shell.calls_starting_with("spawn osascript ").len(), 1);
        drop(dialogs);
        assert!(!status.exists());
    }

    #[test]
    fn closing_the_window_cancels_but_a_leftover_marker_does_not() {
        let root = FakeRoot::new();
        root.file("state/progress.cancel", "old");
        let shell = answering(&[]);
        let dialogs = dialogs(&shell, &root);

        dialogs.progress(&Step::untimed("Downloading..."));

        assert!(!dialogs.cancelled());
        root.file("state/progress.cancel", "cancelled");
        assert!(dialogs.cancelled());
    }

    #[test]
    fn a_failure_dialog_gives_the_reason_and_can_open_the_log() {
        let root = FakeRoot::new();
        let shell = answering(&["Open log"]);
        let reason = format!("The disk is full.\n{}the last words", "noise\n".repeat(40));

        dialogs(&shell, &root).report(&Failure(reason), Path::new("/logs/launcher.log"));

        let calls = shell.calls();
        assert!(calls[0].contains("The disk is full."));
        assert!(calls[0].contains("the last words"));
        assert!(calls[0].contains("Log: /logs/launcher.log"));
        assert_eq!(calls[0].matches("noise").count(), DETAIL_LINES - 1);
        assert_eq!(calls[1], "open -e /logs/launcher.log");
    }

    #[test]
    fn long_lines_are_cut_on_a_character_boundary() {
        let cut = shortened(&"é".repeat(LINE_CHARACTERS + 1));

        assert_eq!(cut.chars().count(), LINE_CHARACTERS);
    }
}
