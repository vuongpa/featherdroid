use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::doctor::Check;
use crate::emulator::Installation;
use crate::emulator::avd::Avd;
use crate::emulator::console::ConsoleClient;
use crate::emulator::engine::EmulatorEngine;
use crate::emulator::frontend::{Frontend, Step};
use crate::emulator::packages::{License, Package, packages};
use crate::emulator::provision::EmulatorProvision;
use crate::emulator::sdk::AndroidSdk;
use crate::engine::{LaunchSpec, Status};
use crate::failure::Failure;
use crate::host::Host;
use crate::provision::Provision;
use crate::shell::{Conversation, Heard, Output, Shell};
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
    calls: Rc<RefCell<Vec<String>>>,
    respond: Respond,
}

impl FakeShell {
    pub fn new(respond: impl Fn(&str) -> io::Result<Output> + 'static) -> FakeShell {
        FakeShell {
            calls: Rc::default(),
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

    fn converse(&self, program: &str, args: &[&str]) -> io::Result<Box<dyn Conversation>> {
        let call = format!("converse {program} {}", args.join(" "));
        self.calls.borrow_mut().push(call.clone());
        let output = (self.respond)(&call)?;
        Ok(Box::new(FakeConversation {
            lines: output.stdout.lines().map(String::from).collect(),
            success: output.success,
            said: self.calls.clone(),
        }))
    }
}

pub struct FakeConversation {
    lines: VecDeque<String>,
    success: bool,
    said: Rc<RefCell<Vec<String>>>,
}

impl Conversation for FakeConversation {
    fn hear(&mut self, _wait: Duration) -> Heard {
        match self.lines.pop_front() {
            Some(line) if line.is_empty() => Heard::Silence,
            Some(line) => Heard::Line(line),
            None => Heard::Closed,
        }
    }

    fn say(&mut self, line: &str) {
        self.said.borrow_mut().push(format!("say {line}"));
    }

    fn finish(&mut self) -> bool {
        self.success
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

pub struct FakeConsole {
    address: SocketAddr,
    received: Arc<Mutex<Vec<String>>>,
}

impl FakeConsole {
    pub fn start() -> FakeConsole {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let received = Arc::new(Mutex::new(Vec::new()));
        let log = received.clone();
        thread::spawn(move || {
            for stream in listener.incoming().map_while(Result::ok) {
                let mut replies = stream.try_clone().unwrap();
                replies
                    .write_all(b"Android Console: type 'help'\r\nOK\r\n")
                    .unwrap();
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    let reply = if line.contains("refused") {
                        "KO: no\r\n"
                    } else {
                        "OK\r\n"
                    };
                    log.lock().unwrap().push(line);
                    replies.write_all(reply.as_bytes()).unwrap();
                }
            }
        });
        FakeConsole { address, received }
    }

    pub fn client(&self, token_file: PathBuf) -> ConsoleClient {
        ConsoleClient::new(self.address, token_file)
    }

    pub fn received(&self) -> Vec<String> {
        self.received.lock().unwrap().clone()
    }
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

pub struct FakeFrontend {
    accepts: bool,
    asked: RefCell<Vec<Vec<&'static str>>>,
    cancelled: Cell<bool>,
}

impl FakeFrontend {
    pub fn accepting() -> FakeFrontend {
        FakeFrontend {
            accepts: true,
            asked: RefCell::default(),
            cancelled: Cell::new(false),
        }
    }

    pub fn declining() -> FakeFrontend {
        FakeFrontend {
            accepts: false,
            ..FakeFrontend::accepting()
        }
    }

    pub fn cancel(&self) {
        self.cancelled.set(true);
    }

    pub fn asked(&self) -> Vec<Vec<&'static str>> {
        self.asked.borrow().clone()
    }
}

impl Frontend for FakeFrontend {
    fn accept_licenses(&self, licenses: &[&License]) -> Result<bool, Failure> {
        let ids = licenses.iter().map(|license| license.id).collect();
        self.asked.borrow_mut().push(ids);
        Ok(self.accepts)
    }

    fn progress(&self, _step: &Step<'_>) {}

    fn cancelled(&self) -> bool {
        self.cancelled.get()
    }
}

fn downloaded_package(archive: &str) -> io::Result<&'static Package> {
    [(true, "arm64-v8a"), (false, "x86_64")]
        .into_iter()
        .filter_map(|(mac, abi)| packages(mac, abi))
        .flatten()
        .find(|package| archive.ends_with(package.file))
        .ok_or_else(|| io::Error::other("unknown archive"))
}

fn unpack(call: &str) -> io::Result<Output> {
    let words: Vec<&str> = call.split(' ').collect();
    let ["unzip", "-q", "-o", archive, "-d", staging] = words[..] else {
        return fail("unexpected unzip call");
    };
    let package = downloaded_package(archive)?;
    let folder = Path::new(package.component).file_name().unwrap();
    let unpacked = Path::new(staging).join(folder);
    fs::create_dir_all(&unpacked)?;
    fs::write(unpacked.join(package.proof), "")?;
    ok("")
}

fn checksum(call: &str) -> io::Result<Output> {
    ok(&format!("{}  archive\n", downloaded_package(call)?.sha1))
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
        for file in [
            "sdk/platform-tools/adb",
            "sdk/emulator/emulator",
            "sdk/system-images/android-30/google_apis_playstore/arm64-v8a/system.img",
        ] {
            sdk.root.file(file, "");
        }
        sdk
    }

    pub fn ready() -> FakeSdk {
        let sdk = FakeSdk::with_tools();
        sdk.root.file(AVD_CONFIG, "PlayStore.enabled=true\n");
        sdk
    }

    pub fn path(&self) -> PathBuf {
        self.root.path().join("sdk")
    }

    pub fn state(&self) -> PathBuf {
        self.root.path().join("state")
    }

    pub fn root(&self) -> String {
        self.path().display().to_string()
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

    pub fn installation(&self) -> Installation {
        Installation {
            mac: true,
            abi: "arm64-v8a",
            sdk: AndroidSdk::locate(None, &[], self.path(), "arm64-v8a"),
            avd: Avd::new(self.avd_home().into()),
            state_directory: self.state(),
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
        frontend: &'a dyn Frontend,
    ) -> EmulatorProvision<'a> {
        EmulatorProvision::new(shell, self.installation(), platform, frontend)
    }

    pub fn shell(&self) -> FakeShell {
        FakeShell::new(self.responder())
    }

    pub fn shell_overriding(
        &self,
        answer: impl Fn(&str) -> Option<io::Result<Output>> + 'static,
    ) -> FakeShell {
        let respond = self.responder();
        FakeShell::new(move |call| answer(call).unwrap_or_else(|| respond(call)))
    }

    pub fn killer(&self) -> impl Fn() + 'static {
        let command = self.command.clone();
        move || {
            command.replace(None);
        }
    }

    pub fn shell_failing(&self, prefix: &'static str) -> FakeShell {
        self.shell_answering(prefix, || fail("it broke"))
    }

    pub fn shell_answering(
        &self,
        prefix: &'static str,
        answer: fn() -> io::Result<Output>,
    ) -> FakeShell {
        let respond = self.responder();
        FakeShell::new(move |call| {
            if call.starts_with(prefix) {
                answer()
            } else {
                respond(call)
            }
        })
    }

    fn responder(&self) -> impl Fn(&str) -> io::Result<Output> + 'static {
        let command = self.command.clone();
        let obeys_quit = self.obeys_quit.clone();
        move |call: &str| {
            if let Some(launch) = call.strip_prefix("spawn env ") {
                command.replace(Some(launch.to_string()));
                return ok(EMULATOR_PID);
            }
            if call.starts_with("spawn ") {
                return ok("7");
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
            if call.starts_with("unzip ") {
                return unpack(call);
            }
            if call.starts_with("shasum ") || call.starts_with("sha1sum ") {
                return checksum(call);
            }
            if call.ends_with("getprop sys.boot_completed") {
                return ok("1\n");
            }
            ok("")
        }
    }
}
