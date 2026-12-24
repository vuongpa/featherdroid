use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use crate::device::Device;
use crate::emulator::console::ConsoleClient;
use crate::failure::Failure;
use crate::shell::Shell;

const WAKE_KEYCODE: u32 = 224;
const TEXT_CHUNK: usize = 8;
const TEXT_PAUSE: Duration = Duration::from_millis(30);
const SCREENSHOT_NAME: &str = "+Featherdroid %Y-%m-%d at %H.%M.%S.png";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Back,
    Home,
    Recents,
    Enter,
    Delete,
    ForwardDelete,
    Tab,
    Up,
    Down,
    Left,
    Right,
}

impl Key {
    fn parse(name: &str) -> Option<Key> {
        Some(match name {
            "back" => Key::Back,
            "home" => Key::Home,
            "recents" => Key::Recents,
            "enter" => Key::Enter,
            "delete" => Key::Delete,
            "forwarddelete" => Key::ForwardDelete,
            "tab" => Key::Tab,
            "up" => Key::Up,
            "down" => Key::Down,
            "left" => Key::Left,
            "right" => Key::Right,
            _ => return None,
        })
    }

    fn android_code(self) -> u32 {
        match self {
            Key::Home => 3,
            Key::Back => 4,
            Key::Up => 19,
            Key::Down => 20,
            Key::Left => 21,
            Key::Right => 22,
            Key::Tab => 61,
            Key::Enter => 66,
            Key::Delete => 67,
            Key::ForwardDelete => 112,
            Key::Recents => 187,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Touch { at: Point, down: bool },
    Scroll { at: Point, by: Point },
    Key(Key),
    Text(String),
    Screenshot,
}

impl Event {
    pub fn parse(line: &str) -> Option<Event> {
        let (kind, rest) = line.split_once(' ').unwrap_or((line, ""));
        match kind {
            "touch" => match numbers(rest)? {
                [x, y, down @ (0 | 1)] => Some(Event::Touch {
                    at: Point { x, y },
                    down: down == 1,
                }),
                _ => None,
            },
            "scroll" => {
                let [x, y, dx, dy] = numbers(rest)?;
                Some(Event::Scroll {
                    at: Point { x, y },
                    by: Point { x: dx, y: dy },
                })
            }
            "key" => Key::parse(rest).map(Event::Key),
            "text" if !rest.is_empty() => Some(Event::Text(rest.to_string())),
            "screenshot" => Some(Event::Screenshot),
            _ => None,
        }
    }
}

fn numbers<const COUNT: usize>(text: &str) -> Option<[i32; COUNT]> {
    let values: Vec<i32> = text
        .split(' ')
        .map(|word| word.parse().ok())
        .collect::<Option<_>>()?;
    values.try_into().ok()
}

pub struct InputRelay<'a> {
    shell: &'a dyn Shell,
    device: Device<'a>,
    console: ConsoleClient,
    screen: Point,
    desktop: PathBuf,
    touching: bool,
    finger: Option<Point>,
}

impl<'a> InputRelay<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        serial: String,
        console: ConsoleClient,
        screen: Point,
        desktop: PathBuf,
    ) -> InputRelay<'a> {
        InputRelay {
            shell,
            device: Device::new(shell, serial),
            console,
            screen,
            desktop,
            touching: false,
            finger: None,
        }
    }

    pub fn wake(&self) -> Result<(), Failure> {
        self.device.press(WAKE_KEYCODE)
    }

    pub fn scrolling(&self) -> bool {
        self.finger.is_some()
    }

    pub fn forward(&mut self, event: Event) -> Result<(), Failure> {
        if !matches!(event, Event::Scroll { .. }) {
            self.settle()?;
        }
        match event {
            Event::Touch { at, down } => {
                self.touching = down;
                self.touch(self.on_screen(at), down)
            }
            Event::Scroll { at, by } if !self.touching => self.scroll(at, by),
            Event::Scroll { .. } => Ok(()),
            Event::Key(Key::Enter) => self.console.send("event text \\n"),
            Event::Key(key) => self.device.press(key.android_code()),
            Event::Text(text) => self.write(&text),
            Event::Screenshot => self.screenshot(),
        }
    }

    pub fn settle(&mut self) -> Result<(), Failure> {
        match self.finger.take() {
            Some(at) => self.touch(at, false),
            None => Ok(()),
        }
    }

    fn scroll(&mut self, at: Point, by: Point) -> Result<(), Failure> {
        let from = match self.finger {
            Some(finger) => finger,
            None => {
                let margin = Point {
                    x: self.screen.x / 8,
                    y: self.screen.y / 8,
                };
                let start = Point {
                    x: at.x.clamp(margin.x, self.screen.x - margin.x),
                    y: at.y.clamp(margin.y, self.screen.y - margin.y),
                };
                self.touch(start, true)?;
                start
            }
        };
        let wanted = Point {
            x: from.x.saturating_add(by.x),
            y: from.y.saturating_add(by.y),
        };
        let reached = self.on_screen(wanted);
        self.touch(reached, true)?;
        self.finger = Some(reached);
        if reached == wanted {
            Ok(())
        } else {
            self.settle()
        }
    }

    fn on_screen(&self, at: Point) -> Point {
        Point {
            x: at.x.clamp(0, self.screen.x - 1),
            y: at.y.clamp(0, self.screen.y - 1),
        }
    }

    fn touch(&mut self, at: Point, down: bool) -> Result<(), Failure> {
        let command = format!("event mouse {} {} 0 {}", at.x, at.y, u8::from(down));
        self.console.send(&command)
    }

    fn write(&mut self, text: &str) -> Result<(), Failure> {
        let typed: Vec<char> = text.chars().filter(|c| !c.is_control()).collect();
        for (index, chunk) in typed.chunks(TEXT_CHUNK).enumerate() {
            if index > 0 {
                thread::sleep(TEXT_PAUSE);
            }
            let escaped: String = chunk
                .iter()
                .map(|&c| match c {
                    '\\' => "\\\\".to_string(),
                    ' ' => "\\u0020".to_string(),
                    other => other.to_string(),
                })
                .collect();
            self.console.send(&format!("event text {escaped}"))?;
        }
        Ok(())
    }

    fn screenshot(&self) -> Result<(), Failure> {
        let name = self.shell.run("date", &[SCREENSHOT_NAME])?;
        fs::create_dir_all(&self.desktop).map_err(|error| {
            Failure(format!(
                "Could not create {}: {error}",
                self.desktop.display()
            ))
        })?;
        let file = self.desktop.join(name).display().to_string();
        self.device.screenshot(&file)?;
        println!("Saved {file}");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeConsole, FakeRoot, FakeShell, ok};

    const SCREEN: Point = Point { x: 640, y: 360 };

    fn forwarded(lines: &[&str]) -> (Vec<String>, Vec<String>) {
        let console = FakeConsole::start();
        let shell = FakeShell::new(|_| ok(""));
        let client = console.client("/nonexistent".into());
        let mut input = InputRelay::new(
            &shell,
            "emulator-5580".into(),
            client,
            SCREEN,
            "/nonexistent".into(),
        );
        for line in lines {
            input.forward(Event::parse(line).unwrap()).unwrap();
        }
        input.settle().unwrap();
        (console.received(), shell.calls())
    }

    #[test]
    fn a_click_is_a_touch_that_stays_on_the_screen() {
        let (console, adb) = forwarded(&["touch 100 50 1", "touch 700 -3 1", "touch 700 -3 0"]);

        assert_eq!(
            console,
            [
                "event mouse 100 50 0 1",
                "event mouse 639 0 0 1",
                "event mouse 639 0 0 0",
            ]
        );
        assert!(adb.is_empty());
    }

    #[test]
    fn scrolling_drags_one_finger_until_the_wheel_rests() {
        let (console, _) = forwarded(&["scroll 320 180 0 -20", "scroll 330 190 0 -30"]);

        assert_eq!(
            console,
            [
                "event mouse 320 180 0 1",
                "event mouse 320 160 0 1",
                "event mouse 320 130 0 1",
                "event mouse 320 130 0 0",
            ]
        );
    }

    #[test]
    fn scrolling_starts_away_from_the_edges_and_lifts_on_reaching_one() {
        let (console, _) = forwarded(&["scroll 2 2 0 -100"]);

        assert_eq!(
            console,
            [
                "event mouse 80 45 0 1",
                "event mouse 80 0 0 1",
                "event mouse 80 0 0 0",
            ]
        );
    }

    #[test]
    fn scrolling_is_ignored_while_the_mouse_button_is_down() {
        let (console, _) = forwarded(&["touch 10 10 1", "scroll 320 180 0 -20", "touch 10 10 0"]);

        assert_eq!(console, ["event mouse 10 10 0 1", "event mouse 10 10 0 0"]);
    }

    #[test]
    fn navigation_and_editing_keys_go_through_adb_and_enter_through_the_console() {
        let (console, adb) = forwarded(&[
            "key back",
            "key home",
            "key recents",
            "key delete",
            "key enter",
        ]);

        assert_eq!(console, ["event text \\n"]);
        assert_eq!(
            adb,
            [4, 3, 187, 67].map(|code| format!("adb -s emulator-5580 shell input keyevent {code}"))
        );
    }

    #[test]
    fn typed_text_keeps_its_spaces_and_backslashes() {
        let (console, _) = forwarded(&["text  ", "text a b\\n\r"]);

        assert_eq!(console, ["event text \\u0020", "event text a\\u0020b\\\\n"]);
    }

    #[test]
    fn a_long_paste_is_sent_in_pieces() {
        let line = format!("text {}", "x".repeat(TEXT_CHUNK + 1));

        let (console, _) = forwarded(&[&line]);

        assert_eq!(console.len(), 2);
        assert_eq!(console[1], "event text x");
    }

    #[test]
    fn a_screenshot_is_taken_on_the_device_and_copied_to_the_desktop() {
        let root = FakeRoot::new();
        let desktop = root.path().join("Desktop");
        let shell = FakeShell::new(|call| {
            ok(if call.starts_with("date ") {
                "Featherdroid now.png\n"
            } else {
                ""
            })
        });
        let client = FakeConsole::start().client("/nonexistent".into());
        let mut input = InputRelay::new(&shell, "serial".into(), client, SCREEN, desktop.clone());

        input.forward(Event::Screenshot).unwrap();

        let file = desktop.join("Featherdroid now.png");
        assert!(shell.calls().contains(&format!(
            "adb -s serial pull /data/local/tmp/featherdroid-screenshot.png {}",
            file.display()
        )));
        assert!(desktop.is_dir());
    }

    #[test]
    fn lines_the_viewer_should_never_send_are_ignored() {
        for line in [
            "",
            "touch 1 2",
            "touch 1 2 7",
            "touch a 2 1",
            "scroll 1 2 3",
            "key power",
            "text ",
            "reboot",
        ] {
            assert_eq!(Event::parse(line), None, "{line:?}");
        }
    }
}
