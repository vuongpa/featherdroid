use std::cell::RefCell;
use std::io::{self, BufRead, Write};

use crate::emulator::frontend::{Frontend, Step};
use crate::emulator::packages::License;
use crate::failure::Failure;

pub struct Terminal<R> {
    input: RefCell<R>,
}

impl<R: BufRead> Terminal<R> {
    pub fn new(input: R) -> Terminal<R> {
        Terminal {
            input: RefCell::new(input),
        }
    }
}

impl<R: BufRead> Frontend for Terminal<R> {
    fn accept_licenses(&self, licenses: &[&License]) -> Result<bool, Failure> {
        for license in licenses {
            println!("--- {} ---\n\n{}", license.id, license.text);
        }
        print!("Accept these Google licenses and download? [y/N] ");
        let failed = |error: io::Error| Failure(format!("Could not read your answer: {error}"));
        io::stdout().flush().map_err(failed)?;
        let mut answer = String::new();
        self.input
            .borrow_mut()
            .read_line(&mut answer)
            .map_err(failed)?;
        Ok(["y", "yes"].contains(&answer.trim().to_ascii_lowercase().as_str()))
    }

    fn progress(&self, step: &Step<'_>) {
        println!("{}", step.message);
    }

    fn cancelled(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emulator::packages::SDK_LICENSE;

    fn answered(input: &str) -> bool {
        Terminal::new(input.as_bytes())
            .accept_licenses(&[&SDK_LICENSE])
            .unwrap()
    }

    #[test]
    fn only_an_explicit_yes_accepts() {
        for input in ["y\n", "Y\n", "yes\n"] {
            assert!(answered(input), "{input:?}");
        }
        for input in ["", "\n", "n\n", "yess\n", "accept\n"] {
            assert!(!answered(input), "{input:?}");
        }
    }
}
