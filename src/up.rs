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
            "{} ({} tier), waiting for Android to boot...",
            engine.wording().created,
            spec.tier.name()
        ),
        Started::Reused => println!("{}", engine.wording().reused),
    }
    let began = Instant::now();
    await_android(shell, engine, policy, &mut |interval| {
        thread::sleep(interval);
        true
    })?;
    println!(
        "Android is ready after {:.1}s (adb {}). {}",
        began.elapsed().as_secs_f32(),
        engine.adb_serial()?,
        engine.wording().screen_hint
    );
    Ok(())
}

pub fn await_android(
    shell: &dyn Shell,
    engine: &dyn Engine,
    policy: BootPolicy,
    keep_waiting: &mut dyn FnMut(Duration) -> bool,
) -> Result<bool, Failure> {
    ensure_running(engine)?;
    let device = Device::new(shell, engine.adb_serial()?);
    if !wait_for_boot(engine, &device, policy, keep_waiting)? {
        return Ok(false);
    }
    for command in engine.boot_commands() {
        device.run_shell(command)?;
    }
    device.disable_animations()?;
    Ok(true)
}

fn wait_for_boot(
    engine: &dyn Engine,
    device: &Device<'_>,
    policy: BootPolicy,
    keep_waiting: &mut dyn FnMut(Duration) -> bool,
) -> Result<bool, Failure> {
    let began = Instant::now();
    loop {
        let connected = device.connect();
        match device.boot() {
            Boot::Completed => return Ok(true),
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
        if !keep_waiting(policy.interval) {
            return Ok(false);
        }
    }
}

fn ensure_running(engine: &dyn Engine) -> Result<(), Failure> {
    if engine.status()? == Status::Running {
        return Ok(());
    }
    Err(Failure(format!(
        "{}\n{}",
        engine.wording().stopped_while_starting,
        engine.diagnostics()
    )))
}
