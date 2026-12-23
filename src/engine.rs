use crate::failure::Failure;
use crate::host::Host;
use crate::shell::Shell;
use crate::tier::Tier;

pub const DEFAULT_IMAGE: &str = "redroid/redroid:12.0.0_64only-latest";

const CONTAINER: &str = "featherdroid";
const VOLUME: &str = "featherdroid-data:/data";
const ADB_CONTAINER_PORT: &str = "5555";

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

#[derive(Debug, Clone)]
pub struct LaunchSpec {
    image: String,
    port: u16,
    tier: Tier,
    gpu: GpuMode,
    memfd: bool,
}

impl LaunchSpec {
    pub fn new(host: &Host, tier: Tier, image: Option<String>, port: u16) -> LaunchSpec {
        LaunchSpec {
            image: image.unwrap_or_else(|| DEFAULT_IMAGE.to_string()),
            port,
            tier,
            gpu: GpuMode::of(host),
            memfd: !host.ashmem,
        }
    }

    pub fn tier(&self) -> Tier {
        self.tier
    }

    fn run_args(&self) -> Vec<String> {
        let profile = self.tier.profile();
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
        args.push(self.image.clone());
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Absent,
    Running,
    Exited,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Started {
    Created,
    Reused,
}

pub trait Engine {
    fn start(&self, spec: &LaunchSpec) -> Result<Started, Failure>;

    fn stop(&self) -> Result<bool, Failure>;

    fn status(&self) -> Result<Status, Failure>;

    fn adb_serial(&self) -> Result<String, Failure>;

    fn logs(&self) -> String;
}

pub struct RedroidEngine<'a> {
    shell: &'a dyn Shell,
}

impl<'a> RedroidEngine<'a> {
    pub fn new(shell: &'a dyn Shell) -> RedroidEngine<'a> {
        RedroidEngine { shell }
    }

    fn create(&self, spec: &LaunchSpec) -> Result<Started, Failure> {
        self.ensure_image(&spec.image)?;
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
}

impl Engine for RedroidEngine<'_> {
    fn start(&self, spec: &LaunchSpec) -> Result<Started, Failure> {
        match self.status()? {
            Status::Running => Ok(Started::Reused),
            Status::Exited => {
                self.remove()?;
                self.create(spec)
            }
            Status::Absent => self.create(spec),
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

fn not_running(detail: &str) -> Failure {
    Failure(format!(
        "Android is not running. Run this first: featherdroid up\n{}",
        detail.trim_end()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeDocker, host};

    fn spec(host: &Host, tier: Tier, port: u16) -> LaunchSpec {
        LaunchSpec::new(host, tier, None, port)
    }

    #[test]
    fn creates_a_lite_container_bound_to_localhost() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();

        let started = RedroidEngine::new(&shell).start(&spec(&host(), Tier::Lite, 5599));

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
            .start(&spec(&host, Tier::Full, 6000))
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
        let spec = spec(&host(), Tier::Lite, 5599);

        engine.start(&spec).unwrap();
        let second = engine.start(&spec).unwrap();

        assert_eq!(second, Started::Reused);
        assert_eq!(shell.calls_starting_with("docker run").len(), 1);
    }

    #[test]
    fn an_exited_leftover_is_removed_and_recreated() {
        let docker = FakeDocker::new(Status::Exited);
        let shell = docker.shell();

        let started = RedroidEngine::new(&shell).start(&spec(&host(), Tier::Lite, 5599));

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
            .start(&spec(&host(), Tier::Lite, 5599))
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

        engine.start(&spec(&host(), Tier::Lite, 6123)).unwrap();

        assert_eq!(engine.adb_serial().unwrap(), "127.0.0.1:6123");
    }

    #[test]
    fn serial_is_unavailable_when_nothing_runs() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();

        let failure = RedroidEngine::new(&shell).adb_serial().unwrap_err();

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
