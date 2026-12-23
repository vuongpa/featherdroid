use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use featherdroid::app::App;
use featherdroid::cli::{Command, UsageError, parse, usage};
use featherdroid::emulator::engine::{EmulatorEngine, ShutdownPolicy};
use featherdroid::emulator::provision::EmulatorProvision;
use featherdroid::emulator::sdk::Locations;
use featherdroid::engine::Engine;
use featherdroid::provision::Provision;
use featherdroid::redroid::engine::RedroidEngine;
use featherdroid::redroid::provision::RedroidProvision;
use featherdroid::shell::{ProcessShell, Shell};
use featherdroid::up::BootPolicy;

const USAGE_EXIT_CODE: u8 = 2;

fn main() -> ExitCode {
    if cfg!(target_os = "macos") {
        let locations = Locations::resolve(|name| env::var_os(name));
        let shell = ProcessShell::with_extra_path(&locations.platform_tools());
        let engine = EmulatorEngine::new(&shell, &locations, ShutdownPolicy::default());
        let provision = EmulatorProvision::new(&shell, &locations);
        run(&shell, &engine, &provision)
    } else {
        let shell = ProcessShell::default();
        let root = Path::new("/");
        let engine = RedroidEngine::new(&shell, root);
        let provision = RedroidProvision::new(&shell, root);
        run(&shell, &engine, &provision)
    }
}

fn run(shell: &dyn Shell, engine: &dyn Engine, provision: &dyn Provision) -> ExitCode {
    let command = match read_command() {
        Ok(command) => command,
        Err(UsageError(message)) => {
            eprintln!("{message}\n\n{}", usage(engine.wording().setup_usage));
            return ExitCode::from(USAGE_EXIT_CODE);
        }
    };
    let app = App::new(shell, engine, provision, BootPolicy::default());
    match app.run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn read_command() -> Result<Command, UsageError> {
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(OsString::into_string)
        .collect::<Result<_, _>>()
        .map_err(|arg| {
            UsageError(format!(
                "Argument is not valid UTF-8: {}",
                arg.to_string_lossy()
            ))
        })?;
    parse(&args)
}
