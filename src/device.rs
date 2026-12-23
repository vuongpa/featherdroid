use std::io;

use crate::failure::Failure;
use crate::shell::Shell;

const ANIMATION_SETTINGS: [&str; 3] = [
    "window_animation_scale",
    "transition_animation_scale",
    "animator_duration_scale",
];

const MIRROR_FLAGS: [&str; 5] = ["--window-title", "featherdroid", "-b", "4M", "--no-mipmaps"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Boot {
    Unreachable,
    Booting,
    Completed,
}

pub struct Device<'a> {
    shell: &'a dyn Shell,
    serial: String,
}

impl<'a> Device<'a> {
    pub fn new(shell: &'a dyn Shell, serial: String) -> Device<'a> {
        Device { shell, serial }
    }

    pub fn serial(&self) -> &str {
        &self.serial
    }

    pub fn connect(&self) -> Result<(), Failure> {
        self.shell.run("adb", &["connect", &self.serial])?;
        Ok(())
    }

    pub fn disconnect(&self) {
        let _ = self.shell.capture("adb", &["disconnect", &self.serial]);
    }

    pub fn boot(&self) -> Boot {
        match self.adb(&["shell", "getprop", "sys.boot_completed"]) {
            Ok(value) if value == "1" => Boot::Completed,
            Ok(_) => Boot::Booting,
            Err(_) => Boot::Unreachable,
        }
    }

    pub fn disable_animations(&self) -> Result<(), Failure> {
        for setting in ANIMATION_SETTINGS {
            self.adb(&["shell", "settings", "put", "global", setting, "0"])?;
        }
        Ok(())
    }

    pub fn install(&self, apk: &str) -> Result<(), Failure> {
        let report = self.adb(&["install", "-r", apk])?;
        if report.contains("Failure") {
            return Err(Failure(format!("APK installation failed:\n{report}")));
        }
        Ok(())
    }

    pub fn mirror(&self) -> Result<(), Failure> {
        let major = scrcpy_major_version(self.shell)?;
        let mut args = vec!["-s", &self.serial];
        args.extend(MIRROR_FLAGS);
        if major >= 2 {
            args.push("--no-audio");
        }
        self.shell.run_attached("scrcpy", &args)
    }

    fn adb(&self, args: &[&str]) -> Result<String, Failure> {
        let mut full = vec!["-s", &self.serial];
        full.extend(args);
        self.shell.run("adb", &full)
    }
}

fn scrcpy_major_version(shell: &dyn Shell) -> Result<u32, Failure> {
    let output = shell.capture("scrcpy", &["--version"]).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            Failure("scrcpy is not installed. Install it: sudo apt install scrcpy".to_string())
        } else {
            Failure(format!("Could not run scrcpy: {error}"))
        }
    })?;
    Ok(output
        .stdout
        .split_whitespace()
        .nth(1)
        .and_then(|version| version.split('.').next())
        .and_then(|major| major.parse().ok())
        .unwrap_or(1))
}
