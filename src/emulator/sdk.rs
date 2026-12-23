use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::emulator::SDKMANAGER_INSTALL;
use crate::failure::Failure;
use crate::shell::Shell;

const PLATFORM: &str = "android-31";
const TAG: &str = "aosp_atd";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locations {
    pub sdk: PathBuf,
    pub avd_home: PathBuf,
}

impl Locations {
    pub fn resolve(variable: impl Fn(&str) -> Option<OsString>) -> Locations {
        let path = |name: &str| {
            variable(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let home = path("HOME").unwrap_or_default();
        Locations {
            sdk: path("ANDROID_HOME")
                .or_else(|| path("ANDROID_SDK_ROOT"))
                .unwrap_or_else(|| home.join("Library/Android/sdk")),
            avd_home: path("ANDROID_AVD_HOME")
                .or_else(|| path("ANDROID_USER_HOME").map(|user| user.join("avd")))
                .unwrap_or_else(|| home.join(".android/avd")),
        }
    }

    pub fn platform_tools(&self) -> PathBuf {
        self.sdk.join("platform-tools")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abi {
    Arm64,
    X86_64,
}

impl Abi {
    fn parse(name: &str) -> Option<Abi> {
        [Abi::Arm64, Abi::X86_64]
            .into_iter()
            .find(|abi| abi.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Abi::Arm64 => "arm64-v8a",
            Abi::X86_64 => "x86_64",
        }
    }

    pub fn cpu_arch(self) -> &'static str {
        match self {
            Abi::Arm64 => "arm64",
            Abi::X86_64 => "x86_64",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageId {
    pub platform: String,
    pub tag: String,
    pub abi: Abi,
}

impl ImageId {
    pub fn native() -> ImageId {
        ImageId {
            platform: PLATFORM.to_string(),
            tag: TAG.to_string(),
            abi: if env::consts::ARCH == "x86_64" {
                Abi::X86_64
            } else {
                Abi::Arm64
            },
        }
    }

    pub fn parse(package: &str) -> Result<ImageId, Failure> {
        let parts: Vec<&str> = package.split(';').collect();
        let image = match parts[..] {
            ["system-images", platform, tag, abi] if is_name(platform) && is_name(tag) => {
                Abi::parse(abi).map(|abi| ImageId {
                    platform: platform.to_string(),
                    tag: tag.to_string(),
                    abi,
                })
            }
            _ => None,
        };
        image.ok_or_else(|| {
            Failure(format!(
                "Invalid system image: {package} (expected system-images;<platform>;<tag>;arm64-v8a or x86_64)"
            ))
        })
    }

    pub fn package(&self) -> String {
        format!(
            "system-images;{};{};{}",
            self.platform,
            self.tag,
            self.abi.name()
        )
    }

    pub fn relative_dir(&self) -> String {
        self.package().replace(';', "/")
    }
}

fn is_name(part: &str) -> bool {
    !matches!(part, "" | "." | "..")
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub enum Package<'a> {
    Emulator,
    PlatformTools,
    Image(&'a ImageId),
}

impl Package<'_> {
    fn id(&self) -> String {
        match self {
            Package::Emulator => "emulator".to_string(),
            Package::PlatformTools => "platform-tools".to_string(),
            Package::Image(image) => image.package(),
        }
    }

    fn marker(&self) -> String {
        match self {
            Package::Emulator => "emulator/emulator".to_string(),
            Package::PlatformTools => "platform-tools/adb".to_string(),
            Package::Image(image) => format!("{}/system.img", image.relative_dir()),
        }
    }
}

pub struct Sdk {
    root: PathBuf,
}

impl Sdk {
    pub fn new(root: &Path) -> Sdk {
        Sdk {
            root: root.to_path_buf(),
        }
    }

    pub fn emulator(&self) -> String {
        self.root.join("emulator/emulator").display().to_string()
    }

    pub fn sdkmanager(&self) -> String {
        let bundled = self.root.join("cmdline-tools/latest/bin/sdkmanager");
        if bundled.is_file() {
            bundled.display().to_string()
        } else {
            "sdkmanager".to_string()
        }
    }

    pub fn has(&self, package: &Package) -> bool {
        self.root.join(package.marker()).is_file()
    }

    pub fn install_missing(&self, shell: &dyn Shell, packages: &[Package]) -> Result<(), Failure> {
        let missing: Vec<&Package> = packages.iter().filter(|p| !self.has(p)).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let ids: Vec<String> = missing.iter().map(|package| package.id()).collect();
        let sdk_root = format!("--sdk_root={}", self.root.display());
        let mut args = vec![sdk_root.as_str()];
        args.extend(ids.iter().map(String::as_str));
        shell
            .run_attached(&self.sdkmanager(), &args)
            .map_err(|failure| {
                Failure(format!(
                    "{failure}\nIf sdkmanager is missing: {SDKMANAGER_INSTALL}"
                ))
            })?;
        match missing.iter().find(|package| !self.has(package)) {
            Some(package) => Err(Failure(format!(
                "sdkmanager finished but {} is still not installed. Accept its license and try again.",
                package.id()
            ))),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeRoot, FakeShell, ok};

    fn resolve(variables: &[(&str, &str)]) -> Locations {
        Locations::resolve(|name| {
            variables
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(value))
        })
    }

    #[test]
    fn locations_default_to_the_macos_folders_under_home() {
        let locations = resolve(&[("HOME", "/home/dev"), ("ANDROID_HOME", "")]);

        assert_eq!(locations.sdk, Path::new("/home/dev/Library/Android/sdk"));
        assert_eq!(locations.avd_home, Path::new("/home/dev/.android/avd"));
    }

    #[test]
    fn android_variables_override_the_default_locations() {
        let by_first_choice = resolve(&[
            ("ANDROID_HOME", "/a"),
            ("ANDROID_SDK_ROOT", "/b"),
            ("ANDROID_AVD_HOME", "/c"),
            ("ANDROID_USER_HOME", "/d"),
        ]);
        let by_fallback = resolve(&[("ANDROID_SDK_ROOT", "/b"), ("ANDROID_USER_HOME", "/d")]);

        assert_eq!(by_first_choice.sdk, Path::new("/a"));
        assert_eq!(by_first_choice.avd_home, Path::new("/c"));
        assert_eq!(by_fallback.sdk, Path::new("/b"));
        assert_eq!(by_fallback.avd_home, Path::new("/d/avd"));
    }

    #[test]
    fn image_ids_that_could_escape_the_sdk_are_rejected() {
        for package in [
            "system-images;..;aosp_atd;arm64-v8a",
            "system-images;android-31;../..;arm64-v8a",
            "system-images;android-31;aosp_atd;mips",
            "system-images;android-31;aosp_atd",
            "platforms;android-31;aosp_atd;arm64-v8a",
            "redroid/redroid:12.0.0_64only-latest",
        ] {
            assert!(ImageId::parse(package).is_err(), "{package}");
        }
    }

    #[test]
    fn an_install_that_leaves_the_package_missing_is_an_error() {
        let shell = FakeShell::new(|_| ok(""));
        let root = FakeRoot::new();

        let failure = Sdk::new(root.path())
            .install_missing(&shell, &[Package::Emulator])
            .unwrap_err();

        assert!(failure.0.contains("still not installed"), "{failure}");
    }

    #[test]
    fn the_sdk_copy_of_sdkmanager_wins_over_the_one_on_path() {
        let root = FakeRoot::new();
        let sdk = Sdk::new(root.path());

        assert_eq!(sdk.sdkmanager(), "sdkmanager");
        root.file("cmdline-tools/latest/bin/sdkmanager", "");
        assert!(
            sdk.sdkmanager()
                .ends_with("cmdline-tools/latest/bin/sdkmanager")
        );
    }
}
