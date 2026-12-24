use std::cell::{Cell, RefCell};
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crate::doctor::Check;
use crate::emulator::Installation;
use crate::emulator::avd::Avd;
use crate::emulator::engine::EmulatorEngine;
use crate::emulator::provision::EmulatorProvision;
use crate::emulator::sdk::AndroidSdk;
use crate::engine::{LaunchSpec, Status};
use crate::failure::Failure;
use crate::host::Host;
use crate::provision::Provision;
use crate::shell::{Output, Shell};
use crate::tier::Tier;
use crate::up::BootPolicy;
use crate::vm::machine::State;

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

    fn spawn(&self, program: &str, args: &[&str], _log: &Path) -> io::Result<u32> {
        let call = format!("spawn {program} {}", args.join(" "));
        self.calls.borrow_mut().push(call.clone());
        let output = (self.respond)(&call)?;
        output.stdout.trim().parse().map_err(io::Error::other)
    }
}

#[derive(Clone)]
pub struct FakeMac {
    state: Rc<Cell<State>>,
    docker: FakeDocker,
    docker_broken: bool,
    config: Rc<RefCell<(PathBuf, String)>>,
}

impl FakeMac {
    pub fn new(state: State) -> FakeMac {
        FakeMac {
            state: Rc::new(Cell::new(state)),
            docker: FakeDocker::new(Status::Absent),
            docker_broken: false,
            config: Rc::default(),
        }
    }

    pub fn without_image(mut self) -> FakeMac {
        self.docker = self.docker.without_image();
        self
    }

    pub fn with_broken_docker(mut self) -> FakeMac {
        self.docker_broken = true;
        self
    }

    pub fn state(&self) -> State {
        self.state.get()
    }

    pub fn config(&self) -> String {
        self.config.borrow().1.clone()
    }

    pub fn config_file(&self) -> PathBuf {
        self.config.borrow().0.clone()
    }

    pub fn shell(&self) -> FakeShell {
        let mac = self.clone();
        FakeShell::new(move |call| mac.respond(call))
    }

    fn respond(&self, call: &str) -> io::Result<Output> {
        if let Some(command) = call.strip_prefix("limactl shell --workdir / featherdroid sudo ") {
            return match self.state.get() {
                State::Running if self.docker_broken => fail("Cannot connect to the Docker daemon"),
                State::Running => self.docker.respond(command),
                _ => fail("instance \"featherdroid\" is not running"),
            };
        }
        let words: Vec<&str> = call.split(' ').collect();
        match words[..] {
            ["limactl", "list", ..] => ok(match self.state.get() {
                State::Absent => "",
                State::Stopped => "featherdroid Stopped\n",
                State::Running => "featherdroid Running\n",
            }),
            [
                "limactl",
                "start",
                "--name=featherdroid",
                "--tty=false",
                file,
            ] => {
                *self.config.borrow_mut() = (file.into(), fs::read_to_string(file)?);
                self.state.set(State::Running);
                ok("")
            }
            ["limactl", "start", ..] if self.state.get() == State::Stopped => {
                self.state.set(State::Running);
                ok("")
            }
            ["limactl", "edit", ..] if self.state.get() == State::Stopped => ok(""),
            ["limactl", "stop", ..] if self.state.get() == State::Running => {
                self.docker.halt();
                self.state.set(State::Stopped);
                ok("")
            }
            ["limactl", "start" | "edit" | "stop", ..] => fail("unexpected instance state"),
            ["docker", ..] => Err(io::ErrorKind::NotFound.into()),
            ["sysctl", ..] => ok("17179869184\n"),
            ["adb", .., "getprop", "sys.boot_completed"] => ok("1\n"),
            ["scrcpy", "--version"] => ok("scrcpy 3.1 <https://github.com/Genymobile/scrcpy>\n"),
            _ => ok(""),
        }
    }
}

#[derive(Clone)]
pub struct FakeDocker {
    status: Rc<Cell<Status>>,
    port: Rc<Cell<u16>>,
    has_image: Rc<Cell<bool>>,
}

impl FakeDocker {
    pub fn new(status: Status) -> FakeDocker {
        FakeDocker {
            status: Rc::new(Cell::new(status)),
            port: Rc::new(Cell::new(5599)),
            has_image: Rc::new(Cell::new(true)),
        }
    }

