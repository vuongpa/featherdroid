use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::emulator::sdk::ImageId;
use crate::failure::Failure;
use crate::tier::Tier;

pub const AVD_NAME: &str = "featherdroid";

const SYSDIR_KEY: &str = "image.sysdir.1";
const TEST_CORES: usize = 2;
const MAX_CORES: usize = 4;

pub struct Avd {
    home: PathBuf,
}

impl Avd {
    pub fn new(home: &Path) -> Avd {
        Avd {
            home: home.to_path_buf(),
        }
    }

    fn dir(&self) -> PathBuf {
        self.home.join(format!("{AVD_NAME}.avd"))
    }

    fn ini(&self) -> PathBuf {
        self.home.join(format!("{AVD_NAME}.ini"))
    }

    fn config(&self) -> PathBuf {
        self.dir().join("config.ini")
    }

    pub fn log(&self) -> PathBuf {
        self.dir().join("featherdroid-emulator.log")
    }

    pub fn exists(&self) -> bool {
        self.ini().is_file() && self.config().is_file()
    }

    pub fn image(&self) -> Result<Option<ImageId>, Failure> {
        let path = self.config();
        let config = match fs::read_to_string(&path) {
            Ok(config) => config,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(Failure(format!(
                    "Could not read {}: {error}",
                    path.display()
                )));
            }
        };
        config
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(key, _)| key.trim() == SYSDIR_KEY)
            .and_then(|(_, value)| {
                ImageId::parse(&value.trim().trim_end_matches('/').replace('/', ";")).ok()
            })
            .map(Some)
            .ok_or_else(|| {
                Failure(format!(
                    "No usable {SYSDIR_KEY} in {}. {}",
                    path.display(),
                    self.removal_hint()
                ))
            })
    }

    pub fn select_image(&self, requested: Option<ImageId>) -> Result<ImageId, Failure> {
        match (requested, self.image()?) {
            (Some(requested), Some(existing)) if requested != existing => Err(Failure(format!(
                "The {AVD_NAME} AVD uses {}, not {}. {}",
                existing.package(),
                requested.package(),
                self.removal_hint()
            ))),
            (requested, existing) => Ok(existing.or(requested).unwrap_or_else(ImageId::native)),
        }
    }

    fn removal_hint(&self) -> String {
        format!(
            "To recreate the AVD, which erases Android data: featherdroid down && rm -rf '{}' '{}'",
            self.dir().display(),
            self.ini().display()
        )
    }

    pub fn write(&self, image: &ImageId, tier: Tier, host_cores: usize) -> Result<(), Failure> {
        let dir = self.dir();
        fs::create_dir_all(&dir)
            .map_err(|error| Failure(format!("Could not create {}: {error}", dir.display())))?;
        replace(&self.config(), &config(image, tier, host_cores))?;
        let ini = format!(
            "avd.ini.encoding=UTF-8\npath={}\ntarget={}\n",
            dir.display(),
            image.platform
        );
        replace(&self.ini(), &ini)
    }
}

fn config(image: &ImageId, tier: Tier, host_cores: usize) -> String {
    let profile = tier.profile();
    let cores = if tier == Tier::Test {
        TEST_CORES
    } else {
        host_cores.min(MAX_CORES)
    };
    let mut entries = vec![
        ("AvdId", AVD_NAME.to_string()),
        ("PlayStore.enabled", "false".to_string()),
        ("abi.type", image.abi.name().to_string()),
        ("hw.cpu.arch", image.abi.cpu_arch().to_string()),
        ("hw.cpu.ncore", cores.to_string()),
        (SYSDIR_KEY, format!("{}/", image.relative_dir())),
        ("tag.id", image.tag.clone()),
        ("hw.lcd.width", profile.width.to_string()),
        ("hw.lcd.height", profile.height.to_string()),
        ("hw.lcd.density", profile.dpi.to_string()),
        ("hw.lcd.vsync", profile.fps.to_string()),
    ];
    if let Some(limit) = profile.memory_limit {
        entries.push(("hw.ramSize", limit.to_string()));
    }
    entries.extend(
        [
            ("disk.dataPartition.size", "4G"),
            ("hw.audioInput", "no"),
            ("hw.audioOutput", "no"),
            ("hw.camera.back", "none"),
            ("hw.camera.front", "none"),
            ("hw.sdCard", "no"),
            ("hw.keyboard", "yes"),
        ]
        .map(|(key, value)| (key, value.to_string())),
    );
    entries
        .iter()
        .map(|(key, value)| format!("{key}={value}\n"))
        .collect()
}

fn replace(path: &Path, content: &str) -> Result<(), Failure> {
    let staged = path.with_extension("ini.tmp");
    fs::write(&staged, content)
        .and_then(|()| fs::rename(&staged, path))
        .map_err(|error| Failure(format!("Could not write {}: {error}", path.display())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;

    #[test]
    fn the_image_survives_the_emulator_rewriting_the_config_with_spaces() {
        let root = FakeRoot::new();
        root.file(
            "featherdroid.avd/config.ini",
            "image.sysdir.1 = system-images/android-33/default/x86_64/\n",
        );

        let image = Avd::new(root.path()).image().unwrap().unwrap();

        assert_eq!(image.package(), "system-images;android-33;default;x86_64");
    }

    #[test]
    fn a_config_without_an_image_is_an_error_not_a_missing_avd() {
        let root = FakeRoot::new();
        root.file("featherdroid.avd/config.ini", "hw.ramSize=2048\n");

        assert!(Avd::new(root.path()).image().is_err());
    }

    #[test]
    fn larger_tiers_use_at_most_four_cores_and_the_full_tier_sets_no_ram() {
        let root = FakeRoot::new();
        let avd = Avd::new(root.path());

        avd.write(&ImageId::native(), Tier::Full, 12).unwrap();

        let config = fs::read_to_string(root.path().join("featherdroid.avd/config.ini")).unwrap();
        assert!(config.contains("\nhw.cpu.ncore=4\n"), "{config}");
        assert!(!config.contains("hw.ramSize"), "{config}");
    }
}
