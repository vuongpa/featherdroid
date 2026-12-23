use std::thread;
use std::time::{Duration, Instant};

use crate::device::{Boot, Device};
use crate::engine::{Engine, LaunchSpec, Started, Status};
use crate::failure::Failure;
use crate::shell::Shell;

#[derive(Debug, Clone, Copy)]
pub struct BootPolicy {
    pub deadline: Duration,
    pub interval: Duration,
}

impl Default for BootPolicy {
    fn default() -> BootPolicy {
        BootPolicy {
            deadline: Duration::from_secs(180),
            interval: Duration::from_secs(1),
        }
    }
}

pub fn up(
    shell: &dyn Shell,
    engine: &dyn Engine,
    spec: &LaunchSpec,
    policy: BootPolicy,
) -> Result<(), Failure> {
    match engine.start(spec)? {
        Started::Created => println!(
            "Container created ({} tier), waiting for Android to boot...",
            spec.tier().name()
        ),
        Started::Reused => println!(
            "Android is already running, reusing it. To change settings, run featherdroid down, then featherdroid up."
        ),
    }
    let began = Instant::now();
    ensure_running(engine)?;
    let device = Device::new(shell, engine.adb_serial()?);
    wait_for_boot(engine, &device, policy)?;
    device.disable_animations()?;
    println!(
        "Android is ready after {:.1}s (adb {}). Open the screen with: featherdroid screen",
        began.elapsed().as_secs_f32(),
        device.serial()
    );
    Ok(())
}

fn wait_for_boot(
    engine: &dyn Engine,
    device: &Device<'_>,
    policy: BootPolicy,
) -> Result<(), Failure> {
    let began = Instant::now();
    loop {
        let connected = device.connect();
        match device.boot() {
            Boot::Completed => return Ok(()),
            Boot::Booting => {}
            Boot::Unreachable => device.disconnect(),
        }
        ensure_running(engine)?;
        if began.elapsed() >= policy.deadline {
            let adb_error = connected
                .err()
                .map(|f| format!("{f}\n"))
                .unwrap_or_default();
            return Err(Failure(format!(
                "Android did not finish booting within {}s.\n{adb_error}{}",
                policy.deadline.as_secs(),
                diagnostics(engine)
            )));
        }
        thread::sleep(policy.interval);
    }
}

fn ensure_running(engine: &dyn Engine) -> Result<(), Failure> {
    if engine.status()? == Status::Running {
        return Ok(());
    }
    Err(Failure(format!(
        "The Android container stopped while starting.\n{}",
        diagnostics(engine)
    )))
}

fn diagnostics(engine: &dyn Engine) -> String {
    format!(
        "Container logs (docker logs featherdroid):\n{}\nFor kernel logs: sudo dmesg | tail -n 30",
        engine.logs().trim_end()
    )
}
