use crate::emulator::avd::AVD_NAME;
use crate::failure::Failure;
use crate::shell::Shell;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    pub pid: u32,
    console_port: Option<u16>,
}

impl Instance {
    pub fn serial(&self) -> Option<String> {
        self.console_port.map(|port| format!("emulator-{port}"))
    }

    fn parse(line: &str) -> Option<Instance> {
        let mut words = line.split_whitespace();
        let pid = words.next()?.parse().ok()?;
        let words: Vec<&str> = words.collect();
        let runs_our_avd = words.windows(2).any(|pair| pair == ["-avd", AVD_NAME]);
        let is_emulator = words
            .iter()
            .any(|word| word.ends_with("/emulator") || word.contains("qemu-system"));
        if !(runs_our_avd && is_emulator) {
            return None;
        }
        let console_port = words
            .windows(2)
            .find(|pair| pair[0] == "-ports")
            .and_then(|pair| pair[1].split(',').next())
            .and_then(|port| port.parse().ok());
        Some(Instance { pid, console_port })
    }
}

pub fn instances(shell: &dyn Shell) -> Result<Vec<Instance>, Failure> {
    let table = shell.run("ps", &["-axww", "-o", "pid=,command="])?;
    Ok(table.lines().filter_map(Instance::parse).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeShell, ok};

    fn found_in(table: &'static str) -> Vec<Instance> {
        instances(&FakeShell::new(move |_| ok(table))).unwrap()
    }

    #[test]
    fn finds_the_emulator_and_its_serial_even_under_a_path_with_spaces() {
        let table = "  501 /a b/sdk/emulator/qemu/darwin-aarch64/qemu-system-aarch64-headless -avd featherdroid -ports 5584,5585 -no-window\n\
                     502 /a b/sdk/emulator/emulator -avd featherdroid -ports 5570,5571\n";

        let serials: Vec<_> = found_in(table).iter().map(Instance::serial).collect();

        assert_eq!(
            serials,
            [
                Some("emulator-5584".to_string()),
                Some("emulator-5570".to_string())
            ]
        );
    }

    #[test]
    fn ignores_other_avds_and_programs_that_only_mention_ours() {
        let table = "10 /sdk/emulator/emulator -avd pixel -ports 5554,5555\n\
                     11 /sdk/emulator/emulator -avd featherdroid2 -ports 5556,5557\n\
                     12 grep -avd featherdroid\n\
                     13 /usr/bin/vim featherdroid\n";

        assert_eq!(found_in(table), []);
    }
}
