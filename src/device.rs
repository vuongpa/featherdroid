use std::io;

use crate::failure::Failure;
use crate::shell::Shell;

const ANIMATION_SETTINGS: [&str; 3] = [
    "window_animation_scale",
    "transition_animation_scale",
    "animator_duration_scale",
];

const SCREENSHOT: &str = "/data/local/tmp/featherdroid-screenshot.png";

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
        if self.is_networked() {
            self.shell.run("adb", &["connect", &self.serial])?;
        }
        Ok(())
    }

    pub fn disconnect(&self) {
        if self.is_networked() {
            let _ = self.shell.capture("adb", &["disconnect", &self.serial]);
        }
    }

    pub fn run_shell(&self, command: &[&str]) -> Result<(), Failure> {
        let mut args = vec!["shell"];
        args.extend(command);
        self.adb(&args)?;
        Ok(())
    }

    pub fn boot(&self) -> Boot {
        match self.adb(&["shell", "getprop", "sys.boot_completed"]) {
            Ok(value) if value == "1" => Boot::Completed,
            Ok(_) => Boot::Booting,
            Err(_) => Boot::Unreachable,
        }
    }

    pub fn renderer(&self) -> Result<String, Failure> {
        let report = self.adb(&["shell", "dumpsys", "SurfaceFlinger"])?;
        report
            .lines()
            .find_map(|line| line.trim().strip_prefix("GLES: "))
            .map(str::to_string)
            .ok_or_else(|| Failure("Android did not name its renderer.".into()))
    }

    pub fn press(&self, keycode: u32) -> Result<(), Failure> {
        self.run_shell(&["input", "keyevent", &keycode.to_string()])
    }

    pub fn screenshot(&self, file: &str) -> Result<(), Failure> {
        self.run_shell(&["screencap", "-p", SCREENSHOT])?;
        self.adb(&["pull", SCREENSHOT, file])?;
        self.run_shell(&["rm", SCREENSHOT])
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

    pub fn mirror(&self, install_hint: &str) -> Result<(), Failure> {
        let major = scrcpy_major_version(self.shell, install_hint)?;
        let mut args = vec!["-s", &self.serial];
        args.extend(MIRROR_FLAGS);
        if major >= 2 {
            args.push("--no-audio");
        }
        self.shell.run_attached("scrcpy", &args)
    }

    fn is_networked(&self) -> bool {
        self.serial.contains(':')
    }

    fn adb(&self, args: &[&str]) -> Result<String, Failure> {
        let mut full = vec!["-s", &self.serial];
        full.extend(args);
        self.shell.run("adb", &full)
    }
}

fn scrcpy_major_version(shell: &dyn Shell, install_hint: &str) -> Result<u32, Failure> {
    let output = shell.capture("scrcpy", &["--version"]).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            Failure(format!(
                "scrcpy is not installed. Install it: {install_hint}"
            ))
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
