use crate::binder;
use crate::device::Device;
use crate::doctor::{Check, Problem, program_version};
use crate::engine::{Engine, LaunchSpec, Provision, Screen, Started, Status, Wording};
use crate::failure::Failure;
use crate::host::Host;
use crate::shell::Shell;
use crate::tier::{Profile, Tier};

pub const DEFAULT_IMAGE: &str = "redroid/redroid:12.0.0_64only-latest";
pub const DEFAULT_PORT: u16 = 5599;

const CONTAINER: &str = "featherdroid";
const VOLUME: &str = "featherdroid-data:/data";
const ADB_CONTAINER_PORT: &str = "5555";

const WORDING: Wording = Wording {
    started: "Container created",
    crashed: "The Android container stopped while starting.",
    exited: "Stopped. Run featherdroid up to recreate it.",
    shut_down: "Android is shut down. Your data is still in the featherdroid-data volume.",
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuMode {
    Host,
    Guest,
}

impl GpuMode {
    pub fn of(host: &Host) -> GpuMode {
        if host.accelerated_gpu() {
            GpuMode::Host
        } else {
            GpuMode::Guest
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            GpuMode::Host => "host",
            GpuMode::Guest => "guest",
        }
    }
}

struct ContainerSpec<'a> {
    image: &'a str,
    port: u16,
    profile: Profile,
    gpu: GpuMode,
    memfd: bool,
}

impl<'a> ContainerSpec<'a> {
    fn new(host: &Host, spec: &'a LaunchSpec) -> ContainerSpec<'a> {
        ContainerSpec {
            image: spec.image.as_deref().unwrap_or(DEFAULT_IMAGE),
            port: spec.port.unwrap_or(DEFAULT_PORT),
            profile: spec.profile(),
            gpu: GpuMode::of(host),
            memfd: !host.ashmem,
        }
    }

    fn run_args(&self) -> Vec<String> {
        let profile = self.profile;
        let publish = format!("127.0.0.1:{}:{ADB_CONTAINER_PORT}", self.port);
        let mut args: Vec<String> = [
            "run",
            "-d",
            "--name",
            CONTAINER,
            "--privileged",
            "-p",
            &publish,
            "-v",
            VOLUME,
        ]
        .map(String::from)
        .into();
        if let Some(limit) = profile.memory_limit {
            args.extend(["--memory".to_string(), format!("{limit}m")]);
        }
        args.push(self.image.to_string());
        args.extend([
            format!("androidboot.redroid_width={}", profile.width),
            format!("androidboot.redroid_height={}", profile.height),
            format!("androidboot.redroid_dpi={}", profile.dpi),
            format!("androidboot.redroid_fps={}", profile.fps),
            format!("androidboot.redroid_gpu_mode={}", self.gpu.name()),
        ]);
        if self.memfd {
            args.push("androidboot.use_memfd=true".to_string());
        }
        args
    }
}

pub struct RedroidEngine<'a> {
    shell: &'a dyn Shell,
}

impl<'a> RedroidEngine<'a> {
    pub fn new(shell: &'a dyn Shell) -> RedroidEngine<'a> {
        RedroidEngine { shell }
    }

    fn create(&self, spec: &ContainerSpec<'_>) -> Result<Started, Failure> {
        self.ensure_image(spec.image)?;
        let args = spec.run_args();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.shell.run("docker", &args)?;
        Ok(Started::Created)
    }

    fn ensure_image(&self, image: &str) -> Result<(), Failure> {
        let inspect = ["image", "inspect", "--format", "{{.Id}}", image];
        if self.shell.run("docker", &inspect).is_ok() {
            return Ok(());
        }
        self.shell.run_attached("docker", &["pull", image])
    }

    fn remove(&self) -> Result<(), Failure> {
        self.shell.run("docker", &["rm", "-f", CONTAINER])?;
        Ok(())
    }

    fn adb_serial(&self) -> Result<String, Failure> {
        let args = ["port", CONTAINER, ADB_CONTAINER_PORT];
        let published = self
            .shell
            .run("docker", &args)
            .map_err(|failure| not_running(&failure.0))?;
        published
            .lines()
            .next()
            .and_then(|address| address.rsplit(':').next())
            .and_then(|port| port.trim().parse::<u16>().ok())
            .map(|port| format!("127.0.0.1:{port}"))
            .ok_or_else(|| not_running(&published))
    }

    fn logs(&self) -> String {
        let args = ["logs", "--tail", "30", CONTAINER];
        match self.shell.capture("docker", &args) {
            Ok(output) => format!("{}{}", output.stdout, output.stderr),
            Err(error) => error.to_string(),
        }
    }
}

impl Engine for RedroidEngine<'_> {
    fn start(&self, host: &Host, spec: &LaunchSpec) -> Result<Started, Failure> {
        if spec.headless {
            return Err(Failure(
                "--headless applies to the emulator engine only.".into(),
            ));
        }
        let container = ContainerSpec::new(host, spec);
        match self.status()? {
            Status::Running => Ok(Started::Reused),
            Status::Exited => {
                self.remove()?;
                self.create(&container)
            }
            Status::Absent => self.create(&container),
        }
    }