    pub fn without_image(self) -> FakeDocker {
        self.has_image.set(false);
        self
    }

    pub fn halt(&self) {
        if self.status.get() == Status::Running {
            self.status.set(Status::Exited);
        }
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
            ["docker", "image", ..] if !self.has_image.get() => fail("No such image"),
            ["docker", "pull", ..] => {
                self.has_image.set(true);
                ok("")
            }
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

pub fn game(cores: usize, memory: Option<u32>) -> LaunchSpec {
    LaunchSpec {
        host: Host { cores, ..host() },
        tier: Tier::Game,
        image: None,
        port: None,
        memory,
    }
}

const EMULATOR_PID: &str = "4242";
const AVD_CONFIG: &str = "avd/featherdroid.avd/config.ini";

pub struct FakeSdk {
    root: Rc<FakeRoot>,
    command: Rc<RefCell<Option<String>>>,
    obeys_quit: Rc<Cell<bool>>,
}

pub struct FakePlatform;

impl Provision for FakePlatform {
    fn host(&self) -> Result<Host, Failure> {
        Ok(host())
    }

    fn required_checks(&self, _host: &Host) -> Vec<Check> {
        Vec::new()
    }

    fn optional_checks(&self, _host: &Host) -> Vec<Check> {
        Vec::new()
    }

    fn setup(&self) -> Result<(), Failure> {
        Ok(())
    }
}

impl FakeSdk {
    pub fn empty() -> FakeSdk {
        FakeSdk {
            root: Rc::new(FakeRoot::new()),
            command: Rc::default(),
            obeys_quit: Rc::new(Cell::new(true)),
        }
    }

    pub fn with_tools() -> FakeSdk {
        let sdk = FakeSdk::empty();
        for tool in [
            "sdk/cmdline-tools/latest/bin/sdkmanager",
            "sdk/cmdline-tools/latest/bin/avdmanager",
            "sdk/emulator/emulator",
        ] {
            sdk.root.file(tool, "");
        }
        sdk
    }

    pub fn ready() -> FakeSdk {
        let sdk = FakeSdk::with_tools();
        sdk.root.file(AVD_CONFIG, "PlayStore.enabled=true\n");
        sdk
    }

    pub fn root(&self) -> String {
        self.root.path().join("sdk").display().to_string()
    }

    pub fn avd_home(&self) -> String {
        self.root.path().join("avd").display().to_string()
    }

    pub fn config(&self) -> String {
        fs::read_to_string(self.root.path().join(AVD_CONFIG)).unwrap()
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

    fn installation(&self) -> Installation {
        Installation {
            mac: true,
            abi: "arm64-v8a",
            sdk: AndroidSdk::locate(true, Some(self.root().into()), &[]),
            avd: Avd::new(self.avd_home().into()),
            state_directory: self.root.path().join("state"),
        }
    }

    pub fn engine<'a>(&self, shell: &'a FakeShell) -> EmulatorEngine<'a> {
        let shutdown = BootPolicy {
            deadline: Duration::ZERO,
            interval: Duration::ZERO,
        };
        EmulatorEngine::new(shell, self.installation(), shutdown)
    }

    pub fn provision<'a>(
        &self,
        shell: &'a FakeShell,
        platform: &'a FakePlatform,
    ) -> EmulatorProvision<'a> {
        EmulatorProvision::new(shell, self.installation(), platform)
    }

    pub fn shell(&self) -> FakeShell {
        let root = self.root.clone();
        let command = self.command.clone();
        let obeys_quit = self.obeys_quit.clone();
        FakeShell::new(move |call| {
            if let Some(launch) = call.strip_prefix("spawn env ") {
                command.replace(Some(launch.to_string()));
                return ok(EMULATOR_PID);
            }
            if call.starts_with("ps ") {
                return match command.borrow().as_deref() {
                    Some(running) => ok(running),
                    None => fail(""),
                };
            }
            if call.ends_with("emu kill") && obeys_quit.get() || call.starts_with("kill ") {
                command.replace(None);
            }
            if call.contains("avdmanager create avd") {
                root.file(AVD_CONFIG, "PlayStore.enabled=true\n");
            }
            ok("")
        })
    }
}
