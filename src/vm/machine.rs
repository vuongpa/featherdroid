use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::failure::Failure;
use crate::shell::Shell;
use crate::tier::Tier;
use crate::vm::VM;

const TEST_CPUS: usize = 1;
const MAX_CPUS: usize = 4;
const CONFIG: &str = include_str!("lima.yaml");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resources {
    pub memory: &'static str,
    pub cpus: usize,
}

impl Resources {
    pub fn of(tier: Tier, host_cores: usize) -> Resources {
        let shared = host_cores.min(MAX_CPUS);
        let (memory, cpus) = match tier {
            Tier::Test => ("768MiB", TEST_CPUS),
            Tier::Lite => ("1GiB", shared),
            Tier::Game => ("1536MiB", shared),
            Tier::Standard => ("3GiB", shared),
            Tier::Full => ("4GiB", shared),
        };
        Resources { memory, cpus }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Absent,
    Stopped,
    Running,
}

pub struct Vm<'a> {
    host: &'a dyn Shell,
}

impl<'a> Vm<'a> {
    pub fn new(host: &'a dyn Shell) -> Vm<'a> {
        Vm { host }
    }

    pub fn state(&self) -> Result<State, Failure> {
        let list = self
            .host
            .run("limactl", &["list", "--format", "{{.Name}} {{.Status}}"])?;
        let status = list
            .lines()
            .filter_map(|line| line.split_once(' '))
            .find_map(|(name, status)| (name == VM).then_some(status));
        Ok(match status {
            None => State::Absent,
            Some("Running") => State::Running,
            Some(_) => State::Stopped,
        })
    }

    pub fn create(&self, resources: Resources) -> Result<(), Failure> {
        let file = config_file();
        let config = CONFIG
            .replace("@CPUS@", &resources.cpus.to_string())
            .replace("@MEMORY@", resources.memory);
        fs::write(&file, config)
            .map_err(|error| Failure(format!("Could not write {}: {error}", file.display())))?;
        let name = format!("--name={VM}");
        let path = file.display().to_string();
        let created = self
            .host
            .run_attached("limactl", &["start", &name, "--tty=false", &path]);
        let _ = fs::remove_file(&file);
        created
    }

    pub fn resize(&self, resources: Resources) -> Result<(), Failure> {
        let change = format!(
            ".memory=\"{}\" | .cpus={}",
            resources.memory, resources.cpus
        );
        self.host
            .run("limactl", &["edit", VM, "--tty=false", "--set", &change])?;
        Ok(())
    }

    pub fn start(&self) -> Result<(), Failure> {
        self.host
            .run_attached("limactl", &["start", "--tty=false", VM])
    }

    pub fn stop(&self) -> Result<(), Failure> {
        self.host.run("limactl", &["stop", VM])?;
        Ok(())
    }
}

fn config_file() -> PathBuf {
    static SEQUENCE: AtomicU32 = AtomicU32::new(0);
    env::temp_dir().join(format!(
        "featherdroid-vm-{}-{}.yaml",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeShell, ok};

    fn state_in(list: &'static str) -> State {
        Vm::new(&FakeShell::new(move |_| ok(list))).state().unwrap()
    }

    #[test]
    fn only_the_featherdroid_vm_is_reported() {
        assert_eq!(state_in(""), State::Absent);
        assert_eq!(
            state_in("default Running\nfeatherdroid2 Running\n"),
            State::Absent
        );
        assert_eq!(
            state_in("default Running\nfeatherdroid Stopped\n"),
            State::Stopped
        );
        assert_eq!(state_in("featherdroid Running\n"), State::Running);
    }

    #[test]
    fn only_the_test_tier_is_limited_to_a_single_core() {
        let of = Resources::of;

        assert_eq!(
            [
                of(Tier::Test, 8),
                of(Tier::Lite, 2),
                of(Tier::Standard, 8),
                of(Tier::Full, 12),
            ]
            .map(|r| (r.memory, r.cpus)),
            [("768MiB", 1), ("1GiB", 2), ("3GiB", 4), ("4GiB", 4)]
        );
    }
}
