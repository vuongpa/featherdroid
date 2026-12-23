use std::cell::{Cell, RefCell};
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crate::emulator::engine::ShutdownPolicy;
use crate::emulator::sdk::Locations;
use crate::engine::Status;
use crate::host::Host;
use crate::shell::{Output, Shell};

pub const IMMEDIATE_SHUTDOWN: ShutdownPolicy = ShutdownPolicy {
    deadline: Duration::ZERO,
    interval: Duration::ZERO,
};

pub struct FakeRoot(PathBuf);

impl FakeRoot {
    pub fn new() -> FakeRoot {
        static SEQUENCE: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "featherdroid-test-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        FakeRoot(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn file(&self, relative: &str, content: &str) {
        let path = self.0.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub fn render_node(&self, node: &str, driver: &str) {
        let device = self.0.join("sys/class/drm").join(node).join("device");
        fs::create_dir_all(&device).unwrap();
        symlink(
            format!("../../../bus/pci/drivers/{driver}"),
            device.join("driver"),
        )
        .unwrap();
    }
}

impl Drop for FakeRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn host() -> Host {
    Host {
        mem_mb: 4096,
        cores: 2,
    }
}

pub fn ok(stdout: &str) -> io::Result<Output> {
    Ok(Output {
        success: true,
        stdout: stdout.to_string(),
        stderr: String::new(),
    })
}

pub fn fail(stderr: &str) -> io::Result<Output> {
    Ok(Output {
        success: false,
        stdout: String::new(),
        stderr: stderr.to_string(),
    })
}

type Respond = Box<dyn Fn(&str) -> io::Result<Output>>;

pub struct FakeShell {
    calls: RefCell<Vec<String>>,
    respond: Respond,
}

impl FakeShell {
    pub fn new(respond: impl Fn(&str) -> io::Result<Output> + 'static) -> FakeShell {
        FakeShell {
            calls: RefCell::default(),
            respond: Box::new(respond),
        }
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }

    pub fn calls_starting_with(&self, prefix: &str) -> Vec<String> {
        self.calls()
            .into_iter()
            .filter(|call| call.starts_with(prefix))
            .collect()
    }
}

impl Shell for FakeShell {
    fn capture(&self, program: &str, args: &[&str]) -> io::Result<Output> {
        let call = format!("{program} {}", args.join(" "));
        self.calls.borrow_mut().push(call.clone());
        (self.respond)(&call)
    }

    fn attach(&self, program: &str, args: &[&str]) -> io::Result<bool> {
        self.capture(program, args).map(|output| output.success)
    }

