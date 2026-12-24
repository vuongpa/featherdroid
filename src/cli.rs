use crate::tier::Tier;

const MINIMUM_MEMORY_MB: u32 = 1024;

pub fn usage(setup: &str) -> String {
    format!(
        "Usage: featherdroid <command>

  doctor                 check whether this machine is ready
  setup                  {setup}
  up [--tier test|lite|standard|full] [--image <image>] [--port <port>]
                         start Android
  screen                 open the Android screen with scrcpy
  install <apk>          install an APK file
  status                 show the current state
  down                   shut Android down and keep its data
  help                   show this help

Add --game to a command to use the Android Emulator, with Google Play and
hardware graphics: a 640x360 screen for one landscape game.
  up --game [--memory <MB>]     2048 MB unless you say otherwise"
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Doctor,
    Setup,
    Up {
        tier: Option<Tier>,
        image: Option<String>,
        port: Option<u16>,
        memory: Option<u32>,
    },
    Screen,
    Install {
        apk: String,
    },
    Status,
    Down,
    Help,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UsageError(pub String);

#[derive(Debug, PartialEq, Eq)]
pub enum Invocation {
    Launch { memory: Option<u32> },
    Run(Command),
    Game(Command),
}

pub fn parse_invocation(args: &[String]) -> Result<Invocation, UsageError> {
    if let Some((name, rest)) = args.split_first()
        && name == "launch"
    {
        return match parse_up(rest)? {
            Command::Up {
                tier: None,
                image: None,
                port: None,
                memory,
            } => Ok(Invocation::Launch { memory }),
            _ => Err(UsageError("launch takes only --memory".into())),
        };
    }
    let rest: Vec<String> = args
        .iter()
        .filter(|arg| *arg != "--game")
        .cloned()
        .collect();
    let game = rest.len() < args.len();
    match parse(&rest)? {
        Command::Up {
            tier: None,
            image: None,
            port: None,
            memory,
        } if game => Ok(Invocation::Game(Command::Up {
            tier: Some(Tier::Game),
            image: None,
            port: None,
            memory,
        })),
        Command::Up { .. } if game => Err(UsageError(
            "--tier, --image and --port do not apply with --game".into(),
        )),
        Command::Up {
            memory: Some(_), ..
        } => Err(UsageError("--memory needs --game".into())),
        command if game => Ok(Invocation::Game(command)),
        command => Ok(Invocation::Run(command)),
    }
}

pub fn parse(args: &[String]) -> Result<Command, UsageError> {
    let Some((name, rest)) = args.split_first() else {
        return Ok(Command::Help);
    };
    match name.as_str() {
        "doctor" => bare(Command::Doctor, rest),
        "setup" => bare(Command::Setup, rest),
        "screen" => bare(Command::Screen, rest),
        "status" => bare(Command::Status, rest),
        "down" => bare(Command::Down, rest),
        "help" | "--help" | "-h" => bare(Command::Help, rest),
        "up" => parse_up(rest),
        "install" => parse_install(rest),
        other => Err(UsageError(format!("Unknown command: {other}"))),
    }
}

fn bare(command: Command, rest: &[String]) -> Result<Command, UsageError> {
    match rest.first() {
        None => Ok(command),
        Some(extra) => Err(unexpected(extra)),
    }
}

fn parse_install(rest: &[String]) -> Result<Command, UsageError> {
    match rest {
        [apk] if !apk.starts_with('-') => Ok(Command::Install { apk: apk.clone() }),
        [] => Err(UsageError("Missing APK file path".into())),
        [flag] => Err(unexpected(flag)),
        [_, extra, ..] => Err(unexpected(extra)),
    }
}

fn parse_up(rest: &[String]) -> Result<Command, UsageError> {
    let mut tier = None;
    let mut image = None;
    let mut port = None;
    let mut memory = None;
    let mut args = rest.iter();
    while let Some(flag) = args.next() {
        if !matches!(flag.as_str(), "--tier" | "--image" | "--port" | "--memory") {
            return Err(unexpected(flag));
        }
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with('-'))
            .ok_or_else(|| UsageError(format!("{flag} requires a value")))?;
        match flag.as_str() {
            "--tier" => tier = Some(parse_tier(value)?),
            "--image" => image = Some(value.clone()),
            "--memory" => memory = Some(parse_memory(value)?),
            _ => port = Some(parse_port(value)?),
        }
    }
    Ok(Command::Up {
        tier,
        image,
        port,
        memory,
    })
}

fn parse_tier(value: &str) -> Result<Tier, UsageError> {
    Tier::parse(value).ok_or_else(|| {
        UsageError(format!(
            "Invalid tier: {value} (choose test, lite, standard or full)"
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

    #[test]
    fn up_leaves_tier_image_and_port_to_the_engine() {
        assert_eq!(
            parse_line("up"),
            Ok(Command::Up {
                tier: None,
                image: None,
                port: None,
                memory: None,
            })
        );
    }

    #[test]
    fn usage_describes_setup_in_the_words_of_the_platform() {
        assert!(
            usage("load the binder module (needs sudo)")
                .contains("\n  setup                  load the binder module (needs sudo)\n")
        );
    }

    #[test]
    fn up_accepts_every_option() {
        assert_eq!(
            parse_line("up --port 6000 --tier full --image redroid/redroid:13.0.0-latest"),
            Ok(Command::Up {
                tier: Some(Tier::Full),
                image: Some("redroid/redroid:13.0.0-latest".into()),
                port: Some(6000),
                memory: None,
            })
        );
    }

    fn invoke(line: &str) -> Result<Invocation, UsageError> {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        parse_invocation(&args)
    }

    #[test]
    fn the_game_flag_picks_the_game_tier_wherever_it_stands() {
        let expected = Ok(Invocation::Game(Command::Up {
            tier: Some(Tier::Game),
            image: None,
            port: None,
            memory: Some(3072),
        }));

        assert_eq!(invoke("up --game --memory 3072"), expected);
        assert_eq!(invoke("up --memory 3072 --game"), expected);
        assert_eq!(invoke("down --game"), Ok(Invocation::Game(Command::Down)));
        assert_eq!(invoke("down"), Ok(Invocation::Run(Command::Down)));
        assert_eq!(invoke("launch"), Ok(Invocation::Launch { memory: None }));
        assert_eq!(
            invoke("launch --memory 3072"),
            Ok(Invocation::Launch { memory: Some(3072) })
        );
    }

    #[test]
    fn options_that_do_not_fit_the_engine_are_rejected() {
        for line in [
            "up --game --tier full",
            "up --game --port 6000",
            "up --game --image redroid/redroid:13.0.0-latest",
            "up --memory 3072",
            "up --game --memory 512",
            "up --tier game",
            "launch now",
            "launch --tier full",
        ] {
            assert!(invoke(line).is_err(), "{line}");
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
            "install",
            "install a.apk b.apk",
            "install -r",
        ] {
            assert!(parse_line(line).is_err(), "{line}");
        }
    }

    #[test]
    fn no_arguments_shows_help() {
        assert_eq!(parse_line(""), Ok(Command::Help));
    }
}
