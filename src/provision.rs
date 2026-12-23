use crate::doctor::Check;
use crate::failure::Failure;
use crate::host::Host;

pub trait Provision {
    fn host(&self) -> Result<Host, Failure>;

    fn required_checks(&self, host: &Host) -> Vec<Check>;

    fn optional_checks(&self, host: &Host) -> Vec<Check>;

    fn setup(&self) -> Result<(), Failure>;
}
