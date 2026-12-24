use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use featherdroid::app::App;
use featherdroid::cli::{Command, Invocation, UsageError, parse_invocation, usage};
use featherdroid::emulator::avd::Avd;
use featherdroid::emulator::bundle::AppBundle;
use featherdroid::emulator::engine::EmulatorEngine;
use featherdroid::emulator::provision::EmulatorProvision;
use featherdroid::emulator::sdk::AndroidSdk;
use featherdroid::emulator::shell::SdkShell;
use featherdroid::emulator::{Installation, abi_for};
use featherdroid::engine::Engine;
use featherdroid::failure::Failure;
use featherdroid::provision::Provision;
use featherdroid::redroid::engine::RedroidEngine;
use featherdroid::redroid::provision::RedroidProvision;
use featherdroid::shell::{ProcessShell, Shell};
use featherdroid::up::BootPolicy;
use featherdroid::vm::engine::VmEngine;
use featherdroid::vm::provision::VmProvision;
use featherdroid::vm::shell::VmShell;

const USAGE_EXIT_CODE: u8 = 2;

const EMULATOR_SHUTDOWN: BootPolicy = BootPolicy {
    deadline: Duration::from_secs(20),
    interval: Duration::from_millis(500),
};

fn main() -> ExitCode {
    let shell = ProcessShell;
    if cfg!(target_os = "macos") {
        let guest = VmShell::new(&shell);
        let engine = VmEngine::new(&shell, &guest);
        let provision = VmProvision::new(&shell, &guest);
        run(&shell, &engine, &provision)
    } else {
        let root = Path::new("/");
        let engine = RedroidEngine::new(&shell, root);
        let provision = RedroidProvision::new(&shell, root);
        run(&shell, &engine, &provision)
    }
}

fn run(shell: &dyn Shell, engine: &dyn Engine, provision: &dyn Provision) -> ExitCode {
    let invocation = match read_invocation() {
        Ok(invocation) => invocation,
        Err(UsageError(message)) => {
            eprintln!("{message}\n\n{}", usage(engine.wording().setup_usage));
            return ExitCode::from(USAGE_EXIT_CODE);
        }
    };
    let outcome = match invocation {
        Invocation::App => create_app(),
        Invocation::Run(command) => {
            App::new(shell, engine, provision, BootPolicy::default()).run(command)
        }
        Invocation::Game(command) => run_game(shell, provision, command),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn run_game(host: &dyn Shell, platform: &dyn Provision, command: Command) -> Result<(), Failure> {
    let mac = cfg!(target_os = "macos");
    let home = home_directory()?;
    let installation = Installation {
        mac,
        abi: abi_for(env::consts::ARCH),
        sdk: AndroidSdk::locate(
            mac,
            directory_from("ANDROID_HOME"),
            &AndroidSdk::candidates(&home),
        ),
        avd: Avd::new(
            directory_from("ANDROID_AVD_HOME").unwrap_or_else(|| home.join(".android/avd")),
        ),
        state_directory: home.join(".local/share/featherdroid"),
    };
    let shell = SdkShell::new(host, &installation.sdk);
    let engine = EmulatorEngine::new(&shell, installation.clone(), EMULATOR_SHUTDOWN);
    let provision = EmulatorProvision::new(&shell, installation, platform);
    App::new(&shell, &engine, &provision, BootPolicy::default()).run(command)
}

fn create_app() -> Result<(), Failure> {
    let binary = env::current_exe()
        .map_err(|error| Failure(format!("Could not locate this program: {error}")))?;
    let bundle = AppBundle::in_home(&home_directory()?, binary);
    let created = bundle.install(cfg!(target_os = "macos"))?;
    println!("Created {}", created.display());
    Ok(())
}

fn home_directory() -> Result<PathBuf, Failure> {
    directory_from("HOME").ok_or_else(|| Failure("HOME is not set.".into()))
}

fn directory_from(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn read_invocation() -> Result<Invocation, UsageError> {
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
    parse_invocation(&args)
}
