use std::env;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use featherdroid::app::App;
use featherdroid::cli::{Command, Invocation, UsageError, parse_invocation, usage};
use featherdroid::emulator::avd::Avd;
use featherdroid::emulator::engine::EmulatorEngine;
use featherdroid::emulator::launch::{bundled_icon, launch, opened_as_app};
use featherdroid::emulator::native::NativeDialogs;
use featherdroid::emulator::provision::EmulatorProvision;
use featherdroid::emulator::sdk::AndroidSdk;
use featherdroid::emulator::shell::SdkShell;
use featherdroid::emulator::terminal::Terminal;
use featherdroid::emulator::{Installation, abi_for};
use featherdroid::engine::Engine;
use featherdroid::failure::Failure;
use featherdroid::provision::Provision;
use featherdroid::redroid::engine::RedroidEngine;
use featherdroid::redroid::provision::RedroidProvision;
use featherdroid::shell::{ProcessShell, Shell, restart_with_log};
use featherdroid::up::BootPolicy;
use featherdroid::vm::engine::VmEngine;
use featherdroid::vm::provision::VmProvision;
use featherdroid::vm::shell::VmShell;

const USAGE_EXIT_CODE: u8 = 2;
const LAUNCHER_LOG: &str = "launcher.log";

const EMULATOR_SHUTDOWN: BootPolicy = BootPolicy {
    deadline: Duration::from_secs(20),
    interval: Duration::from_millis(500),
};

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    if let Ok(executable) = env::current_exe()
        && opened_as_app(&executable, &args)
    {
        return reopen_with_log(&executable);
    }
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
        Invocation::Launch => launch_game(shell, provision),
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
    let installation = game_installation()?;
    let terminal = Terminal::new(io::stdin().lock());
    let shell = SdkShell::new(host, &installation.sdk);
    let engine = EmulatorEngine::new(&shell, installation.clone(), EMULATOR_SHUTDOWN);
    let provision = EmulatorProvision::new(&shell, installation, platform, &terminal);
    App::new(&shell, &engine, &provision, BootPolicy::default()).run(command)
}

fn launch_game(host: &dyn Shell, platform: &dyn Provision) -> Result<(), Failure> {
    let installation = game_installation()?;
    let icon = env::current_exe()
        .ok()
        .and_then(|executable| bundled_icon(&executable));
    let dialogs = NativeDialogs::new(host, installation.state_directory.clone(), icon);
    let log = installation.state_directory.join(LAUNCHER_LOG);
    let shell = SdkShell::new(host, &installation.sdk);
    let engine = EmulatorEngine::new(&shell, installation.clone(), EMULATOR_SHUTDOWN);
    let provision = EmulatorProvision::new(&shell, installation, platform, &dialogs);
    let app = App::new(&shell, &engine, &provision, BootPolicy::default());
    launch(&app, &provision, &dialogs, &log)
}

fn game_installation() -> Result<Installation, Failure> {
    let mac = cfg!(target_os = "macos");
    let home = home_directory()?;
    let abi = abi_for(env::consts::ARCH);
    let state_directory = state_directory(&home);
    Ok(Installation {
        mac,
        abi,
        sdk: AndroidSdk::locate(
            directory_from("ANDROID_HOME"),
            &AndroidSdk::candidates(&home),
            state_directory.join("sdk"),
            abi,
        ),
        avd: Avd::new(
            directory_from("ANDROID_AVD_HOME").unwrap_or_else(|| home.join(".android/avd")),
        ),
        state_directory,
    })
}

fn state_directory(home: &Path) -> PathBuf {
    home.join(".local/share/featherdroid")
}

fn reopen_with_log(executable: &Path) -> ExitCode {
    let home = match home_directory() {
        Ok(home) => home,
        Err(failure) => {
            eprintln!("{failure}");
            return ExitCode::FAILURE;
        }
    };
    let log = state_directory(&home).join(LAUNCHER_LOG);
    let error = restart_with_log(executable, "launch", &log);
    eprintln!("Could not start: {error}");
    ExitCode::FAILURE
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
