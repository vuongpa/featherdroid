use crate::engine::EngineKind;
use crate::tier::Tier;

const MINIMUM_MEMORY_MB: u32 = 1024;

pub const USAGE: &str = "Usage: featherdroid <command> [--engine redroid|emulator]

  doctor                 check whether this machine is ready
  setup                  prepare this machine
                         (redroid: load binder with sudo, emulator: download Android)
  up [--tier test|lite|standard|full|game] [--memory <MB>]
     [--image <image>] [--port <port>]     redroid only
     [--headless]                          emulator only
                         start Android
  screen                 open the Android screen
  install <apk>          install an APK file
  status                 show the current state
  down                   shut Android down and keep its data
  app                    create a macOS app in ~/Applications that runs up
  help                   show this help

The engine is emulator on macOS and redroid on Linux unless --engine says otherwise.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    App,
    Android {
        engine: Option<EngineKind>,
        action: Action,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Doctor,
    Setup,
    Up(UpOptions),
    Screen,
    Install { apk: String },
    Status,
    Down,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpOptions {
    pub tier: Option<Tier>,
    pub image: Option<String>,
    pub port: Option<u16>,
    pub headless: bool,
    pub memory: Option<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

pub fn parse(args: &[String]) -> Result<Command, UsageError> {
    let Some((name, rest)) = args.split_first() else {
        return Ok(Command::Help);
    };
    if matches!(name.as_str(), "help" | "--help" | "-h") {
        return bare(Command::Help, rest);
    }
    if name == "app" {
        return bare(Command::App, rest);
    }
    let (engine, rest) = take_engine(rest)?;
    let action = match name.as_str() {
        "doctor" => bare(Action::Doctor, &rest)?,
        "setup" => bare(Action::Setup, &rest)?,
        "screen" => bare(Action::Screen, &rest)?,
        "status" => bare(Action::Status, &rest)?,
        "down" => bare(Action::Down, &rest)?,
        "up" => parse_up(&rest)?,
        "install" => parse_install(&rest)?,
        other => return Err(UsageError(format!("Unknown command: {other}"))),
    };
    Ok(Command::Android { engine, action })
}

fn take_engine(args: &[String]) -> Result<(Option<EngineKind>, Vec<String>), UsageError> {
    let mut engine = None;
    let mut rest = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg != "--engine" {
            rest.push(arg.clone());
            continue;
        }
        let value = args
            .next()
            .ok_or_else(|| UsageError("--engine requires a value".into()))?;
        engine = Some(EngineKind::parse(value).ok_or_else(|| {
            UsageError(format!(
                "Invalid engine: {value} (choose redroid or emulator)"
            ))
        })?);
    }
    Ok((engine, rest))
}

fn bare<T>(value: T, rest: &[String]) -> Result<T, UsageError> {
    match rest.first() {
        None => Ok(value),
        Some(extra) => Err(unexpected(extra)),
    }
}

fn parse_install(rest: &[String]) -> Result<Action, UsageError> {
    match rest {
        [apk] if !apk.starts_with('-') => Ok(Action::Install { apk: apk.clone() }),
        [] => Err(UsageError("Missing APK file path".into())),
        [flag] => Err(unexpected(flag)),
        [_, extra, ..] => Err(unexpected(extra)),
    }
}

fn parse_up(rest: &[String]) -> Result<Action, UsageError> {
    let mut options = UpOptions::default();
    let mut args = rest.iter();
    while let Some(flag) = args.next() {
        if flag == "--headless" {
            options.headless = true;
            continue;
        }
        if !matches!(flag.as_str(), "--tier" | "--image" | "--port" | "--memory") {
            return Err(unexpected(flag));
        }
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with('-'))
            .ok_or_else(|| UsageError(format!("{flag} requires a value")))?;
        match flag.as_str() {
            "--tier" => options.tier = Some(parse_tier(value)?),
            "--image" => options.image = Some(value.clone()),
            "--memory" => options.memory = Some(parse_memory(value)?),
            _ => options.port = Some(parse_port(value)?),
        }
    }
    Ok(Action::Up(options))
}

fn parse_tier(value: &str) -> Result<Tier, UsageError> {
    Tier::parse(value).ok_or_else(|| {
        UsageError(format!(
            "Invalid tier: {value} (choose test, lite, standard, full or game)"
        ))
    })
}

fn parse_port(value: &str) -> Result<u16, UsageError> {
    value
        .parse()
        .ok()
        .filter(|port| *port != 0)
        .ok_or_else(|| UsageError(format!("Invalid port: {value}")))
}

fn parse_memory(value: &str) -> Result<u32, UsageError> {
    value
        .parse()
        .ok()
        .filter(|megabytes| *megabytes >= MINIMUM_MEMORY_MB)
        .ok_or_else(|| {
            UsageError(format!(
                "Invalid memory: {value} (give {MINIMUM_MEMORY_MB} MB or more)"
            ))
        })
}

fn unexpected(arg: &str) -> UsageError {
    UsageError(format!("Unexpected argument: {arg}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_line(line: &str) -> Result<Command, UsageError> {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        parse(&args)
    }

    fn android(engine: Option<EngineKind>, action: Action) -> Result<Command, UsageError> {
        Ok(Command::Android { engine, action })
    }

    #[test]
    fn up_leaves_tier_port_and_engine_to_the_defaults() {
        assert_eq!(
            parse_line("up"),
            android(None, Action::Up(UpOptions::default()))
        );
    }

    #[test]
    fn up_accepts_every_option() {
        assert_eq!(
            parse_line(
                "up --port 6000 --tier full --engine emulator --headless --memory 3072 --image redroid/redroid:13.0.0-latest"
            ),
            android(
                Some(EngineKind::Emulator),
                Action::Up(UpOptions {
                    tier: Some(Tier::Full),
                    image: Some("redroid/redroid:13.0.0-latest".into()),
                    port: Some(6000),
                    headless: true,
                    memory: Some(3072),
                })
            )
        );
    }

    #[test]
    fn every_android_command_accepts_an_engine() {
        for name in [
            "doctor",
            "setup",
            "screen",
            "status",
            "down",
            "install a.apk",
        ] {
            let command = parse_line(&format!("{name} --engine redroid"));

            assert!(
                matches!(
                    command,
                    Ok(Command::Android {
                        engine: Some(EngineKind::Redroid),
                        ..
                    })
                ),
                "{name}"
            );
        }
    }

    #[test]
    fn rejects_unknown_or_incomplete_arguments() {
        for line in [
            "fly",
            "down now",
            "up --fast",
            "up --tier",
            "up --tier huge",
            "up --port 0",
            "up --port 70000",
            "up --image --privileged",
            "up --engine",
            "up --engine qemu",
            "help --engine emulator",
            "app --engine emulator",
            "install",
            "install a.apk b.apk",
            "install -r",
        ] {
            assert!(parse_line(line).is_err(), "{line}");
        }
    }

    #[test]
    fn app_takes_no_options() {
        assert_eq!(parse_line("app"), Ok(Command::App));
    }

    #[test]
    fn no_arguments_shows_help() {
        assert_eq!(parse_line(""), Ok(Command::Help));
    }
}
