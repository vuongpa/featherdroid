use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::device::Device;
use crate::doctor;
use crate::emulator::console::ConsoleClient;
use crate::emulator::engine::SHARED_SCREEN;
use crate::emulator::input::{Event, InputRelay, Point};
use crate::emulator::settings::Settings;
use crate::engine::{Engine, LaunchSpec, Status};
use crate::failure::Failure;
use crate::provision::Provision;
use crate::shell::{Conversation, Heard, Shell};
use crate::tier::Tier;
use crate::up::{BootPolicy, await_android};

const SCROLL_IDLE: Duration = Duration::from_millis(150);
const SETTINGS_RESET: &str = "The settings were reset to their defaults. Open Featherdroid again.";

pub struct GameWindow<'a> {
    pub shell: &'a dyn Shell,
    pub engine: &'a dyn Engine,
    pub viewer: &'a Path,
    pub boot: BootPolicy,
    pub watch: Duration,
    pub desktop: PathBuf,
    pub state_directory: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    Closed,
    Apply(Settings),
}

impl GameWindow<'_> {
    pub fn play(
        &self,
        provision: &dyn Provision,
        memory: Option<u32>,
        console: ConsoleClient,
    ) -> Result<(), Failure> {
        let host = provision.host()?;
        doctor::preflight(provision, &host)?;
        let spec = LaunchSpec {
            host,
            tier: Tier::Game,
            image: None,
            port: None,
            memory,
        };
        loop {
            let settings = Settings::load(&self.state_directory);
            self.engine
                .start(&spec)
                .map_err(|failure| self.recover(settings, failure))?;
            let shown = self.show(&spec, settings, console.fresh());
            let stopped = self.engine.stop();
            if shown? == Ended::Closed {
                return stopped.map(drop);
            }
            stopped?;
        }
    }

    fn show(
        &self,
        spec: &LaunchSpec,
        settings: Settings,
        console: ConsoleClient,
    ) -> Result<Ended, Failure> {
        let profile = settings.apply(spec.profile());
        let viewer = self.viewer.display().to_string();
        let arguments = [
            SHARED_SCREEN,
            &settings.resolution(),
            &settings.fps.to_string(),
            settings.graphics.name(),
            &Settings::resolutions(),
        ];
        let mut window = self
            .shell
            .converse(&viewer, &arguments)
            .map_err(|error| Failure(format!("Could not open the game window: {error}")))?;
        let screen = Point {
            x: profile.width as i32,
            y: profile.height as i32,
        };
        match self.serve(window.as_mut(), screen, settings, console) {
            Ok(Ended::Apply(chosen)) => self.apply(window.as_mut(), chosen),
            served => {
                let quit_cleanly = window.finish();
                let ended = served?;
                if quit_cleanly {
                    Ok(ended)
                } else {
                    Err(Failure("The game window quit unexpectedly.".into()))
                }
            }
        }
    }

    fn apply(&self, window: &mut dyn Conversation, chosen: Settings) -> Result<Ended, Failure> {
        chosen.save(&self.state_directory)?;
        self.engine.stop()?;
        let quit = interruption(window, Duration::ZERO) == Some(Ended::Closed);
        window.finish();
        Ok(if quit {
            Ended::Closed
        } else {
            Ended::Apply(chosen)
        })
    }

    fn serve(
        &self,
        window: &mut dyn Conversation,
        screen: Point,
        settings: Settings,
        console: ConsoleClient,
    ) -> Result<Ended, Failure> {
        let mut interrupted = None;
        await_android(self.shell, self.engine, self.boot, &mut |wait| {
            interrupted = interruption(window, wait);
            interrupted.is_none()
        })
        .map_err(|failure| self.recover(settings, failure))?;
        if let Some(ended) = interrupted {
            return Ok(ended);
        }
        let serial = self.engine.adb_serial()?;
        let device = Device::new(self.shell, serial.clone());
        match device.renderer() {
            Ok(renderer) => {
                println!("Android draws with {renderer}");
                window.say(&format!("renderer {renderer}"));
            }
            Err(failure) => eprintln!("{failure}"),
        }
        let mut input = InputRelay::new(self.shell, serial, console, screen, self.desktop.clone());
        note(input.wake());
        let mut checked = Instant::now();
        loop {
            let wait = if input.scrolling() {
                SCROLL_IDLE
            } else {
                self.watch
            };
            match window.hear(wait) {
                Heard::Line(line) => {
                    if let Some(chosen) = Settings::requested(&line) {
                        note(device.run_shell(&["sync"]));
                        return Ok(Ended::Apply(chosen));
                    }
                    if let Some(event) = Event::parse(&line) {
                        note(input.forward(event));
                    }
                }
                Heard::Silence => note(input.settle()),
                Heard::Closed => return Ok(Ended::Closed),
            }
            if checked.elapsed() >= self.watch {
                self.ensure_running()?;
                checked = Instant::now();
            }
        }
    }

    fn recover(&self, settings: Settings, failure: Failure) -> Failure {
        if settings == Settings::default() {
            return failure;
        }
        Settings::forget(&self.state_directory);
        Failure(format!("{}\n\n{SETTINGS_RESET}", failure.0))
    }

    fn ensure_running(&self) -> Result<(), Failure> {
        if self.engine.status()? == Status::Running {
            return Ok(());
        }
        Err(Failure(format!(
            "The emulator stopped.\n{}",
            self.engine.diagnostics()
        )))
    }
}

