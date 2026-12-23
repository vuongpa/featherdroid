use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub struct WaitPolicy {
    pub deadline: Duration,
    pub interval: Duration,
}

impl WaitPolicy {
    pub fn until(&self, mut done: impl FnMut() -> bool) -> bool {
        let began = Instant::now();
        loop {
            if done() {
                return true;
            }
            if began.elapsed() >= self.deadline {
                return false;
            }
            thread::sleep(self.interval);
        }
    }
}
