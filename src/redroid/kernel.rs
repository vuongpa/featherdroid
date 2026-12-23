use std::fs;
use std::path::Path;

use crate::failure::Failure;
use crate::host::{Host, available_cores};

const ACCELERATED_DRIVERS: [&str; 4] = ["i915", "xe", "amdgpu", "virtio_gpu"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMode {
    Host,
    Guest,
}

impl GpuMode {
    pub fn name(self) -> &'static str {
        match self {
            GpuMode::Host => "host",
            GpuMode::Guest => "guest",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kernel {
    pub gpu_driver: Option<String>,
    pub binder: bool,
    pub ashmem: bool,
}

impl Kernel {
    pub fn probe(root: &Path) -> Kernel {
        Kernel {
            gpu_driver: probe_gpu_driver(root),
            binder: probe_binder(root),
            ashmem: root.join("dev/ashmem").exists(),
        }
    }

    pub fn gpu_mode(&self) -> GpuMode {
        if self.gpu_driver.as_deref().is_some_and(is_accelerated) {
            GpuMode::Host
        } else {
            GpuMode::Guest
        }
    }
}

pub fn probe_host(root: &Path) -> Result<Host, Failure> {
    Ok(Host {
        mem_mb: probe_memory(root)?,
        cores: available_cores(),
    })
}

fn is_accelerated(driver: &str) -> bool {
    ACCELERATED_DRIVERS.contains(&driver)
}

fn probe_memory(root: &Path) -> Result<u32, Failure> {
    let path = root.join("proc/meminfo");
    let meminfo = fs::read_to_string(&path)
        .map_err(|error| Failure(format!("Could not read {}: {error}", path.display())))?;
    meminfo
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))
        .and_then(|value| value.split_whitespace().next())
        .and_then(|kilobytes| kilobytes.parse::<u64>().ok())
        .and_then(|kilobytes| u32::try_from(kilobytes / 1024).ok())
        .ok_or_else(|| Failure(format!("MemTotal not found in {}", path.display())))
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
    use crate::testing::FakeRoot;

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

        let host = probe_host(root.path()).unwrap();
        let kernel = Kernel::probe(root.path());

        assert_eq!(host.mem_mb, 7859);
        assert!(host.cores >= 1);
        assert_eq!(kernel.gpu_driver.as_deref(), Some("i915"));
        assert_eq!(kernel.gpu_mode(), GpuMode::Host);
        assert!(kernel.binder);
        assert!(kernel.ashmem);
    }

    #[test]
    fn reports_missing_features_as_absent() {
        let root = FakeRoot::new();
        root.file("proc/filesystems", "nodev\tsysfs\n");

        let kernel = Kernel::probe(root.path());

        assert_eq!(kernel.gpu_driver, None);
        assert_eq!(kernel.gpu_mode(), GpuMode::Guest);
        assert!(!kernel.binder);
        assert!(!kernel.ashmem);
    }

    #[test]
    fn prefers_a_supported_gpu_over_an_unsupported_one() {
        let root = FakeRoot::new();
        root.render_node("renderD128", "nvidia");
        root.render_node("renderD129", "amdgpu");

        let kernel = Kernel::probe(root.path());

        assert_eq!(kernel.gpu_driver.as_deref(), Some("amdgpu"));
    }

    #[test]
    fn unreadable_memory_info_is_an_error() {
        let root = FakeRoot::new();

        assert!(probe_host(root.path()).is_err());
    }
}
