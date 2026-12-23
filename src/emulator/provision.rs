use crate::doctor::{Check, Problem, program_version};
use crate::emulator::avd::Avd;
use crate::emulator::sdk::{ImageId, Locations, Package, Sdk};
use crate::emulator::{MIRROR_INSTALL, SDKMANAGER_INSTALL};
use crate::failure::Failure;
use crate::host::{Host, available_cores};
use crate::provision::Provision;
use crate::shell::Shell;
use crate::tier::Tier;

const SETUP_FIX: &str = "featherdroid setup";

pub struct EmulatorProvision<'a> {
    shell: &'a dyn Shell,
    sdk: Sdk,
    avd: Avd,
}

impl<'a> EmulatorProvision<'a> {
    pub fn new(shell: &'a dyn Shell, locations: &Locations) -> EmulatorProvision<'a> {
        EmulatorProvision {
            shell,
            sdk: Sdk::new(&locations.sdk),
            avd: Avd::new(&locations.avd_home),
        }
    }

    fn hypervisor(&self) -> Result<String, Problem> {
        let output = self
            .shell
            .capture(&self.sdk.emulator(), &["-accel-check"])
            .map_err(|error| Problem {
                reason: format!("could not run the emulator: {error}"),
                fix: SETUP_FIX.to_string(),
            })?;
        if output.success {
            return Ok("hardware acceleration works".to_string());
        }
        Err(Problem {
            reason: format!("{}{}", output.stdout, output.stderr)
                .trim()
                .to_string(),
            fix:
                "close other virtual machines and check that this Mac supports Hypervisor.Framework"
                    .to_string(),
        })
    }

    fn system_image(&self) -> Result<String, Problem> {
        let image = ImageId::native();
        if self.sdk.has(&Package::Image(&image)) {
            Ok(image.package())
        } else {
            Err(Problem {
                reason: format!("{} is not installed", image.package()),
                fix: SETUP_FIX.to_string(),
            })
        }
    }
}

impl Provision for EmulatorProvision<'_> {
    fn host(&self) -> Result<Host, Failure> {
        let bytes = self.shell.run("sysctl", &["-n", "hw.memsize"])?;
        let mem_mb = bytes
            .parse::<u64>()
            .ok()
            .and_then(|bytes| u32::try_from(bytes / 1024 / 1024).ok())
            .ok_or_else(|| Failure(format!("Unexpected output of sysctl hw.memsize: {bytes}")))?;
        Ok(Host {
            mem_mb,
            cores: available_cores(),
        })
    }

    fn required_checks(&self, _host: &Host) -> Vec<Check> {
        vec![
            Check::required(
                "emulator",
                program_version(self.shell, &self.sdk.emulator(), "-version", SETUP_FIX),
            ),
            Check::required("hypervisor", self.hypervisor()),
            Check::required(
                "adb",
                program_version(self.shell, "adb", "version", SETUP_FIX),
            ),
        ]
    }

    fn optional_checks(&self, host: &Host) -> Vec<Check> {
        let machine = format!(
            "RAM {} MB, {} cores -> tier {}",
            host.mem_mb,
            host.cores,
            Tier::of(host).name()
        );
        vec![
            Check::optional(
                "sdkmanager",
                program_version(
                    self.shell,
                    &self.sdk.sdkmanager(),
                    "--version",
                    SDKMANAGER_INSTALL,
                ),
            ),
            Check::optional("system image", self.system_image()),
            Check::optional(
                "scrcpy",
                program_version(self.shell, "scrcpy", "--version", MIRROR_INSTALL),
            ),
            Check::optional("machine", Ok(machine)),
        ]
    }

    fn setup(&self) -> Result<(), Failure> {
        let native = ImageId::native();
        self.sdk.install_missing(
            self.shell,
            &[
                Package::Emulator,
                Package::PlatformTools,
                Package::Image(&native),
            ],
        )?;
        if !self.avd.exists() {
            let host = self.host()?;
            let image = self.avd.select_image(None)?;
            self.avd.write(&image, Tier::of(&host), host.cores)?;
        }
        println!("Everything is ready. Start Android with: featherdroid up");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doctor::{examine, preflight};
    use crate::testing::{FakeEmulator, host};
    use std::fs;

    #[test]
    fn setup_downloads_everything_once_and_leaves_the_avd_alone_afterwards() {
        let mac = FakeEmulator::empty();
        let shell = mac.shell();
        let provision = EmulatorProvision::new(&shell, &mac.locations());
        let config = mac.root().join("avd/featherdroid.avd/config.ini");

        provision.setup().unwrap();
        let written = fs::read_to_string(&config).unwrap();
        fs::write(&config, format!("{written}edited=yes\n")).unwrap();
        provision.setup().unwrap();

        assert_eq!(
            mac.downloads(&shell),
            [format!(
                "sdkmanager --sdk_root={}/sdk emulator platform-tools {}",
                mac.root().display(),
                ImageId::native().package()
            )]
        );
        assert!(mac.root().join("avd/featherdroid.ini").is_file());
        assert!(
            fs::read_to_string(&config)
                .unwrap()
                .ends_with("edited=yes\n")
        );
        assert!(mac.launches(&shell).is_empty());
    }

    #[test]
    fn a_missing_emulator_sends_the_user_to_setup() {
        let mac = FakeEmulator::empty();
        let shell = mac.shell();
        let provision = EmulatorProvision::new(&shell, &mac.locations());

        let failure = preflight(&provision, &host()).unwrap_err();

        assert!(failure.0.contains("emulator: not installed"), "{failure}");
        assert!(failure.0.contains("Fix: featherdroid setup"), "{failure}");
    }

    #[test]
    fn a_missing_image_does_not_block_up() {
        let mac = FakeEmulator::installed().without_image();
        let shell = mac.shell();
        let provision = EmulatorProvision::new(&shell, &mac.locations());

        preflight(&provision, &host()).unwrap();

        let checks = examine(&provision, &host());
        let image = checks.iter().find(|c| c.name == "system image").unwrap();
        assert!(
            image.render().starts_with("[missing]"),
            "{}",
            image.render()
        );
    }

    #[test]
    fn the_host_memory_comes_from_sysctl() {
        let mac = FakeEmulator::installed();
        let shell = mac.shell();

        let host = EmulatorProvision::new(&shell, &mac.locations())
            .host()
            .unwrap();

        assert_eq!(host.mem_mb, 16384);
    }
}
