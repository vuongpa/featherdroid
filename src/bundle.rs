use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::failure::Failure;
use crate::os::Os;

const NAME: &str = "Featherdroid";
const EXECUTABLE: &str = "featherdroid";
const IDENTIFIER: &str = "io.github.vuongpa.featherdroid";
const EXECUTABLE_MODE: u32 = 0o755;

pub struct AppBundle {
    directory: PathBuf,
    binary: PathBuf,
    log: PathBuf,
}

impl AppBundle {
    pub fn in_home(home: &Path, binary: PathBuf) -> AppBundle {
        AppBundle {
            directory: home.join("Applications").join(format!("{NAME}.app")),
            binary,
            log: home.join(".local/share/featherdroid/launcher.log"),
        }
    }

    pub fn install(&self, os: Os) -> Result<&Path, Failure> {
        if os != Os::MacOs {
            return Err(Failure("The app command only works on macOS.".into()));
        }
        self.write().map_err(|error| {
            Failure(format!(
                "Could not create {}: {error}",
                self.directory.display()
            ))
        })?;
        Ok(&self.directory)
    }

    fn write(&self) -> io::Result<()> {
        let contents = self.directory.join("Contents");
        let executables = contents.join("MacOS");
        fs::create_dir_all(&executables)?;
        fs::write(contents.join("Info.plist"), info_plist())?;
        let launcher = executables.join(EXECUTABLE);
        fs::write(&launcher, self.launcher())?;
        fs::set_permissions(&launcher, fs::Permissions::from_mode(EXECUTABLE_MODE))
    }

    fn launcher(&self) -> String {
        let log_directory = self.log.parent().unwrap_or(Path::new("/"));
        format!(
            "#!/bin/sh\nmkdir -p {}\nexec {} up > {} 2>&1\n",
            quoted(log_directory),
            quoted(&self.binary),
            quoted(&self.log)
        )
    }
}

fn quoted(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', "'\\''"))
}

fn info_plist() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>{EXECUTABLE}</string>
    <key>CFBundleIdentifier</key>
    <string>{IDENTIFIER}</string>
    <key>CFBundleName</key>
    <string>{NAME}</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>LSArchitecturePriority</key>
    <array>
        <string>arm64</string>
        <string>x86_64</string>
    </array>
    <key>LSUIElement</key>
    <true/>
</dict>
</plist>
"#,
        version = env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{ProcessShell, Shell};
    use crate::testing::FakeRoot;

    const LAUNCHER: &str = "Applications/Featherdroid.app/Contents/MacOS/featherdroid";

    #[test]
    fn the_launcher_runs_up_and_logs_its_output() {
        let root = FakeRoot::new();
        let home = root.path().join("it's a home");
        let binary = home.join("my tools/featherdroid");
        fs::create_dir_all(binary.parent().unwrap()).unwrap();
        fs::write(&binary, "#!/bin/sh\necho \"ran $*\"\necho oops >&2\n").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();

        AppBundle::in_home(&home, binary)
            .install(Os::MacOs)
            .unwrap();
        let launcher = home.join(LAUNCHER);
        let mode = fs::metadata(&launcher).unwrap().permissions().mode();
        ProcessShell
            .run("sh", &[&launcher.display().to_string()])
            .unwrap();

        assert_eq!(mode & 0o777, 0o755);
        assert_eq!(
            fs::read_to_string(home.join(".local/share/featherdroid/launcher.log")).unwrap(),
            "ran up\noops\n"
        );
    }

    #[test]
    fn the_bundle_names_its_executable_and_can_be_rewritten() {
        let root = FakeRoot::new();
        let bundle = AppBundle::in_home(root.path(), "/usr/local/bin/featherdroid".into());
        let plist = root
            .path()
            .join("Applications/Featherdroid.app/Contents/Info.plist");

        bundle.install(Os::MacOs).unwrap();
        let first = fs::read_to_string(&plist).unwrap();
        let installed = bundle.install(Os::MacOs).unwrap();

        assert_eq!(installed, root.path().join("Applications/Featherdroid.app"));
        assert_eq!(fs::read_to_string(&plist).unwrap(), first);
        assert!(first.contains("<key>CFBundleExecutable</key>\n    <string>featherdroid</string>"));
    }

    #[test]
    fn other_systems_get_no_bundle() {
        let root = FakeRoot::new();
        let bundle = AppBundle::in_home(root.path(), "/usr/bin/featherdroid".into());

        assert!(bundle.install(Os::Linux).is_err());
        assert!(!root.path().join("Applications").exists());
    }
}
