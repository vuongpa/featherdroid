use crate::failure::Failure;
use crate::host::Host;
use crate::tier::Tier;

#[derive(Debug, Clone)]
pub struct LaunchSpec {
    pub host: Host,
    pub tier: Tier,
    pub image: Option<String>,
    pub port: Option<u16>,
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
    pub created: &'static str,
    pub stopped_while_starting: &'static str,
    pub stopped_status: &'static str,
    pub shut_down: &'static str,
    pub mirror_install: &'static str,
    pub setup_usage: &'static str,
}

pub trait Engine {
    fn start(&self, spec: &LaunchSpec) -> Result<Started, Failure>;

    fn stop(&self) -> Result<bool, Failure>;

    fn status(&self) -> Result<Status, Failure>;

    fn adb_serial(&self) -> Result<String, Failure>;

    fn diagnostics(&self) -> String;

    fn boot_properties(&self) -> &'static [(&'static str, &'static str)];

    fn wording(&self) -> &'static Wording;
}
