use std::io;
use std::path::Path;

use crate::emulator::sdk::AndroidSdk;
use crate::shell::{Conversation, Output, Shell};

pub struct SdkShell<'a> {
    host: &'a dyn Shell,
    adb: String,
}

impl<'a> SdkShell<'a> {
    pub fn new(host: &'a dyn Shell, sdk: &AndroidSdk) -> SdkShell<'a> {
        SdkShell {
            host,
            adb: sdk.adb().display().to_string(),
        }
    }

    fn program<'b>(&'b self, program: &'b str) -> &'b str {
        if program == "adb" { &self.adb } else { program }
    }
}

impl Shell for SdkShell<'_> {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output> {
        self.host.capture(self.program(program), args)
    }

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool> {
        self.host.attach(self.program(program), args)
    }

    fn spawn(&self, program: &str, args: &[&str], log: &Path) -> io::Result<u32> {
        self.host.spawn(self.program(program), args, log)
    }

    fn converse(&self, program: &str, args: &[&str]) -> io::Result<Box<dyn Conversation>> {
        self.host.converse(self.program(program), args)
    }
}
