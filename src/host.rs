use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Host {
    pub mem_mb: u32,
    pub cores: usize,
}

pub fn available_cores() -> usize {
    thread::available_parallelism().map_or(1, usize::from)
}
