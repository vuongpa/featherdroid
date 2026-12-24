use std::path::Path;

use crate::emulator::packages::License;
use crate::failure::Failure;

pub struct Step<'a> {
    pub message: String,
    pub done: u64,
    pub total: u64,
    pub file: Option<&'a Path>,
}

impl Step<'_> {
    pub fn untimed(message: &str) -> Step<'static> {
        Step {
            message: message.to_string(),
            done: 0,
            total: 0,
            file: None,
        }
    }
}

pub trait Frontend {
    fn accept_licenses(&self, licenses: &[&License]) -> Result<bool, Failure>;

    fn progress(&self, step: &Step<'_>);

    fn cancelled(&self) -> bool;
}
