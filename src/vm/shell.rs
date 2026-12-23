use std::io;

use crate::shell::{Output, Shell};
use crate::vm::VM;

pub struct VmShell<'a> {
    host: &'a dyn Shell,
}

impl<'a> VmShell<'a> {
    pub fn new(host: &'a dyn Shell) -> VmShell<'a> {
        VmShell { host }
    }
}

impl Shell for VmShell<'_> {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output> {
        self.host.capture("limactl", &inside(program, args))
    }

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool> {
        self.host.attach("limactl", &inside(program, args))
    }
}

fn inside<'a>(program: &'a str, args: &[&'a str]) -> Vec<&'a str> {
    let mut full = vec!["shell", "--workdir", "/", VM, "sudo", program];
    full.extend(args);
    full
}
