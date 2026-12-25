use std::fs;
use std::path::Path;

use crate::failure::Failure;
use crate::tier::{Profile, Tier};

const FILE: &str = "settings";
const RESOLUTIONS: [(u32, u32); 5] = [
    (640, 360),
    (960, 540),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
];
const FRAME_RATES: [u32; 2] = [30, 60];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Graphics {
    Gpu,
    Software,
}

impl Graphics {
    pub fn name(self) -> &'static str {
        match self {
            Graphics::Gpu => "gpu",
            Graphics::Software => "software",
        }
    }

    fn named(name: &str) -> Option<Graphics> {
        [Graphics::Gpu, Graphics::Software]
            .into_iter()
            .find(|graphics| graphics.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub graphics: Graphics,
}

impl Default for Settings {
    fn default() -> Settings {
        let game = Tier::Game.profile();
        Settings {
            width: game.width,
            height: game.height,
            fps: game.fps,
            graphics: Graphics::Gpu,
        }
    }
}

impl Settings {
    pub fn load(directory: &Path) -> Settings {
        let text = fs::read_to_string(directory.join(FILE)).unwrap_or_default();
        let value = |name: &str| {
            text.lines()
                .filter_map(|line| line.split_once('='))
                .find(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim())
        };
        let default = Settings::default();
        let (width, height) = value("resolution")
            .and_then(resolution)
            .unwrap_or((default.width, default.height));
        Settings {
            width,
            height,
            fps: value("fps").and_then(frame_rate).unwrap_or(default.fps),
            graphics: value("graphics")
                .and_then(Graphics::named)
                .unwrap_or(default.graphics),
        }
    }

    pub fn requested(line: &str) -> Option<Settings> {
        let words: Vec<&str> = line.split(' ').collect();
        let ["settings", size, fps, graphics] = words[..] else {
            return None;
        };
        let (width, height) = resolution(size)?;
        Some(Settings {
            width,
            height,
            fps: frame_rate(fps)?,
            graphics: Graphics::named(graphics)?,
        })
    }

    pub fn save(&self, directory: &Path) -> Result<(), Failure> {
        let text = format!(
            "resolution={}\nfps={}\ngraphics={}\n",
            self.resolution(),
            self.fps,
            self.graphics.name()
        );
        let staged = directory.join("settings.new");
        fs::create_dir_all(directory)
            .and_then(|()| fs::write(&staged, text))
            .and_then(|()| fs::rename(&staged, directory.join(FILE)))
            .map_err(|error| {
                Failure(format!(
                    "Could not save the settings in {}: {error}",
                    directory.display()
                ))
            })
    }

    pub fn forget(directory: &Path) {
        let _ = fs::remove_file(directory.join(FILE));
    }

    pub fn resolution(&self) -> String {
        named(self.width, self.height)
    }

    pub fn resolutions() -> String {
        RESOLUTIONS
            .map(|(width, height)| named(width, height))
            .join(",")
    }

    pub fn apply(&self, profile: Profile) -> Profile {
        Profile {
            width: self.width,
            height: self.height,
            fps: self.fps,
            dpi: profile.dpi * self.width / profile.width,
            ..profile
        }
    }
}

fn named(width: u32, height: u32) -> String {
    format!("{width}x{height}")
}

fn resolution(name: &str) -> Option<(u32, u32)> {
    RESOLUTIONS
        .into_iter()
        .find(|&(width, height)| named(width, height) == name)
}

fn frame_rate(name: &str) -> Option<u32> {
    FRAME_RATES.into_iter().find(|fps| fps.to_string() == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;

    const LARGE: Settings = Settings {
        width: 1920,
        height: 1080,
        fps: 60,
        graphics: Graphics::Software,
    };

    fn loaded(content: &str) -> Settings {
        let root = FakeRoot::new();
        root.file(FILE, content);
        Settings::load(root.path())
    }

    #[test]
    fn a_missing_file_means_the_defaults() {
        let root = FakeRoot::new();

        assert_eq!(Settings::load(root.path()), Settings::default());
    }

    #[test]
    fn a_damaged_value_falls_back_without_losing_the_others() {
        assert_eq!(loaded("\u{0}garbled\n=\n"), Settings::default());
        assert_eq!(loaded("resolution=1920x108"), Settings::default());
        assert_eq!(loaded("resolution=4000x3000\nfps=0"), Settings::default());
        assert_eq!(
            loaded("fps=60\nresolution=\ngraphics=vulkan"),
            Settings {
                fps: 60,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn saved_settings_come_back_and_can_be_forgotten() {
        let root = FakeRoot::new();
        let directory = root.path().join("state");

        LARGE.save(&directory).unwrap();

        assert_eq!(Settings::load(&directory), LARGE);
        Settings::forget(&directory);
        assert_eq!(Settings::load(&directory), Settings::default());
    }

    #[test]
    fn only_a_complete_request_with_known_choices_is_accepted() {
        assert_eq!(
            Settings::requested("settings 1920x1080 60 software"),
            Some(LARGE)
        );
        for line in [
            "settings 1920x1080 60",
            "settings 800x600 60 gpu",
            "settings 640x360 45 gpu",
            "key back",
        ] {
            assert_eq!(Settings::requested(line), None, "{line}");
        }
    }

    #[test]
    fn every_resolution_keeps_the_same_layout() {
        for (width, height) in RESOLUTIONS {
            let settings = Settings {
                width,
                height,
                ..Settings::default()
            };

            let profile = settings.apply(Tier::Game.profile());

            assert_eq!(width * 9, height * 16);
            assert_eq!(profile.width * 160 / profile.dpi, 853);
            assert_eq!(profile.height * 160 / profile.dpi, 480);
        }
    }

    #[test]
    fn the_defaults_leave_the_game_profile_unchanged() {
        assert_eq!(
            Settings::default().apply(Tier::Game.profile()),
            Tier::Game.profile()
        );
    }
}
