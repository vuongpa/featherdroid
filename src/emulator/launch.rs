use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::app::App;
use crate::cli::Command;
use crate::emulator::frontend::{Frontend, Step};
use crate::emulator::native::NativeDialogs;
use crate::failure::Failure;
use crate::provision::Provision;
use crate::tier::Tier;

const STARTING: &str = "Starting Android. The first start takes a few minutes.";
const VIEWER: &str = "featherdroid-viewer";

pub fn opened_as_app(executable: &Path, args: &[OsString]) -> bool {
    let only_finder_arguments = args
        .iter()
        .all(|arg| arg.to_string_lossy().starts_with("-psn_"));
    only_finder_arguments
        && executable
            .parent()
            .is_some_and(|directory| directory.ends_with("Contents/MacOS"))
}

pub fn bundled_icon(executable: &Path) -> Option<PathBuf> {
    let icon = executable
        .parent()?
        .parent()?
        .join("Resources/featherdroid.icns");
    icon.is_file().then_some(icon)
}

pub fn bundled_viewer(executable: &Path) -> Option<PathBuf> {
    let viewer = executable.parent()?.join(VIEWER);
    viewer.is_file().then_some(viewer)
}

pub fn in_emulator_window(
    app: &App<'_>,
    dialogs: &NativeDialogs<'_>,
    memory: Option<u32>,
) -> Result<(), Failure> {
    dialogs.progress(&Step::untimed(STARTING));
    app.run(Command::Up {
        tier: Some(Tier::Game),
        image: None,
        port: None,
        memory,
    })
}

pub fn launch(
    provision: &dyn Provision,
    dialogs: &NativeDialogs<'_>,
    log: &Path,
    play: impl FnOnce() -> Result<(), Failure>,
) -> Result<(), Failure> {
    let prepared = provision.setup();
    if prepared.is_err() && dialogs.cancelled() {
        return prepared;
    }
    let outcome = prepared.and_then(|()| play());
    dialogs.close();
    if let Err(failure) = &outcome {
        dialogs.report(failure, log);
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emulator::engine::EmulatorEngine;
    use crate::testing::{FakePlatform, FakeRoot, FakeSdk, FakeShell, fail, ok};
    use crate::up::BootPolicy;
    use std::time::Duration;

    fn launched(sdk: &FakeSdk, shell: &FakeShell) -> Result<(), Failure> {
        let platform = FakePlatform;
        let dialogs = NativeDialogs::new(shell, sdk.state(), None);
        let engine: EmulatorEngine = sdk.engine(shell);
        let provision = sdk.provision(shell, &platform, &dialogs);
        let boot = BootPolicy {
            deadline: Duration::from_secs(5),
            interval: Duration::ZERO,
        };
        let app = App::new(shell, &engine, &provision, boot);
        launch(
            &provision,
            &dialogs,
            Path::new("/logs/launcher.log"),
            || in_emulator_window(&app, &dialogs, None),
        )
    }

    fn position(calls: &[String], needle: &str) -> usize {
        calls.iter().position(|call| call.contains(needle)).unwrap()
    }

    #[test]
    fn a_first_launch_asks_downloads_and_boots() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell_answering("osascript -e ", || ok("Accept"));

        launched(&sdk, &shell).unwrap();

        let calls = shell.calls();
        let consent = position(&calls, "osascript -e ");
        let window = position(&calls, "spawn osascript -l JavaScript");
        let download = position(&calls, "curl ");
        let boot = position(&calls, "spawn env ");
        assert!(consent < window && window < download && download < boot);
        assert!(!sdk.state().join("progress.txt").exists());
    }

    #[test]
    fn a_later_launch_boots_without_asking() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell();

        launched(&sdk, &shell).unwrap();

        assert!(shell.calls_starting_with("osascript -e ").is_empty());
        assert!(shell.calls_starting_with("curl ").is_empty());
        assert_eq!(shell.calls_starting_with("spawn env ").len(), 1);
    }

    #[test]
    fn declining_the_licenses_ends_quietly() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell_answering("osascript -e ", || ok("Quit"));

        assert!(launched(&sdk, &shell).is_err());

        assert_eq!(shell.calls().len(), 1);
    }

    #[test]
    fn a_failure_is_shown_with_the_log_path() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell_answering("spawn env ", || fail("no such file"));

        assert!(launched(&sdk, &shell).is_err());

        let dialog = &shell.calls_starting_with("osascript -e ")[0];
        assert!(dialog.contains("Could not start the emulator"), "{dialog}");
        assert!(dialog.contains("Log: /logs/launcher.log"), "{dialog}");
    }

    #[test]
    fn only_a_bare_start_inside_a_bundle_counts_as_opening_the_app() {
        let inside = Path::new("/Applications/Featherdroid.app/Contents/MacOS/featherdroid");
        let outside = Path::new("/usr/local/bin/featherdroid");

        assert!(opened_as_app(inside, &[]));
        assert!(opened_as_app(inside, &["-psn_0_1".into()]));
        assert!(!opened_as_app(inside, &["launch".into()]));
        assert!(!opened_as_app(outside, &[]));
    }

    #[test]
    fn the_icon_comes_from_the_bundle_when_there_is_one() {
        let root = FakeRoot::new();
        let executable = root.path().join("Contents/MacOS/featherdroid");

        assert_eq!(bundled_icon(&executable), None);

        root.file("Contents/Resources/featherdroid.icns", "");

        assert_eq!(
            bundled_icon(&executable),
            Some(root.path().join("Contents/Resources/featherdroid.icns"))
        );
    }
}
