use std::path::{Path, PathBuf};

const HOMEBREW_ROOT: &str = "/opt/homebrew/share/android-commandlinetools";
const INTEL_HOMEBREW_ROOT: &str = "/usr/local/share/android-commandlinetools";

#[derive(Debug, Clone)]
pub struct AndroidSdk {
    root: PathBuf,
}

impl AndroidSdk {
    pub fn locate(
        configured: Option<PathBuf>,
        candidates: &[PathBuf],
        owned: PathBuf,
        abi: &str,
    ) -> AndroidSdk {
        let root = configured
            .iter()
            .chain(candidates)
            .find(|path| AndroidSdk::at(path).is_complete(abi))
            .cloned()
            .unwrap_or(owned);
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

    pub fn emulator(&self) -> PathBuf {
        self.root.join("emulator/emulator")
    }

    pub fn adb(&self) -> PathBuf {
        self.root.join("platform-tools/adb")
    }

    pub fn system_image(&self, abi: &str) -> PathBuf {
        self.root.join(format!(
            "system-images/android-30/google_apis_playstore/{abi}/system.img"
        ))
    }

    pub fn is_complete(&self, abi: &str) -> bool {
        self.emulator().is_file() && self.adb().is_file() && self.system_image(abi).is_file()
    }

    fn at(root: &Path) -> AndroidSdk {
        AndroidSdk {
            root: root.to_path_buf(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FakeRoot;

    const ABI: &str = "arm64-v8a";

    fn complete(root: &FakeRoot, name: &str) {
        for file in [
            "emulator/emulator",
            "platform-tools/adb",
            "system-images/android-30/google_apis_playstore/arm64-v8a/system.img",
        ] {
            root.file(&format!("{name}/{file}"), "");
        }
    }

    fn locate(root: &FakeRoot, configured: Option<&str>) -> PathBuf {
        let candidates = ["brew", "library"].map(|name| root.path().join(name));
        AndroidSdk::locate(
            configured.map(|name| root.path().join(name)),
            &candidates,
            root.path().join("owned"),
            ABI,
        )
        .root()
        .strip_prefix(root.path())
        .unwrap()
        .to_path_buf()
    }

    #[test]
    fn both_homebrew_prefixes_are_searched() {
        let found = AndroidSdk::candidates(Path::new("/home/me"));

        assert!(found.contains(&"/opt/homebrew/share/android-commandlinetools".into()));
        assert!(found.contains(&"/usr/local/share/android-commandlinetools".into()));
    }

    #[test]
    fn a_complete_sdk_is_used_and_the_configured_one_comes_first() {
        let root = FakeRoot::new();
        complete(&root, "library");

        assert_eq!(locate(&root, None), Path::new("library"));

        complete(&root, "custom");

        assert_eq!(locate(&root, Some("custom")), Path::new("custom"));
    }

    #[test]
    fn a_partial_sdk_is_passed_over() {
        let root = FakeRoot::new();
        root.file("custom/emulator/emulator", "");
        root.file("brew/platform-tools/adb", "");
        complete(&root, "library");

        assert_eq!(locate(&root, Some("custom")), Path::new("library"));
    }

    #[test]
    fn without_a_complete_sdk_the_owned_directory_is_used() {
        let root = FakeRoot::new();
        root.file("brew/emulator/emulator", "");

        assert_eq!(locate(&root, Some("brew")), Path::new("owned"));
    }
}
