use std::fs;
use std::path::Path;
use std::thread;

use crate::failure::Failure;
use crate::shell::Shell;

const ACCELERATED_DRIVERS: [&str; 4] = ["i915", "xe", "amdgpu", "virtio_gpu"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    pub mem_mb: u32,
    pub cores: usize,
    pub gpu_driver: Option<String>,
    pub binder: bool,
    pub ashmem: bool,
}

impl Host {
    pub fn probe(root: &Path, shell: &dyn Shell) -> Result<Host, Failure> {
        Ok(Host {
            mem_mb: probe_memory(root, shell)?,
            cores: thread::available_parallelism().map_or(1, usize::from),
            gpu_driver: probe_gpu_driver(root),
            binder: probe_binder(root),
            ashmem: root.join("dev/ashmem").exists(),
        })
    }

    pub fn accelerated_gpu(&self) -> bool {
        self.gpu_driver.as_deref().is_some_and(is_accelerated)
    }
}

fn is_accelerated(driver: &str) -> bool {
    ACCELERATED_DRIVERS.contains(&driver)
}

fn probe_memory(root: &Path, shell: &dyn Shell) -> Result<u32, Failure> {
    let path = root.join("proc/meminfo");
    match fs::read_to_string(&path) {
        Ok(meminfo) => total_from_meminfo(&meminfo)
            .ok_or_else(|| Failure(format!("MemTotal not found in {}", path.display()))),
        Err(error) => total_from_sysctl(shell).ok_or_else(|| {
            Failure(format!(
                "Could not read {} ({error}) or sysctl hw.memsize",
                path.display()
            ))
        }),
    }
}

fn total_from_meminfo(meminfo: &str) -> Option<u32> {
    let kilobytes = meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?
        .split_whitespace()
        .next()?
        .parse::<u64>()
        .ok()?;
    u32::try_from(kilobytes / 1024).ok()
}

fn total_from_sysctl(shell: &dyn Shell) -> Option<u32> {
    let bytes = shell.run("sysctl", &["-n", "hw.memsize"]).ok()?;
    u32::try_from(bytes.parse::<u64>().ok()? / (1024 * 1024)).ok()
}

fn probe_gpu_driver(root: &Path) -> Option<String> {
    let drm = root.join("sys/class/drm");
    let mut nodes: Vec<_> = fs::read_dir(&drm)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("renderD"))
        .map(|entry| entry.path())
        .collect();
    nodes.sort();
    let drivers: Vec<String> = nodes
        .iter()
        .filter_map(|node| fs::read_link(node.join("device/driver")).ok())
        .filter_map(|target| Some(target.file_name()?.to_string_lossy().into_owned()))
        .collect();
    drivers
        .iter()
        .find(|driver| is_accelerated(driver))
        .or_else(|| drivers.first())
        .cloned()
}

fn probe_binder(root: &Path) -> bool {
    fs::read_to_string(root.join("proc/filesystems")).is_ok_and(|filesystems| {
        filesystems
            .lines()
            .any(|line| line.split_whitespace().last() == Some("binder"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeRoot, FakeShell, fail, ok};

    fn no_sysctl() -> FakeShell {
        FakeShell::new(|_| fail("unknown oid"))
    }

    #[test]
    fn reads_memory_gpu_binder_and_ashmem_from_the_root() {
        let root = FakeRoot::new();
        root.file(
            "proc/meminfo",
            "MemTotal:        8048576 kB\nMemFree: 1 kB\n",
        );
        root.file("proc/filesystems", "nodev\tsysfs\nnodev\tbinder\n");
        root.file("dev/ashmem", "");
        root.render_node("renderD128", "i915");

        let host = Host::probe(root.path(), &no_sysctl()).unwrap();

        assert_eq!(host.mem_mb, 7859);
        assert_eq!(host.gpu_driver.as_deref(), Some("i915"));
        assert!(host.accelerated_gpu());
        assert!(host.binder);
        assert!(host.ashmem);
        assert!(host.cores >= 1);
    }

    #[test]
    fn reports_missing_features_as_absent() {
        let root = FakeRoot::new();
        root.file("proc/meminfo", "MemTotal: 4000000 kB\n");
        root.file("proc/filesystems", "nodev\tsysfs\n");

        let host = Host::probe(root.path(), &no_sysctl()).unwrap();

        assert_eq!(host.gpu_driver, None);
        assert!(!host.accelerated_gpu());
        assert!(!host.binder);
        assert!(!host.ashmem);
    }

    #[test]
    fn prefers_a_supported_gpu_over_an_unsupported_one() {
        let root = FakeRoot::new();
        root.file("proc/meminfo", "MemTotal: 4000000 kB\n");
        root.render_node("renderD128", "nvidia");
        root.render_node("renderD129", "amdgpu");

        let host = Host::probe(root.path(), &no_sysctl()).unwrap();

        assert_eq!(host.gpu_driver.as_deref(), Some("amdgpu"));
    }

    #[test]
    fn asks_sysctl_for_memory_when_there_is_no_proc() {
        let root = FakeRoot::new();
        let shell = FakeShell::new(|call| match call {
            "sysctl -n hw.memsize" => ok("17179869184\n"),
            _ => fail("unexpected"),
        });

        let host = Host::probe(root.path(), &shell).unwrap();

        assert_eq!(host.mem_mb, 16384);
        assert!(!host.accelerated_gpu());
    }

    #[test]
    fn unreadable_memory_info_is_an_error() {
        let root = FakeRoot::new();

        assert!(Host::probe(root.path(), &no_sysctl()).is_err());
    }
}