    fn stop(&self) -> Result<bool, Failure> {
        if self.status()? == Status::Absent {
            return Ok(false);
        }
        self.remove()?;
        Ok(true)
    }

    fn status(&self) -> Result<Status, Failure> {
        let filter = format!("name=^{CONTAINER}$");
        let args = ["ps", "-a", "--filter", &filter, "--format", "{{.State}}"];
        Ok(match self.shell.run("docker", &args)?.as_str() {
            "" => Status::Absent,
            "running" => Status::Running,
            _ => Status::Exited,
        })
    }

    fn device(&self) -> Result<Device<'_>, Failure> {
        Ok(Device::over_tcp(self.shell, self.adb_serial()?))
    }

    fn screen(&self) -> Result<Screen<'_>, Failure> {
        Ok(Screen::Mirror {
            device: self.device()?,
            install_hint: "sudo apt install scrcpy",
        })
    }

    fn diagnostics(&self) -> String {
        format!(
            "Container logs (docker logs featherdroid):\n{}\nFor kernel logs: sudo dmesg | tail -n 30",
            self.logs().trim_end()
        )
    }

    fn wording(&self) -> &'static Wording {
        &WORDING
    }
}

impl Provision for RedroidEngine<'_> {
    fn default_tier(&self, host: &Host) -> Tier {
        Tier::of(host)
    }

    fn requirements(&self, host: &Host) -> Vec<Check> {
        vec![
            Check {
                name: "docker",
                required: true,
                outcome: docker_server(self.shell),
            },
            Check {
                name: "binder",
                required: true,
                outcome: binder_support(host),
            },
            Check {
                name: "adb",
                required: true,
                outcome: program_version(self.shell, "adb", "version", "sudo apt install adb"),
            },
        ]
    }

    fn extras(&self) -> Vec<Check> {
        vec![Check {
            name: "scrcpy",
            required: false,
            outcome: program_version(self.shell, "scrcpy", "--version", "sudo apt install scrcpy"),
        }]
    }

    fn summary(&self, host: &Host) -> String {
        format!(
            "RAM {} MB, {} cores, GPU {} -> tier {}, graphics {}",
            host.mem_mb,
            host.cores,
            host.gpu_driver.as_deref().unwrap_or("none"),
            Tier::of(host).name(),
            GpuMode::of(host).name()
        )
    }

    fn setup(&self) -> Result<(), Failure> {
        binder::load(self.shell)
    }
}

fn not_running(detail: &str) -> Failure {
    Failure(format!(
        "Android is not running. Run this first: featherdroid up\n{}",
        detail.trim_end()
    ))
}

fn docker_server(shell: &dyn Shell) -> Result<String, Problem> {
    let args = ["version", "--format", "{{.Server.Version}}"];
    let output = shell.capture("docker", &args).map_err(|error| Problem {
        reason: format!("could not run docker: {error}"),
        fix: "sudo apt install docker.io && sudo usermod -aG docker $USER \
              (then log out and back in)"
            .to_string(),
    })?;
    if output.success {
        return Ok(format!("server {}", output.stdout.trim()));
    }
    let reason = output.stderr.trim().to_string();
    let fix = if reason.contains("permission denied") {
        "sudo usermod -aG docker $USER (then log out and back in)"
    } else {
        "sudo systemctl enable --now docker"
    };
    Err(Problem {
        reason,
        fix: fix.to_string(),
    })
}

