use crate::device::Device;
use crate::doctor::Check;
use crate::failure::Failure;
use crate::host::Host;
use crate::os::Os;
use crate::tier::{Profile, Tier};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    Redroid,
    Emulator,
}

impl EngineKind {
    pub fn parse(name: &str) -> Option<EngineKind> {
        match name {
            "redroid" => Some(EngineKind::Redroid),
            "emulator" => Some(EngineKind::Emulator),
            _ => None,
        }
    }

    pub fn default_for(os: Os) -> EngineKind {
        match os {
            Os::MacOs => EngineKind::Emulator,
            Os::Linux => EngineKind::Redroid,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub tier: Tier,
    pub image: Option<String>,
    pub port: Option<u16>,
    pub headless: bool,
    pub memory: Option<u32>,
}

impl LaunchSpec {
    pub fn profile(&self) -> Profile {
        let profile = self.tier.profile();
        Profile {
            memory_limit: self.memory.or(profile.memory_limit),
            ..profile
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Absent,
    Running,
    Exited,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Started {
    Created,
    Reused,
}

#[derive(Debug)]
pub struct Wording {
    pub started: &'static str,
    pub crashed: &'static str,
    pub exited: &'static str,
    pub shut_down: &'static str,
}

pub enum Screen<'a> {
    Window,
    Mirror {
        device: Device<'a>,
        install_hint: &'static str,
    },
}

pub trait Engine {
    fn start(&self, host: &Host, spec: &LaunchSpec) -> Result<Started, Failure>;

    fn stop(&self) -> Result<bool, Failure>;

    fn status(&self) -> Result<Status, Failure>;

    fn device(&self) -> Result<Device<'_>, Failure>;

    fn screen(&self) -> Result<Screen<'_>, Failure>;

    fn tune(&self, _device: &Device<'_>) {}

    fn diagnostics(&self) -> String;

    fn wording(&self) -> &'static Wording;
}

pub trait Provision {
    fn default_tier(&self, host: &Host) -> Tier;

    fn requirements(&self, host: &Host) -> Vec<Check>;

    fn extras(&self) -> Vec<Check>;

    fn summary(&self, host: &Host) -> String;

    fn setup(&self) -> Result<(), Failure>;
}

pub trait Backend: Engine + Provision {}

impl<T: Engine + Provision> Backend for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_system_has_its_own_default_engine() {
        assert_eq!(EngineKind::default_for(Os::MacOs), EngineKind::Emulator);
        assert_eq!(EngineKind::default_for(Os::Linux), EngineKind::Redroid);
    }
}
