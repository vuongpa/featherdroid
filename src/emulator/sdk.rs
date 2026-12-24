use std::path::{Path, PathBuf};

const HOMEBREW_ROOT: &str = "/opt/homebrew/share/android-commandlinetools";
const INTEL_HOMEBREW_ROOT: &str = "/usr/local/share/android-commandlinetools";

#[derive(Debug, Clone)]
pub struct AndroidSdk {
    root: PathBuf,
}

impl AndroidSdk {
    pub fn locate(mac: bool, configured: Option<PathBuf>, candidates: &[PathBuf]) -> AndroidSdk {
        let fallback = if mac {
            candidates.first()
        } else {
            candidates.last()
        };
        let root = configured
            .iter()
            .chain(candidates)
            .find(|path| AndroidSdk::sdkmanager_in(path).is_file())
            .cloned()
            .or(configured)
            .or_else(|| candidates.iter().find(|path| path.is_dir()).cloned())
            .or_else(|| fallback.cloned())
            .unwrap_or_default();
        AndroidSdk { root }
    }

    pub fn candidates(home: &Path) -> [PathBuf; 4] {
        [
            PathBuf::from(HOMEBREW_ROOT),
            PathBuf::from(INTEL_HOMEBREW_ROOT),
            home.join("Library/Android/sdk"),
            home.join("Android/Sdk"),
        ]
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn sdkmanager(&self) -> PathBuf {
        AndroidSdk::sdkmanager_in(&self.root)
    }

    fn sdkmanager_in(root: &Path) -> PathBuf {
        root.join("cmdline-tools/latest/bin/sdkmanager")
    }

    pub fn avdmanager(&self) -> PathBuf {
        self.root.join("cmdline-tools/latest/bin/avdmanager")
    }

    pub fn emulator(&self) -> PathBuf {
        self.root.join("emulator/emulator")
    }

    pub fn adb(&self) -> PathBuf {
        self.root.join("platform-tools/adb")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;

    fn candidates(root: &FakeRoot) -> [PathBuf; 3] {
        ["brew", "library", "linux"].map(|name| root.path().join(name))
    }

    #[test]
    fn both_homebrew_prefixes_are_searched() {
        let found = AndroidSdk::candidates(Path::new("/home/me"));

        assert!(found.contains(&"/opt/homebrew/share/android-commandlinetools".into()));
        assert!(found.contains(&"/usr/local/share/android-commandlinetools".into()));
    }

    #[test]
    fn the_configured_root_wins_over_existing_directories() {
        let root = FakeRoot::new();
        root.file("brew/marker", "");

        let sdk = AndroidSdk::locate(true, Some("/custom".into()), &candidates(&root));

        assert_eq!(sdk.root(), Path::new("/custom"));
    }

    #[test]
    fn a_root_without_command_line_tools_gives_way_to_one_that_has_them() {
        let root = FakeRoot::new();
        root.file("studio/marker", "");
        root.file("brew/cmdline-tools/latest/bin/sdkmanager", "");

        let sdk = AndroidSdk::locate(true, Some(root.path().join("studio")), &candidates(&root));

        assert_eq!(sdk.root(), root.path().join("brew"));
    }

    #[test]
    fn the_first_existing_candidate_is_used() {
        let root = FakeRoot::new();
        root.file("library/marker", "");
        root.file("linux/marker", "");

        let sdk = AndroidSdk::locate(true, None, &candidates(&root));

        assert_eq!(sdk.root(), root.path().join("library"));
        assert_eq!(sdk.adb(), root.path().join("library/platform-tools/adb"));
    }

    #[test]
    fn without_any_sdk_each_system_names_its_usual_location() {
        let root = FakeRoot::new();

        let mac = AndroidSdk::locate(true, None, &candidates(&root));
        let linux = AndroidSdk::locate(false, None, &candidates(&root));

        assert_eq!(mac.root(), root.path().join("brew"));
        assert_eq!(linux.root(), root.path().join("linux"));
    }
}
