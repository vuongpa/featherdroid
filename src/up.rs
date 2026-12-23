use std::thread;
use std::time::{Duration, Instant};

use crate::device::{Boot, Device};
use crate::engine::{Engine, LaunchSpec, Screen, Started, Status};
use crate::failure::Failure;
use crate::host::Host;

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
    engine: &dyn Engine,
    host: &Host,
    spec: &LaunchSpec,
    policy: BootPolicy,
) -> Result<(), Failure> {
    match engine.start(host, spec)? {
        Started::Created => println!(
            "{} ({} tier), waiting for Android to boot...",
            engine.wording().started,
            spec.tier.name()
        ),
        Started::Reused => println!(
            "Android is already running, reusing it. To change settings, run featherdroid down, then featherdroid up."
        ),
    }
    let began = Instant::now();
    ensure_running(engine)?;
    let device = engine.device()?;
    wait_for_boot(engine, &device, policy)?;
    device.disable_animations()?;
    engine.tune(&device);
    let next_step = match engine.screen()? {
        Screen::Window => "",
        Screen::Mirror { .. } => " Open the screen with: featherdroid screen",
    };
    println!(
        "Android is ready after {:.1}s (adb {}).{next_step}",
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
                engine.diagnostics()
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
        "{}\n{}",
        engine.wording().crashed,
        engine.diagnostics()
    )))
}
