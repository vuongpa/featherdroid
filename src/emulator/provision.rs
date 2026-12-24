use std::fs;

use crate::doctor::{Check, Problem, program_version};
use crate::emulator::Installation;
use crate::emulator::avd::AVD_NAME;
use crate::failure::Failure;
use crate::host::Host;
use crate::provision::Provision;
use crate::shell::Shell;

const DEVICE_PROFILE: &str = "pixel";
const SETUP: &str = "featherdroid setup --game";

pub struct EmulatorProvision<'a> {
    shell: &'a dyn Shell,
    installation: Installation,
    platform: &'a dyn Provision,
}

impl<'a> EmulatorProvision<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        installation: Installation,
        platform: &'a dyn Provision,
    ) -> EmulatorProvision<'a> {
        EmulatorProvision {
            shell,
            installation,
            platform,
        }
    }

    fn system_image(&self) -> String {
        format!(
            "system-images;android-30;google_apis_playstore;{}",
            self.installation.abi
        )
    }

    fn missing_sdkmanager(&self) -> Failure {
        let sdk = &self.installation.sdk;
        let fix = if self.installation.mac {
            "brew install --cask android-commandlinetools temurin".to_string()
        } else {
            format!(
                "install the Android command-line tools into {}/cmdline-tools/latest, or set ANDROID_HOME",
                sdk.root().display()
            )
        };
        Failure(format!(
            "sdkmanager not found at {}\nFix: {fix}",
            sdk.sdkmanager().display()
        ))
    }

    fn install_packages(&self) -> Result<(), Failure> {
        let sdk = &self.installation.sdk;
        if !sdk.sdkmanager().is_file() {
            return Err(self.missing_sdkmanager());
        }
        let sdkmanager = sdk.sdkmanager().display().to_string();
        let sdk_root = format!("--sdk_root={}", sdk.root().display());
        for package in ["platform-tools", "emulator", &self.system_image()] {
            self.shell
                .run_attached(&sdkmanager, &[&sdk_root, package])?;
        }
        Ok(())
    }

    fn create_virtual_device(&self) -> Result<(), Failure> {
        let avd = &self.installation.avd;
        if avd.exists() {
            println!("The {AVD_NAME} virtual device already exists.");
            return Ok(());
        }
        fs::create_dir_all(avd.home()).map_err(|error| {
            Failure(format!(
                "Could not create {}: {error}",
                avd.home().display()
            ))
        })?;
        let sdk = &self.installation.sdk;
        let root = sdk.root().display();
        let environment = [
            format!("ANDROID_HOME={root}"),
            format!("ANDROID_SDK_ROOT={root}"),
            format!("ANDROID_AVD_HOME={}", avd.home().display()),
        ];
        let avdmanager = sdk.avdmanager().display().to_string();
        let image = self.system_image();
        let mut args: Vec<&str> = environment.iter().map(String::as_str).collect();
        args.extend([
            avdmanager.as_str(),
            "create",
            "avd",
            "--name",
            AVD_NAME,
            "--package",
            &image,
            "--device",
            DEVICE_PROFILE,
        ]);
        self.shell.run_attached("env", &args).map_err(|failure| {
            Failure(format!(
                "{failure}\nIf Java is missing: brew install --cask temurin"
            ))
        })?;
        if avd.exists() {
            Ok(())
        } else {
            Err(Failure(format!(
                "avdmanager did not create the virtual device in {}",
                avd.home().display()
            )))
        }
    }
}

fn present(found: bool, location: String) -> Result<String, Problem> {
    if found {
        Ok(location)
    } else {
        Err(Problem {
            reason: format!("not found at {location}"),
            fix: SETUP.to_string(),
        })
    }
}

impl Provision for EmulatorProvision<'_> {
    fn host(&self) -> Result<Host, Failure> {
        self.platform.host()
    }

    fn required_checks(&self, _host: &Host) -> Vec<Check> {
        let emulator = self.installation.sdk.emulator();
        let avd = &self.installation.avd;
        vec![
            Check::required(
                "emulator",
                present(emulator.is_file(), emulator.display().to_string()),
            ),
            Check::required("adb", program_version(self.shell, "adb", "version", SETUP)),
            Check::required(
                "virtual device",
                present(avd.exists(), avd.home().display().to_string()),
            ),
        ]
    }

    fn optional_checks(&self, host: &Host) -> Vec<Check> {
        vec![Check::optional(
            "machine",
            Ok(format!("RAM {} MB, {} cores", host.mem_mb, host.cores)),
        )]
    }

    fn setup(&self) -> Result<(), Failure> {
        self.install_packages()?;
        self.create_virtual_device()?;
        println!("Setup is done. Start Android with: featherdroid up --game");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakePlatform, FakeSdk};

    #[test]
    fn setup_installs_packages_and_creates_the_device_once() {
        let sdk = FakeSdk::with_tools();
        let shell = sdk.shell();
        let platform = FakePlatform;
        let provision = sdk.provision(&shell, &platform);

        provision.setup().unwrap();
        provision.setup().unwrap();

        let root = sdk.root();
        let sdkmanager = format!("{root}/cmdline-tools/latest/bin/sdkmanager --sdk_root={root}");
        assert_eq!(
            shell.calls_starting_with(&sdkmanager)[..3],
            [
                format!("{sdkmanager} platform-tools"),
                format!("{sdkmanager} emulator"),
                format!("{sdkmanager} system-images;android-30;google_apis_playstore;arm64-v8a"),
            ]
        );
        let creations = shell.calls_starting_with("env ");
        assert_eq!(creations.len(), 1);
        assert!(creations[0].ends_with(
            "avdmanager create avd --name featherdroid \
             --package system-images;android-30;google_apis_playstore;arm64-v8a --device pixel"
        ));
    }

    #[test]
    fn setup_without_command_line_tools_names_the_fix() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell();
        let platform = FakePlatform;

        let failure = sdk.provision(&shell, &platform).setup().unwrap_err();

        assert!(
            failure
                .0
                .contains("brew install --cask android-commandlinetools temurin"),
            "{failure}"
        );
        assert!(shell.calls().is_empty());
    }
}