fn interruption(window: &mut dyn Conversation, wait: Duration) -> Option<Ended> {
    let until = Instant::now() + wait;
    loop {
        match window.hear(until.saturating_duration_since(Instant::now())) {
            Heard::Closed => return Some(Ended::Closed),
            Heard::Silence => return None,
            Heard::Line(line) => match Settings::requested(&line) {
                Some(chosen) => return Some(Ended::Apply(chosen)),
                None if Instant::now() >= until => return None,
                None => {}
            },
        }
    }
}

fn note(outcome: Result<(), Failure>) {
    if let Err(failure) = outcome {
        eprintln!("{failure}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::Output;
    use crate::testing::{FakeConsole, FakePlatform, FakeSdk, FakeShell, fail, ok};
    use std::cell::Cell;

    const VIEWER: &str = "/app/featherdroid-viewer";

    fn play(sdk: &FakeSdk, shell: &FakeShell, console: &FakeConsole) -> Result<(), Failure> {
        let engine = sdk.engine(shell).sharing_screen(Path::new(VIEWER));
        let window = GameWindow {
            shell,
            engine: &engine,
            viewer: Path::new(VIEWER),
            boot: BootPolicy {
                deadline: Duration::from_secs(5),
                interval: Duration::ZERO,
            },
            watch: Duration::ZERO,
            desktop: sdk.state(),
            state_directory: sdk.state(),
        };
        let client = console.client("/nonexistent".into());
        window.play(&FakePlatform, None, client)
    }

    fn viewer_says(sdk: &FakeSdk, lines: &'static str) -> FakeShell {
        sdk.shell_overriding(move |call| call.starts_with("converse ").then(|| ok(lines)))
    }

    #[test]
    fn input_reaches_android_and_closing_the_window_shuts_it_down() {
        let sdk = FakeSdk::ready();
        let console = FakeConsole::start();
        let shell = viewer_says(&sdk, "touch 5 6 1\ntouch 5 6 0\nkey back\n");

        play(&sdk, &shell, &console).unwrap();

        assert_eq!(
            console.received(),
            ["event mouse 5 6 0 1", "event mouse 5 6 0 0"]
        );
        let calls = shell.calls();
        let position = |needle: &str| calls.iter().position(|call| call.contains(needle)).unwrap();
        assert!(position("spawn env ") < position("converse "));
        assert_eq!(
            shell.calls_starting_with("converse "),
            [format!(
                "converse {VIEWER} videmulator5580 640x360 30 gpu \
                 640x360,960x540,1280x720,1600x900,1920x1080"
            )]
        );
        assert!(position("input keyevent 224") < position("input keyevent 4"));
        assert!(position("input keyevent 4") < position("emu kill"));
    }

    #[test]
    fn closing_the_window_while_android_boots_shuts_it_down_without_forwarding() {
        let sdk = FakeSdk::ready();
        let console = FakeConsole::start();
        let shell = sdk.shell_overriding(|call| {
            if call.starts_with("converse ") {
                Some(ok("touch 5 6 1\n"))
            } else {
                call.contains("getprop").then(|| ok("\n"))
            }
        });

        play(&sdk, &shell, &console).unwrap();

        assert!(console.received().is_empty());
        assert!(!shell.calls().iter().any(|call| call.contains("keyevent")));
        assert!(shell.calls().iter().any(|call| call.ends_with("emu kill")));
    }

    #[test]
    fn an_emulator_that_dies_is_reported() {
        let sdk = FakeSdk::ready();
        let kill = sdk.killer();
        let shell = sdk.shell_overriding(move |call| {
            if call.contains("keyevent 3") {
                kill();
            }
            call.starts_with("converse ")
                .then(|| ok("key home\nkey back\n"))
        });

        let failure = play(&sdk, &shell, &FakeConsole::start()).unwrap_err();

        assert!(failure.0.starts_with("The emulator stopped."), "{failure}");
        assert!(!shell.calls().iter().any(|call| call.contains("keyevent 4")));
    }

    const LARGE: &str = "settings 1280x720 60 software\n\n";

    fn restarting(sdk: &FakeSdk, extra: fn(&str) -> Option<std::io::Result<Output>>) -> FakeShell {
        let opened = Cell::new(0);
        sdk.shell_overriding(move |call| {
            if !call.starts_with("converse ") {
                return extra(call);
            }
            opened.set(opened.get() + 1);
            Some(ok(if opened.get() == 1 { LARGE } else { "" }))
        })
    }

    fn position_of_last(calls: &[String], needle: &str) -> usize {
        calls
            .iter()
            .rposition(|call| call.contains(needle))
            .unwrap()
    }

    #[test]
    fn new_settings_are_saved_and_android_and_its_window_start_again() {
        let sdk = FakeSdk::ready();
        let shell = restarting(&sdk, |_| None);

        play(&sdk, &shell, &FakeConsole::start()).unwrap();

        let windows = shell.calls_starting_with("converse ");
        assert!(windows[1].contains(" 1280x720 60 software "), "{windows:?}");
        let launches = shell.calls_starting_with("spawn env ");
        assert!(launches[1].contains(" -gpu swiftshader_indirect "));
        assert!(sdk.config().contains("hw.lcd.density=240\n"));
        assert_eq!(Settings::load(&sdk.state()).height, 720);
        let calls = shell.calls();
        let synced = position_of_last(&calls, "shell sync");
        let stopped = calls.iter().position(|call| call.ends_with("emu kill"));
        assert!(Some(synced) < stopped);
        assert!(stopped.unwrap() < position_of_last(&calls, "spawn env "));
    }

    #[test]
    fn a_window_closed_while_android_restarts_stays_closed() {
        let sdk = FakeSdk::ready();
        let shell = viewer_says(&sdk, "settings 1280x720 60 software\n");

        play(&sdk, &shell, &FakeConsole::start()).unwrap();

        assert_eq!(shell.calls_starting_with("spawn env ").len(), 1);
        assert_eq!(Settings::load(&sdk.state()).height, 720);
    }

    #[test]
    fn settings_can_be_changed_while_android_is_still_booting() {
        let sdk = FakeSdk::ready();
        let booting = Cell::new(true);
        let opened = Cell::new(0);
        let shell = sdk.shell_overriding(move |call| {
            if call.starts_with("converse ") {
                opened.set(opened.get() + 1);
                booting.set(opened.get() == 1);
                return Some(ok(if opened.get() == 1 { LARGE } else { "" }));
            }
            (booting.get() && call.contains("getprop")).then(|| ok("\n"))
        });

        play(&sdk, &shell, &FakeConsole::start()).unwrap();

        assert_eq!(shell.calls_starting_with("spawn env ").len(), 2);
        assert!(!shell.calls().iter().any(|call| call.contains("shell sync")));
    }

    #[test]
    fn settings_that_stop_android_from_booting_are_reset() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell_answering("spawn env ", || ok("4242"));
        Settings::requested(LARGE.trim_end())
            .unwrap()
            .save(&sdk.state())
            .unwrap();

        let failure = play(&sdk, &shell, &FakeConsole::start()).unwrap_err();

        assert!(failure.0.ends_with(SETTINGS_RESET), "{failure}");
        assert_eq!(Settings::load(&sdk.state()), Settings::default());
    }

    #[test]
    fn a_boot_failure_with_default_settings_says_nothing_about_them() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell_answering("spawn env ", || ok("4242"));

        let failure = play(&sdk, &shell, &FakeConsole::start()).unwrap_err();

        assert!(!failure.0.contains(SETTINGS_RESET), "{failure}");
    }

    #[test]
    fn the_window_is_told_what_android_draws_with() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell_overriding(|call| {
            call.ends_with("dumpsys SurfaceFlinger")
                .then(|| ok("RenderEngine\n  GLES: Google, Test GPU, OpenGL ES 3.0\n"))
        });

        play(&sdk, &shell, &FakeConsole::start()).unwrap();

        assert_eq!(
            shell.calls_starting_with("say "),
            ["say renderer Google, Test GPU, OpenGL ES 3.0"]
        );
    }

    #[test]
    fn a_window_that_crashes_is_reported_and_android_is_not_left_running() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell_overriding(|call| call.starts_with("converse ").then(|| fail("")));

        let failure = play(&sdk, &shell, &FakeConsole::start()).unwrap_err();

        assert!(failure.0.contains("quit unexpectedly"), "{failure}");
        assert!(shell.calls().iter().any(|call| call.ends_with("emu kill")));
    }
}