    fn detach(&self, program: &str, args: &[&str], log: &Path) -> io::Result<()> {
        let mut redirected = args.to_vec();
        let log = log.display().to_string();
        redirected.extend([">", &log]);
        self.capture(program, &redirected).map(|_| ())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stubbornness {
    Nothing,
    PowerOff,
    Termination,
    Everything,
}

#[derive(Clone)]
pub struct FakeEmulator {
    root: Rc<FakeRoot>,
    console: Rc<Cell<Option<u16>>>,
    ignores: Stubbornness,
    offline: Rc<Cell<u32>>,
}

impl FakeEmulator {
    pub fn empty() -> FakeEmulator {
        FakeEmulator {
            root: Rc::new(FakeRoot::new()),
            console: Rc::default(),
            ignores: Stubbornness::Nothing,
            offline: Rc::default(),
        }
    }

    pub fn installed() -> FakeEmulator {
        let fake = FakeEmulator::empty();
        fake.install("emulator");
        fake.install("platform-tools");
        for platform in ["android-31;aosp_atd", "android-33;default"] {
            for abi in ["arm64-v8a", "x86_64"] {
                fake.install(&format!("system-images;{platform};{abi}"));
            }
        }
        fake
    }

    pub fn without_image(self) -> FakeEmulator {
        fs::remove_dir_all(self.root().join("sdk/system-images")).unwrap();
        self
    }

    pub fn ignoring(mut self, ignores: Stubbornness) -> FakeEmulator {
        self.ignores = ignores;
        self
    }

    pub fn offline_for(self, attempts: u32) -> FakeEmulator {
        self.offline.set(attempts);
        self
    }

    pub fn root(&self) -> PathBuf {
        self.root.path().to_path_buf()
    }

    pub fn locations(&self) -> Locations {
        Locations {
            sdk: self.root().join("sdk"),
            avd_home: self.root().join("avd"),
        }
    }

    pub fn shell(&self) -> FakeShell {
        let fake = self.clone();
        FakeShell::new(move |call| fake.respond(call))
    }

    pub fn launches(&self, shell: &FakeShell) -> Vec<String> {
        shell
            .calls()
            .into_iter()
            .filter(|call| call.contains("/emulator/emulator -avd "))
            .collect()
    }

    pub fn downloads(&self, shell: &FakeShell) -> Vec<String> {
        shell
            .calls()
            .into_iter()
            .filter(|call| call.contains("--sdk_root="))
            .collect()
    }

    fn install(&self, package: &str) {
        let marker = match package {
            "emulator" => "emulator/emulator".to_string(),
            "platform-tools" => "platform-tools/adb".to_string(),
            image => format!("{}/system.img", image.replace(';', "/")),
        };
        self.root.file(&format!("sdk/{marker}"), "");
    }

    fn respond(&self, call: &str) -> io::Result<Output> {
        let words: Vec<&str> = call.split(' ').collect();
        let emulator = self.root().join("sdk/emulator/emulator");
        if words[0] == emulator.display().to_string() && !emulator.is_file() {
            return Err(io::ErrorKind::NotFound.into());
        }
        if let Some(packages) = call
            .split_once(" --sdk_root=")
            .map(|(_, rest)| rest.split(' ').skip(1))
        {
            packages.for_each(|package| self.install(package));
        } else if call.contains("/emulator/emulator -avd ") {
            let ports = words.iter().skip_while(|word| **word != "-ports").nth(1);
            let console = ports.and_then(|ports| ports.split(',').next());
            self.console.set(console.and_then(|port| port.parse().ok()));
        }
        match words[..] {
            ["ps", ..] => ok(&self.process_table()),
            ["sysctl", ..] => ok("17179869184\n"),
            ["adb", .., "getprop", "sys.boot_completed"] => ok("1\n"),
            ["scrcpy", "--version"] => ok("scrcpy 3.1 <https://github.com/Genymobile/scrcpy>\n"),
            ["adb", .., "reboot", "-p"] if self.offline.get() > 0 => {
                self.offline.set(self.offline.get() - 1);
                fail("device offline")
            }
            ["adb", .., "reboot", "-p"] => self.exit_unless(&[
                Stubbornness::PowerOff,
                Stubbornness::Termination,
                Stubbornness::Everything,
            ]),
            ["kill", "-9", ..] => self.exit_unless(&[Stubbornness::Everything]),
            ["kill", ..] => {
                self.exit_unless(&[Stubbornness::Termination, Stubbornness::Everything])
            }
            _ => ok(""),
        }
    }

    fn exit_unless(&self, ignoring: &[Stubbornness]) -> io::Result<Output> {
        if !ignoring.contains(&self.ignores) {
            self.console.set(None);
        }
        ok("")
    }

    fn process_table(&self) -> String {
        match self.console.get() {
            Some(console) => format!(
                " 4242 /sdk/emulator/qemu/darwin-aarch64/qemu-system-aarch64-headless -avd featherdroid -ports {console},{}\n",
                console + 1
            ),
            None => String::new(),
        }
    }
}

#[derive(Clone)]
pub struct FakeDocker {
    status: Rc<Cell<Status>>,
    port: Rc<Cell<u16>>,
    has_image: bool,
}

impl FakeDocker {
    pub fn new(status: Status) -> FakeDocker {
        FakeDocker {
            status: Rc::new(Cell::new(status)),
            port: Rc::new(Cell::new(5599)),
            has_image: true,
        }
    }

    pub fn without_image(mut self) -> FakeDocker {
        self.has_image = false;
        self
    }

    pub fn status(&self) -> Status {
        self.status.get()
    }

    pub fn shell(&self) -> FakeShell {
        let docker = self.clone();
        FakeShell::new(move |call| docker.respond(call))
    }

    pub fn respond(&self, call: &str) -> io::Result<Output> {
        let words: Vec<&str> = call.split(' ').collect();
        match words[..] {
            ["docker", "ps", ..] => match self.status.get() {
                Status::Absent => ok(""),
                Status::Running => ok("running\n"),
                Status::Exited => ok("exited\n"),
            },
            ["docker", "image", ..] if !self.has_image => fail("No such image"),
            ["docker", "run", ..] if self.status.get() != Status::Absent => {
                fail("Conflict. The container name is already in use")
            }
            ["docker", "run", ..] => {
                let published = words.iter().find_map(|word| word.strip_suffix(":5555"));
                let port = published.and_then(|address| address.rsplit(':').next());
                self.port.set(port.unwrap().parse().unwrap());
                self.status.set(Status::Running);
                ok("f00d\n")
            }
            ["docker", "rm", ..] => {
                self.status.set(Status::Absent);
                ok("featherdroid\n")
            }
            ["docker", "port", ..] if self.status.get() == Status::Running => {
                ok(&format!("127.0.0.1:{}\n", self.port.get()))
            }
            ["docker", "port", ..] => {
                fail("Error response from daemon: No such container: featherdroid")
            }
            ["docker", "logs", ..] => ok("init: critical service crashed\n"),
            _ => ok(""),
        }
    }
}