fn binder_support(host: &Host) -> Result<String, Problem> {
    if host.binder {
        Ok("the kernel provides binderfs".to_string())
    } else {
        Err(Problem {
            reason: "the kernel has not loaded binder".to_string(),
            fix: "featherdroid setup".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeDocker, host};

    fn spec(tier: Tier, port: Option<u16>) -> LaunchSpec {
        LaunchSpec {
            tier,
            image: None,
            port,
            headless: false,
            memory: None,
        }
    }

    #[test]
    fn creates_a_lite_container_bound_to_localhost() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();

        let started = RedroidEngine::new(&shell).start(&host(), &spec(Tier::Lite, None));

        assert_eq!(started.unwrap(), Started::Created);
        assert_eq!(
            shell.calls_starting_with("docker run"),
            [
                "docker run -d --name featherdroid --privileged -p 127.0.0.1:5599:5555 -v featherdroid-data:/data \
              --memory 2048m redroid/redroid:12.0.0_64only-latest \
              androidboot.redroid_width=540 androidboot.redroid_height=960 \
              androidboot.redroid_dpi=240 androidboot.redroid_fps=24 \
              androidboot.redroid_gpu_mode=guest androidboot.use_memfd=true"
            ]
        );
    }

    #[test]
    fn full_tier_with_supported_gpu_and_ashmem_has_no_limit_or_memfd() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();
        let host = Host {
            gpu_driver: Some("i915".into()),
            ashmem: true,
            ..host()
        };

        RedroidEngine::new(&shell)
            .start(&host, &spec(Tier::Full, Some(6000)))
            .unwrap();

        let run = &shell.calls_starting_with("docker run")[0];
        assert!(run.contains("androidboot.redroid_gpu_mode=host"));
        assert!(run.contains("androidboot.redroid_width=1080"));
        assert!(!run.contains("--memory"));
        assert!(!run.contains("use_memfd"));
    }

    #[test]
    fn starting_twice_reuses_the_running_container() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();
        let engine = RedroidEngine::new(&shell);
        let spec = spec(Tier::Lite, None);

        engine.start(&host(), &spec).unwrap();
        let second = engine.start(&host(), &spec).unwrap();

        assert_eq!(second, Started::Reused);
        assert_eq!(shell.calls_starting_with("docker run").len(), 1);
    }

    #[test]
    fn an_exited_leftover_is_removed_and_recreated() {
        let docker = FakeDocker::new(Status::Exited);
        let shell = docker.shell();

        let started = RedroidEngine::new(&shell).start(&host(), &spec(Tier::Lite, None));

        assert_eq!(started.unwrap(), Started::Created);
        assert_eq!(docker.status(), Status::Running);
        assert_eq!(
            shell.calls_starting_with("docker rm"),
            ["docker rm -f featherdroid"]
        );
    }

    #[test]
    fn a_missing_image_is_pulled_before_running() {
        let docker = FakeDocker::new(Status::Absent).without_image();
        let shell = docker.shell();

        RedroidEngine::new(&shell)
            .start(&host(), &spec(Tier::Lite, None))
            .unwrap();

        assert_eq!(
            shell.calls_starting_with("docker pull"),
            ["docker pull redroid/redroid:12.0.0_64only-latest"]
        );
        assert_eq!(docker.status(), Status::Running);
    }

    #[test]
    fn serial_follows_the_published_port() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();
        let engine = RedroidEngine::new(&shell);

        engine
            .start(&host(), &spec(Tier::Lite, Some(6123)))
            .unwrap();

        assert_eq!(engine.device().unwrap().serial(), "127.0.0.1:6123");
    }

    #[test]
    fn serial_is_unavailable_when_nothing_runs() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();

        let engine = RedroidEngine::new(&shell);
        let failure = engine.device().map(|_| ()).unwrap_err();

        assert!(failure.0.contains("No such container"), "{failure}");
    }

    #[test]
    fn stopping_removes_the_container_and_keeps_the_volume() {
        let docker = FakeDocker::new(Status::Running);
        let shell = docker.shell();
        let engine = RedroidEngine::new(&shell);

        assert!(engine.stop().unwrap());
        assert!(!engine.stop().unwrap());

        assert_eq!(docker.status(), Status::Absent);
        assert!(shell.calls_starting_with("docker volume").is_empty());
        assert_eq!(
            shell.calls_starting_with("docker rm"),
            ["docker rm -f featherdroid"]
        );
    }

    #[test]
    fn status_distinguishes_absent_running_and_exited() {
        for expected in [Status::Absent, Status::Running, Status::Exited] {
            let docker = FakeDocker::new(expected);
            let shell = docker.shell();

            assert_eq!(RedroidEngine::new(&shell).status().unwrap(), expected);
        }
    }
}
