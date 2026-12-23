use crate::failure::Failure;
use crate::shell::Shell;

const STEPS: [&str; 3] = [
    "modprobe binder_linux devices=binder,hwbinder,vndbinder",
    "echo binder_linux > /etc/modules-load.d/featherdroid.conf",
    "echo 'options binder_linux devices=binder,hwbinder,vndbinder' > /etc/modprobe.d/featherdroid.conf",
];

pub fn setup(shell: &dyn Shell) -> Result<(), Failure> {
    println!("These commands will run:");
    for step in STEPS {
        println!("  sudo sh -c \"{step}\"");
    }
    for step in STEPS {
        shell
            .run_attached("sudo", &["sh", "-c", step])
            .map_err(|failure| {
                Failure(format!(
                    "{failure}\nIf your kernel lacks the module: sudo apt install linux-modules-extra-$(uname -r)"
                ))
            })?;
    }
    println!("binder is loaded and will load again on every boot.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeShell, fail, ok};

    #[test]
    fn loads_the_module_now_and_on_every_boot() {
        let shell = FakeShell::new(|_| ok(""));

        setup(&shell).unwrap();

        assert_eq!(
            shell.calls(),
            [
                "sudo sh -c modprobe binder_linux devices=binder,hwbinder,vndbinder",
                "sudo sh -c echo binder_linux > /etc/modules-load.d/featherdroid.conf",
                "sudo sh -c echo 'options binder_linux devices=binder,hwbinder,vndbinder' > /etc/modprobe.d/featherdroid.conf",
            ]
        );
    }

    #[test]
    fn a_missing_module_stops_before_writing_boot_config() {
        let shell = FakeShell::new(|_| fail("modprobe: FATAL: Module binder_linux not found"));

        let failure = setup(&shell).unwrap_err();

        assert_eq!(shell.calls().len(), 1);
        assert!(failure.0.contains("linux-modules-extra"));
    }
}
