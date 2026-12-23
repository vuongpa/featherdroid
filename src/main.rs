use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use featherdroid::app::App;
use featherdroid::cli::{Command, USAGE, UsageError, parse};
use featherdroid::redroid::RedroidEngine;
use featherdroid::shell::ProcessShell;
use featherdroid::up::BootPolicy;

const USAGE_EXIT_CODE: u8 = 2;

fn main() -> ExitCode {
    let command = match read_command() {
        Ok(command) => command,
        Err(UsageError(message)) => {
            eprintln!("{message}\n\n{USAGE}");
            return ExitCode::from(USAGE_EXIT_CODE);
        }
    };
    let shell = ProcessShell;
    let engine = RedroidEngine::new(&shell);
    let app = App::new(&shell, &engine, Path::new("/"), BootPolicy::default());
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
