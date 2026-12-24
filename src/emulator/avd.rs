use std::fs;
use std::path::{Path, PathBuf};

use crate::failure::Failure;
use crate::tier::Profile;

pub const AVD_NAME: &str = "featherdroid";

const FALLBACK_MEMORY_MB: u32 = 4096;

const DISABLED_HARDWARE: [&str; 12] = [
    "hw.audioInput",
    "hw.audioOutput",
    "hw.gps",
    "hw.accelerometer",
    "hw.gyroscope",
    "hw.sensors.light",
    "hw.sensors.pressure",
    "hw.sensors.humidity",
    "hw.sensors.proximity",
    "hw.sensors.magnetic_field",
    "hw.sensors.orientation",
    "hw.sensors.temperature",
];

#[derive(Debug, Clone)]
pub struct Avd {
    home: PathBuf,
}

impl Avd {
    pub fn new(home: PathBuf) -> Avd {
        Avd { home }
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn exists(&self) -> bool {
        self.config().is_file()
    }

    pub fn create(&self, abi: &str) -> Result<(), Failure> {
        let directory = self.directory();
        let failed = |error: std::io::Error| {
            Failure(format!(
                "Could not create the virtual device in {}: {error}",
                directory.display()
            ))
        };
        fs::create_dir_all(&directory).map_err(failed)?;
        let pointer = format!(
            "avd.ini.encoding=UTF-8\npath={}\ntarget=android-30\n",
            directory.display()
        );
        fs::write(self.home.join(format!("{AVD_NAME}.ini")), pointer).map_err(failed)?;
        let staged = directory.join("config.ini.new");
        fs::write(&staged, initial_config(abi)).map_err(failed)?;
        fs::rename(&staged, self.config()).map_err(failed)
    }

    pub fn configure(&self, profile: &Profile, cores: usize) -> Result<(), Failure> {
        let path = self.config();
        let failed = |action: &str, error: std::io::Error| {
            Failure(format!("Could not {action} {}: {error}", path.display()))
        };
        let current = fs::read_to_string(&path).map_err(|error| failed("read", error))?;
        let updated = merge(&current, &overrides(profile, cores));
        if updated != current {
            fs::write(&path, updated).map_err(|error| failed("write", error))?;
        }
        Ok(())
    }

    fn directory(&self) -> PathBuf {
        self.home.join(format!("{AVD_NAME}.avd"))
    }

    fn config(&self) -> PathBuf {
        self.directory().join("config.ini")
    }
}

fn initial_config(abi: &str) -> String {
    let cpu = if abi == "arm64-v8a" { "arm64" } else { abi };
    format!(
        "AvdId={AVD_NAME}
PlayStore.enabled=true
abi.type={abi}
avd.ini.displayname={AVD_NAME}
avd.ini.encoding=UTF-8
hw.cpu.arch={cpu}
hw.gpu.enabled=yes
hw.mainKeys=no
hw.sdCard=no
image.sysdir.1=system-images/android-30/google_apis_playstore/{abi}/
tag.display=Google Play
tag.id=google_apis_playstore
vm.heapSize=256
"
    )
}

pub fn memory_mb(profile: &Profile) -> u32 {
    profile.memory_limit.unwrap_or(FALLBACK_MEMORY_MB)
}

fn overrides(profile: &Profile, cores: usize) -> Vec<(&'static str, String)> {
    let orientation = if profile.width > profile.height {
        "landscape"
    } else {
        "portrait"
    };
    let mut settings = vec![
        ("hw.lcd.width", profile.width.to_string()),
        ("hw.lcd.height", profile.height.to_string()),
        ("hw.lcd.density", profile.dpi.to_string()),
        ("hw.lcd.vsync", profile.fps.to_string()),
        ("hw.initialOrientation", orientation.to_string()),
        ("skin.name", format!("{}x{}", profile.width, profile.height)),
        ("skin.path", "_no_skin".to_string()),
        ("showDeviceFrame", "no".to_string()),
        ("hw.camera.back", "none".to_string()),
        ("hw.camera.front", "none".to_string()),
        ("hw.ramSize", memory_mb(profile).to_string()),
        ("hw.cpu.ncore", cores.to_string()),
        ("hw.keyboard", "yes".to_string()),
        ("disk.dataPartition.size", "16G".to_string()),
    ];
    settings.extend(DISABLED_HARDWARE.map(|key| (key, "no".to_string())));
    settings
}

fn merge(current: &str, settings: &[(&str, String)]) -> String {
    let mut pending: Vec<&(&str, String)> = settings.iter().collect();
    let mut lines = Vec::new();
    for line in current.lines() {
        let key = line.split_once('=').map(|(key, _)| key.trim());
        match settings.iter().find(|(name, _)| Some(*name) == key) {
            None => lines.push(line.to_string()),
            Some((name, value)) => {
                if pending.iter().any(|(other, _)| other == name) {
                    lines.push(format!("{name}={value}"));
                    pending.retain(|(other, _)| other != name);
                }
            }
        }
    }
    lines.extend(
        pending
            .iter()
            .map(|(name, value)| format!("{name}={value}")),
    );
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;
    use crate::tier::Tier;

    const CONFIG: &str = "featherdroid.avd/config.ini";

    fn configured(existing: &str, tier: Tier) -> String {
        let root = FakeRoot::new();
        root.file(CONFIG, existing);
        Avd::new(root.path().to_path_buf())
            .configure(&tier.profile(), 4)
            .unwrap();
        fs::read_to_string(root.path().join(CONFIG)).unwrap()
    }

    #[test]
    fn overrides_known_keys_and_preserves_the_others() {
        let existing = "image.sysdir.1=system-images/x/\nhw.lcd.width = 1080\nhw.audioOutput=yes\nPlayStore.enabled=true\n";

        let config = configured(existing, Tier::Game);
        let lines: Vec<&str> = config.lines().collect();

        assert_eq!(
            &lines[..4],
            [
                "image.sysdir.1=system-images/x/",
                "hw.lcd.width=640",
                "hw.audioOutput=no",
                "PlayStore.enabled=true",
            ]
        );
        for expected in [
            "hw.lcd.height=360",
            "hw.lcd.density=120",
            "hw.initialOrientation=landscape",
            "skin.name=640x360",
            "skin.path=_no_skin",
            "showDeviceFrame=no",
            "hw.audioInput=no",
            "hw.camera.back=none",
            "hw.camera.front=none",
            "hw.gps=no",
            "hw.sensors.proximity=no",
            "hw.ramSize=2048",
            "hw.cpu.ncore=4",
            "hw.keyboard=yes",
            "disk.dataPartition.size=16G",
        ] {
            assert!(lines.contains(&expected), "{expected}\n{config}");
        }
    }

    #[test]
    fn a_new_device_points_at_the_play_store_image() {
        let root = FakeRoot::new();
        let avd = Avd::new(root.path().to_path_buf());

        avd.create("arm64-v8a").unwrap();

        assert!(avd.exists());
        let config = fs::read_to_string(root.path().join(CONFIG)).unwrap();
        for expected in [
            "PlayStore.enabled=true\n",
            "abi.type=arm64-v8a\n",
            "hw.cpu.arch=arm64\n",
            "image.sysdir.1=system-images/android-30/google_apis_playstore/arm64-v8a/\n",
        ] {
            assert!(config.contains(expected), "{expected}{config}");
        }
        let pointer = fs::read_to_string(root.path().join("featherdroid.ini")).unwrap();
        assert!(pointer.contains(&format!(
            "path={}\n",
            root.path().join("featherdroid.avd").display()
        )));
    }

    #[test]
    fn configuring_twice_changes_nothing() {
        let once = configured("avd.ini.encoding=UTF-8\n", Tier::Game);

        assert_eq!(configured(&once, Tier::Game), once);
    }

    #[test]
    fn a_portrait_tier_without_a_memory_limit_gets_a_default() {
        let config = configured("", Tier::Full);

        assert!(config.contains("hw.initialOrientation=portrait\n"));
        assert!(config.contains("hw.ramSize=4096\n"));
    }
}
