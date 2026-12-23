use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use featherdroid::app::App;
use featherdroid::avd::Avd;
use featherdroid::bundle::AppBundle;
use featherdroid::cli::{Action, Command, USAGE, UsageError, parse};
use featherdroid::emulator::{EmulatorEngine, Installation, abi_for};
use featherdroid::engine::{Backend, EngineKind};
use featherdroid::failure::Failure;
use featherdroid::os::Os;
use featherdroid::redroid::RedroidEngine;
use featherdroid::sdk::AndroidSdk;
use featherdroid::shell::{ProcessShell, Shell};
use featherdroid::up::BOOT_WAIT;
use featherdroid::wait::WaitPolicy;

const USAGE_EXIT_CODE: u8 = 2;

const SHUTDOWN_WAIT: WaitPolicy = WaitPolicy {
    deadline: Duration::from_secs(60),
    interval: Duration::from_millis(500),
};

fn main() -> ExitCode {
    let command = match read_command() {
        Ok(command) => command,
        Err(UsageError(message)) => {
            eprintln!("{message}\n\n{USAGE}");
            return ExitCode::from(USAGE_EXIT_CODE);
        }
    };
    match run(command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<(), Failure> {
    match command {
        Command::Help => {
            println!("{USAGE}");
            Ok(())
        }
        Command::App => create_app(),
        Command::Android { engine, action } => run_android(engine, action),
    }
}

fn create_app() -> Result<(), Failure> {
    let binary = env::current_exe()
        .map_err(|error| Failure(format!("Could not locate this program: {error}")))?;
    let bundle = AppBundle::in_home(&home_directory()?, binary);
    println!("Created {}", bundle.install(Os::current())?.display());
    Ok(())
}

fn run_android(engine: Option<EngineKind>, action: Action) -> Result<(), Failure> {
    let os = Os::current();
    let shell = ProcessShell;
    let backend: Box<dyn Backend + '_> = match engine.unwrap_or_else(|| EngineKind::default_for(os))
    {
        EngineKind::Redroid => Box::new(RedroidEngine::new(&shell)),
        EngineKind::Emulator => Box::new(emulator(&shell, os)?),
    };
    App::new(&shell, backend.as_ref(), Path::new("/"), BOOT_WAIT).run(action)
}

fn emulator(shell: &dyn Shell, os: Os) -> Result<EmulatorEngine<'_>, Failure> {
    let home = home_directory()?;
    let installation = Installation {
        os,
        abi: abi_for(env::consts::ARCH),
        sdk: AndroidSdk::locate(
            os,
            directory_from("ANDROID_HOME"),
            &AndroidSdk::candidates(&home),
        ),
        avd: Avd::new(
            directory_from("ANDROID_AVD_HOME").unwrap_or_else(|| home.join(".android/avd")),
        ),
        state_directory: home.join(".local/share/featherdroid"),
    };
    Ok(EmulatorEngine::new(shell, installation, SHUTDOWN_WAIT))
}

fn home_directory() -> Result<PathBuf, Failure> {
    directory_from("HOME").ok_or_else(|| Failure("HOME is not set.".into()))
}

fn directory_from(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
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
