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
    link: Link,
}

enum Link {
    Tcp,
    Local { adb: String },
}

impl<'a> Device<'a> {
    pub fn over_tcp(shell: &'a dyn Shell, serial: String) -> Device<'a> {
        Device {
            shell,
            serial,
            link: Link::Tcp,
        }
    }

    pub fn local(shell: &'a dyn Shell, serial: String, adb: String) -> Device<'a> {
        Device {
            shell,
            serial,
            link: Link::Local { adb },
        }
    }

    pub fn serial(&self) -> &str {
        &self.serial
    }

    pub fn connect(&self) -> Result<(), Failure> {
        if let Link::Tcp = self.link {
            self.shell.run(self.program(), &["connect", &self.serial])?;
        }
        Ok(())
    }

    pub fn disconnect(&self) {
        if let Link::Tcp = self.link {
            let _ = self
                .shell
                .capture(self.program(), &["disconnect", &self.serial]);
        }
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

    pub fn disable_package(&self, package: &str) -> Result<(), Failure> {
        self.adb(&["shell", "pm", "disable-user", "--user", "0", package])?;
        Ok(())
    }

    pub fn mirror(&self, install_hint: &str) -> Result<(), Failure> {
        let major = scrcpy_major_version(self.shell, install_hint)?;
        let mut args = vec!["-s", &self.serial];
        args.extend(MIRROR_FLAGS);
        if major >= 2 {
            args.push("--no-audio");
        }
        match &self.link {
            Link::Tcp => self.shell.run_attached("scrcpy", &args),
            Link::Local { adb } => {
                let adb = format!("ADB={adb}");
                let mut full = vec![adb.as_str(), "scrcpy"];
                full.extend(args);
                self.shell.run_attached("env", &full)
            }
        }
    }

    fn program(&self) -> &str {
        match &self.link {
            Link::Tcp => "adb",
            Link::Local { adb } => adb,
        }
    }

    fn adb(&self, args: &[&str]) -> Result<String, Failure> {
        let mut full = vec!["-s", &self.serial];
        full.extend(args);
        self.shell.run(self.program(), &full)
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
