use std::fs;

use crate::doctor::{Check, Problem, program_version};
use crate::emulator::Installation;
use crate::emulator::avd::AVD_NAME;
use crate::emulator::frontend::Frontend;
use crate::emulator::installer::Installer;
use crate::emulator::packages::{License, Package, packages};
use crate::failure::Failure;
use crate::host::Host;
use crate::provision::Provision;
use crate::shell::Shell;

const SETUP: &str = "featherdroid setup --game";

pub struct EmulatorProvision<'a> {
    shell: &'a dyn Shell,
    installation: Installation,
    platform: &'a dyn Provision,
    frontend: &'a dyn Frontend,
}

impl<'a> EmulatorProvision<'a> {
    pub fn new(
        shell: &'a dyn Shell,
        installation: Installation,
        platform: &'a dyn Provision,
        frontend: &'a dyn Frontend,
    ) -> EmulatorProvision<'a> {
        EmulatorProvision {
            shell,
            installation,
            platform,
            frontend,
        }
    }

    fn missing_packages(&self) -> Result<Vec<&'static Package>, Failure> {
        let Installation { mac, abi, sdk, .. } = &self.installation;
        if sdk.is_complete(abi) {
            return Ok(Vec::new());
        }
        let known = packages(*mac, abi).ok_or_else(|| {
            Failure(
                "featherdroid can download Android only for an Apple Silicon Mac or Linux x86_64. \
                 Set ANDROID_HOME to an Android SDK that has the emulator, platform tools and \
                 the Android 11 Google Play image."
                    .into(),
            )
        })?;
        Ok(known
            .iter()
            .filter(|package| !package.installed_in(sdk.root()))
            .collect())
    }

    fn require_consent(&self, missing: &[&Package]) -> Result<(), Failure> {
        let records = self.installation.state_directory.join("licenses");
        let mut pending: Vec<&License> = Vec::new();
        for package in missing {
            let record = records.join(package.license.id);
            let accepted =
                fs::read_to_string(record).is_ok_and(|text| text == package.license.text);
            if !accepted && !pending.contains(&package.license) {
                pending.push(package.license);
            }
        }
        if pending.is_empty() {
            return Ok(());
        }
        if !self.frontend.accept_licenses(&pending)? {
            return Err(Failure(
                "Google's licenses were not accepted, so nothing was downloaded.".into(),
            ));
        }
        let failed = |error| Failure(format!("Could not record your answer: {error}"));
        fs::create_dir_all(&records).map_err(failed)?;
        for license in pending {
            fs::write(records.join(license.id), license.text).map_err(failed)?;
        }
        Ok(())
    }

    fn install_packages(&self) -> Result<(), Failure> {
        let missing = self.missing_packages()?;
        if missing.is_empty() {
            return Ok(());
        }
        self.require_consent(&missing)?;
        let sdk = self.installation.sdk.root();
        Installer {
            shell: self.shell,
            frontend: self.frontend,
            mac: self.installation.mac,
            sdk,
            downloads: self.installation.state_directory.join("downloads"),
        }
        .install(&missing)?;
        let platforms = sdk.join("platforms");
        fs::create_dir_all(&platforms)
            .map_err(|error| Failure(format!("Could not create {}: {error}", platforms.display())))
    }

    fn create_virtual_device(&self) -> Result<(), Failure> {
        let avd = &self.installation.avd;
        if avd.exists() {
            println!("The {AVD_NAME} virtual device already exists.");
            return Ok(());
        }
        avd.create(self.installation.abi)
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
        let sdk = &self.installation.sdk;
        let emulator = sdk.emulator();
        let image = sdk.system_image(self.installation.abi);
        let avd = &self.installation.avd;
        vec![
            Check::required(
                "emulator",
                present(emulator.is_file(), emulator.display().to_string()),
            ),
            Check::required("adb", program_version(self.shell, "adb", "version", SETUP)),
            Check::required(
                "system image",
                present(image.is_file(), image.display().to_string()),
            ),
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
    use crate::emulator::packages::{SDK_LICENSE, TRANSLATION_LICENSE};
    use crate::testing::{FakeFrontend, FakePlatform, FakeSdk, fail, ok};
    use std::fs::File;
    use std::path::PathBuf;

    const COMPONENTS: [&str; 3] = [
        "platform-tools/adb",
        "emulator/emulator",
        "system-images/android-30/google_apis_playstore/arm64-v8a/system.img",
    ];

    fn setup(sdk: &FakeSdk, shell: &crate::testing::FakeShell) -> Result<(), Failure> {
        let platform = FakePlatform;
        let frontend = FakeFrontend::accepting();
        sdk.provision(shell, &platform, &frontend).setup()
    }

    fn downloads(sdk: &FakeSdk) -> PathBuf {
        sdk.state().join("downloads")
    }

    #[test]
    fn setup_downloads_verifies_unpacks_and_creates_the_device() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell();
        let platform = FakePlatform;
        let frontend = FakeFrontend::accepting();
        let provision = sdk.provision(&shell, &platform, &frontend);

        provision.setup().unwrap();
        provision.setup().unwrap();

        let downloaded: Vec<String> = shell
            .calls_starting_with("curl ")
            .iter()
            .map(|call| call.rsplit(' ').next().unwrap().to_string())
            .collect();
        assert_eq!(
            downloaded,
            packages(true, "arm64-v8a")
                .unwrap()
                .each_ref()
                .map(Package::url)
        );
        assert_eq!(shell.calls_starting_with("shasum -a 1 ").len(), 3);
        for component in COMPONENTS {
            assert!(sdk.path().join(component).is_file(), "{component}");
        }
        assert!(sdk.path().join("platforms").is_dir());
        assert!(!sdk.path().join(".staging").exists());
        assert_eq!(fs::read_dir(downloads(&sdk)).unwrap().count(), 0);
        assert!(sdk.config().contains("PlayStore.enabled=true\n"));
        assert_eq!(
            frontend.asked(),
            [vec![SDK_LICENSE.id, TRANSLATION_LICENSE.id]]
        );
    }

    #[test]
    fn nothing_is_downloaded_before_the_licenses_are_accepted() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell();
        let platform = FakePlatform;
        let frontend = FakeFrontend::declining();

        let failure = sdk
            .provision(&shell, &platform, &frontend)
            .setup()
            .unwrap_err();

        assert!(failure.0.contains("not accepted"), "{failure}");
        assert!(shell.calls().is_empty());
        assert!(!sdk.path().join("emulator").exists());
        assert!(!sdk.state().join("licenses").exists());
    }

    #[test]
    fn an_accepted_license_is_not_asked_for_again() {
        let sdk = FakeSdk::empty();
        let broken = sdk.shell_failing("curl ");
        let platform = FakePlatform;
        let frontend = FakeFrontend::accepting();

        for _ in 0..2 {
            assert!(
                sdk.provision(&broken, &platform, &frontend)
                    .setup()
                    .is_err()
            );
        }

        assert_eq!(frontend.asked().len(), 1);
    }

    #[test]
    fn a_complete_sdk_is_used_without_downloading_or_asking() {
        let sdk = FakeSdk::with_tools();
        let shell = sdk.shell();
        let platform = FakePlatform;
        let frontend = FakeFrontend::declining();

        sdk.provision(&shell, &platform, &frontend).setup().unwrap();

        assert!(shell.calls().is_empty());
        assert!(frontend.asked().is_empty());
        assert!(sdk.config().contains("PlayStore.enabled=true\n"));
    }

    #[test]
    fn an_existing_virtual_device_is_left_alone() {
        let sdk = FakeSdk::ready();
        let before = sdk.config();

        setup(&sdk, &sdk.shell()).unwrap();

        assert_eq!(sdk.config(), before);
    }

    #[test]
    fn a_damaged_download_is_deleted_and_nothing_is_installed() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell_answering("shasum ", || ok("0000  archive\n"));

        let failure = setup(&sdk, &shell).unwrap_err();

        assert!(failure.0.contains("checksum mismatch"), "{failure}");
        assert_eq!(fs::read_dir(downloads(&sdk)).unwrap().count(), 0);
        assert!(!sdk.path().join("platform-tools").exists());
        assert!(shell.calls_starting_with("unzip ").is_empty());
    }

    #[test]
    fn an_interrupted_unpack_installs_nothing_and_the_next_run_finishes() {
        let sdk = FakeSdk::empty();
        let interrupted = sdk.shell_answering("unzip ", || fail("No space left on device"));

        let failure = setup(&sdk, &interrupted).unwrap_err();

        assert!(failure.0.contains("free disk space"), "{failure}");
        assert!(!sdk.path().join("platform-tools").exists());
        setup(&sdk, &sdk.shell()).unwrap();
        for component in COMPONENTS {
            assert!(sdk.path().join(component).is_file(), "{component}");
        }
    }

    #[test]
    fn a_failed_download_keeps_the_partial_file_for_resuming() {
        let sdk = FakeSdk::empty();
        fs::create_dir_all(downloads(&sdk)).unwrap();
        let partial = downloads(&sdk).join("platform-tools_r37.0.3-darwin.zip");
        fs::write(&partial, "half").unwrap();
        let shell = sdk.shell_failing("curl ");

        let failure = setup(&sdk, &shell).unwrap_err();

        assert!(failure.0.contains("resume"), "{failure}");
        assert_eq!(fs::read_to_string(&partial).unwrap(), "half");
        assert!(shell.calls_starting_with("curl ")[0].contains(" --continue-at - "));
    }

    #[test]
    fn a_finished_download_is_not_fetched_again() {
        let sdk = FakeSdk::empty();
        fs::create_dir_all(downloads(&sdk)).unwrap();
        let tools = &packages(true, "arm64-v8a").unwrap()[0];
        File::create(downloads(&sdk).join(tools.file))
            .unwrap()
            .set_len(tools.size)
            .unwrap();
        let shell = sdk.shell();

        setup(&sdk, &shell).unwrap();

        assert_eq!(shell.calls_starting_with("curl ").len(), 2);
    }

    #[test]
    fn cancelling_stops_before_the_download() {
        let sdk = FakeSdk::empty();
        let shell = sdk.shell();
        let platform = FakePlatform;
        let frontend = FakeFrontend::accepting();
        frontend.cancel();

        let failure = sdk
            .provision(&shell, &platform, &frontend)
            .setup()
            .unwrap_err();

        assert!(failure.0.contains("cancelled"), "{failure}");
        assert!(shell.calls().is_empty());
    }
}
