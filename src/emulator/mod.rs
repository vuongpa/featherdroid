use std::path::PathBuf;

use crate::emulator::avd::Avd;
use crate::emulator::sdk::AndroidSdk;

pub mod avd;
pub mod console;
pub mod engine;
pub mod frontend;
pub mod input;
pub mod installer;
pub mod launch;
pub mod native;
pub mod packages;
pub mod process;
pub mod provision;
pub mod sdk;
pub mod settings;
pub mod shell;
pub mod terminal;
pub mod trim;
pub mod window;

#[derive(Debug, Clone)]
pub struct Installation {
    pub mac: bool,
    pub abi: &'static str,
    pub sdk: AndroidSdk,
    pub avd: Avd,
    pub state_directory: PathBuf,
}

pub fn abi_for(arch: &str) -> &'static str {
    if arch == "aarch64" {
        "arm64-v8a"
    } else {
        "x86_64"
    }
}
