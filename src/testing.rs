use std::cell::{Cell, RefCell};
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crate::avd::Avd;
use crate::emulator::{EmulatorEngine, Installation};
use crate::engine::Status;
use crate::host::Host;
use crate::os::Os;
use crate::sdk::AndroidSdk;
use crate::shell::{Output, Shell};
use crate::wait::WaitPolicy;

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
        gpu_driver: None,
        binder: true,
        ashmem: false,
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

    fn spawn(&self, program: &str, args: &[&str], _log: &Path) -> io::Result<u32> {
        let output = self.capture(&format!("spawn {program}"), args)?;
        output
            .stdout
            .trim()
            .parse()
            .map_err(|_| io::Error::from(io::ErrorKind::NotFound))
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

const EMULATOR_PID: &str = "4242";
const AVD_CONFIG: &str = "avd/featherdroid.avd/config.ini";

#[derive(Clone)]
pub struct FakeEmulator {
    root: PathBuf,
    command: Rc<RefCell<Option<String>>>,
    obeys_quit: Rc<Cell<bool>>,
    crash: Rc<RefCell<Option<String>>>,
}

impl FakeEmulator {
    fn new(root: &Path) -> FakeEmulator {
        FakeEmulator {
            root: root.to_path_buf(),
            command: Rc::default(),
            obeys_quit: Rc::new(Cell::new(true)),
            crash: Rc::default(),
        }
    }

    pub fn shell(&self) -> FakeShell {
        let emulator = self.clone();
        FakeShell::new(move |call| emulator.respond(call))
    }

    pub fn die(&self) {
        self.command.replace(None);
    }

    pub fn replace_with(&self, command: &str) {
        self.command.replace(Some(command.to_string()));
    }

    pub fn ignore_quit_requests(&self) {
        self.obeys_quit.set(false);
    }

    pub fn crash_while_booting(&self, message: &str) {
        self.crash.replace(Some(message.to_string()));
    }

    fn respond(&self, call: &str) -> io::Result<Output> {
        if let Some(launch) = call.strip_prefix("spawn env ") {
            self.replace_with(launch);
            return ok(EMULATOR_PID);
        }
        if call.starts_with("ps ") {
            return match self.command.borrow().as_deref() {
                Some(command) => ok(command),
                None => fail(""),
            };
        }
        if call.ends_with("emu kill") && self.obeys_quit.get() || call.starts_with("kill ") {
            self.die();
        }
        if call.contains("pm disable-user") && call.contains("youtube") {
            return fail("java.lang.IllegalArgumentException: Unknown package");
        }
        if call.contains("avdmanager create avd") {
            let config = self.root.join(AVD_CONFIG);
            fs::create_dir_all(config.parent().unwrap())?;
            fs::write(config, "PlayStore.enabled=true\n")?;
        }
        if call.contains("getprop") {
            if let Some(message) = self.crash.borrow().as_deref() {
                fs::write(self.root.join("state/emulator.log"), message)?;
                self.die();
                return fail("error: device offline");
            }
            return ok("1\n");
        }
        ok("")
    }
}

pub struct FakeMac {
    root: FakeRoot,
    pub emulator: FakeEmulator,
}

impl FakeMac {
    pub fn empty() -> FakeMac {
        let root = FakeRoot::new();
        let emulator = FakeEmulator::new(root.path());
        FakeMac { root, emulator }
    }

    pub fn with_tools() -> FakeMac {
        let mac = FakeMac::empty();
        for tool in [
            "sdk/cmdline-tools/latest/bin/sdkmanager",
            "sdk/cmdline-tools/latest/bin/avdmanager",
            "sdk/emulator/emulator",
        ] {
            mac.root.file(tool, "");
        }
        mac
    }

    pub fn ready() -> FakeMac {
        let mac = FakeMac::with_tools();
        mac.root.file(AVD_CONFIG, "PlayStore.enabled=true\n");
        mac
    }

    pub fn sdk_root(&self) -> String {
        self.root.path().join("sdk").display().to_string()
    }

    pub fn avd_home(&self) -> String {
        self.root.path().join("avd").display().to_string()
    }

    pub fn config(&self) -> String {
        fs::read_to_string(self.root.path().join(AVD_CONFIG)).unwrap()
    }

    pub fn engine<'a>(&self, shell: &'a FakeShell) -> EmulatorEngine<'a> {
        self.engine_on(Os::MacOs, shell)
    }

    pub fn engine_on<'a>(&self, os: Os, shell: &'a FakeShell) -> EmulatorEngine<'a> {
        let installation = Installation {
            os,
            abi: "arm64-v8a",
            sdk: AndroidSdk::locate(os, Some(self.sdk_root().into()), &[]),
            avd: Avd::new(self.avd_home().into()),
            state_directory: self.root.path().join("state"),
        };
        let shutdown = WaitPolicy {
            deadline: Duration::ZERO,
            interval: Duration::ZERO,
        };
        EmulatorEngine::new(shell, installation, shutdown)
    }
}
