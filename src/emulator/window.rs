use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::doctor;
use crate::emulator::console::ConsoleClient;
use crate::emulator::engine::SHARED_SCREEN;
use crate::emulator::input::{Event, InputRelay, Point};
use crate::engine::{Engine, LaunchSpec, Status};
use crate::failure::Failure;
use crate::provision::Provision;
use crate::shell::{Conversation, Heard, Shell};
use crate::tier::Tier;
use crate::up::{BootPolicy, await_android};

const SCROLL_IDLE: Duration = Duration::from_millis(150);

pub struct GameWindow<'a> {
    pub shell: &'a dyn Shell,
    pub engine: &'a dyn Engine,
    pub viewer: &'a Path,
    pub boot: BootPolicy,
    pub watch: Duration,
    pub desktop: PathBuf,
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
        self.engine.start(&spec)?;
        let shown = self.show(&spec, console);
        let stopped = self.engine.stop();
        shown?;
        stopped.map(drop)
    }

    fn show(&self, spec: &LaunchSpec, console: ConsoleClient) -> Result<(), Failure> {
        let profile = spec.profile();
        let viewer = self.viewer.display().to_string();
        let width = profile.width.to_string();
        let height = profile.height.to_string();
        let mut window = self
            .shell
            .converse(&viewer, &[SHARED_SCREEN, &width, &height])
            .map_err(|error| Failure(format!("Could not open the game window: {error}")))?;
        let screen = Point {
            x: profile.width as i32,
            y: profile.height as i32,
        };
        let served = self.serve(window.as_mut(), screen, console);
        let quit_cleanly = window.finish();
        served?;
        if quit_cleanly {
            Ok(())
        } else {
            Err(Failure("The game window quit unexpectedly.".into()))
        }
    }

    fn serve(
        &self,
        window: &mut dyn Conversation,
        screen: Point,
        console: ConsoleClient,
    ) -> Result<(), Failure> {
        let booted = await_android(self.shell, self.engine, self.boot, &mut |wait| {
            ignore_input(window, wait)
        })?;
        if !booted {
            return Ok(());
        }
        let mut input = InputRelay::new(
            self.shell,
            self.engine.adb_serial()?,
            console,
            screen,
            self.desktop.clone(),
        );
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
                    if let Some(event) = Event::parse(&line) {
                        note(input.forward(event));
                    }
                }
                Heard::Silence => note(input.settle()),
                Heard::Closed => return Ok(()),
            }
            if checked.elapsed() >= self.watch {
                self.ensure_running()?;
                checked = Instant::now();
            }
        }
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

fn ignore_input(window: &mut dyn Conversation, wait: Duration) -> bool {
    let until = Instant::now() + wait;
    loop {
        match window.hear(until.saturating_duration_since(Instant::now())) {
            Heard::Closed => return false,
            Heard::Silence => return true,
            Heard::Line(_) if Instant::now() >= until => return true,
            Heard::Line(_) => {}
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
    use crate::testing::{FakeConsole, FakePlatform, FakeSdk, FakeShell, fail, ok};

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
            [format!("converse {VIEWER} videmulator5580 640 360")]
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

    #[test]
    fn a_window_that_crashes_is_reported_and_android_is_not_left_running() {
        let sdk = FakeSdk::ready();
        let shell = sdk.shell_overriding(|call| call.starts_with("converse ").then(|| fail("")));

        let failure = play(&sdk, &shell, &FakeConsole::start()).unwrap_err();

        assert!(failure.0.contains("quit unexpectedly"), "{failure}");
        assert!(shell.calls().iter().any(|call| call.ends_with("emu kill")));
    }
}
