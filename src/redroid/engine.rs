use std::path::Path;

use crate::engine::{Engine, LaunchSpec, Started, Status, Wording};
use crate::failure::Failure;
use crate::redroid::MIRROR_INSTALL;
use crate::redroid::kernel::Kernel;
use crate::shell::Shell;

pub const DEFAULT_IMAGE: &str = "redroid/redroid:12.0.0_64only-latest";
pub const DEFAULT_PORT: u16 = 5599;

const CONTAINER: &str = "featherdroid";
const VOLUME: &str = "featherdroid-data:/data";
const ADB_CONTAINER_PORT: &str = "5555";

pub(crate) const NOT_RUNNING: &str = "Android is not running. Run this first: featherdroid up";

static WORDING: Wording = Wording {
    created: "Container created",
    stopped_while_starting: "The Android container stopped while starting.",
    stopped_status: "Stopped. Run featherdroid up to recreate it.",
    shut_down: "Android is shut down. Your data is still in the featherdroid-data volume.",
    mirror_install: MIRROR_INSTALL,
    setup_usage: "load the binder module (needs sudo)",
    screen_hint: "Open the screen with: featherdroid screen",
    reused: "Android is already running, reusing it. To change settings, run featherdroid down, then featherdroid up.",
};

pub struct RedroidEngine<'a> {
    shell: &'a dyn Shell,
    root: &'a Path,
}

impl<'a> RedroidEngine<'a> {
    pub fn new(shell: &'a dyn Shell, root: &'a Path) -> RedroidEngine<'a> {
        RedroidEngine { shell, root }
    }

    fn create(&self, spec: &LaunchSpec) -> Result<Started, Failure> {
        let image = spec.image.as_deref().unwrap_or(DEFAULT_IMAGE);
        self.ensure_image(image)?;
        let args = run_args(spec, image, &Kernel::probe(self.root));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        self.shell.run("docker", &args)?;
        Ok(Started::Created)
    }

    pub(crate) fn ensure_image(&self, image: &str) -> Result<(), Failure> {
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

    pub(crate) fn container_report(&self) -> String {
        format!(
            "Container logs (docker logs featherdroid):\n{}",
            self.logs().trim_end()
        )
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

    fn diagnostics(&self) -> String {
        format!(
            "{}\nFor kernel logs: sudo dmesg | tail -n 30",
            self.container_report()
        )
    }

    fn boot_commands(&self) -> &'static [&'static [&'static str]] {
        &[]
    }

    fn wording(&self) -> &'static Wording {
        &WORDING
    }
}

fn run_args(spec: &LaunchSpec, image: &str, kernel: &Kernel) -> Vec<String> {
    let profile = spec.tier.profile();
    let port = spec.port.unwrap_or(DEFAULT_PORT);
    let publish = format!("127.0.0.1:{port}:{ADB_CONTAINER_PORT}");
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
    args.push(image.to_string());
    args.extend([
        format!("androidboot.redroid_width={}", profile.width),
        format!("androidboot.redroid_height={}", profile.height),
        format!("androidboot.redroid_dpi={}", profile.dpi),
        format!("androidboot.redroid_fps={}", profile.fps),
        format!("androidboot.redroid_gpu_mode={}", kernel.gpu_mode().name()),
    ]);
    if !kernel.ashmem {
        args.push("androidboot.use_memfd=true".to_string());
    }
    args
}

fn not_running(detail: &str) -> Failure {
    Failure(format!("{NOT_RUNNING}\n{}", detail.trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeDocker, FakeRoot, host};
    use crate::tier::Tier;

    fn spec(tier: Tier, port: Option<u16>) -> LaunchSpec {
        LaunchSpec {
            host: host(),
            tier,
            image: None,
            port,
            memory: None,
        }
    }

    #[test]
    fn creates_a_lite_container_bound_to_localhost() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();
        let root = FakeRoot::new();

        let started = RedroidEngine::new(&shell, root.path()).start(&spec(Tier::Lite, None));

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
        let root = FakeRoot::new();
        root.file("dev/ashmem", "");
        root.render_node("renderD128", "i915");

        RedroidEngine::new(&shell, root.path())
            .start(&spec(Tier::Full, Some(6000)))
            .unwrap();

        let run = &shell.calls_starting_with("docker run")[0];
        assert!(run.contains("127.0.0.1:6000:5555"));
        assert!(run.contains("androidboot.redroid_gpu_mode=host"));
        assert!(run.contains("androidboot.redroid_width=1080"));
        assert!(!run.contains("--memory"));
        assert!(!run.contains("use_memfd"));
    }

    #[test]
    fn starting_twice_reuses_the_running_container() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();
        let root = FakeRoot::new();
        let engine = RedroidEngine::new(&shell, root.path());
        let spec = spec(Tier::Lite, None);

        engine.start(&spec).unwrap();
        let second = engine.start(&spec).unwrap();

        assert_eq!(second, Started::Reused);
        assert_eq!(shell.calls_starting_with("docker run").len(), 1);
    }

    #[test]
    fn an_exited_leftover_is_removed_and_recreated() {
        let docker = FakeDocker::new(Status::Exited);
        let shell = docker.shell();
        let root = FakeRoot::new();

        let started = RedroidEngine::new(&shell, root.path()).start(&spec(Tier::Lite, None));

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
        let root = FakeRoot::new();

        RedroidEngine::new(&shell, root.path())
            .start(&spec(Tier::Lite, None))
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
        let root = FakeRoot::new();
        let engine = RedroidEngine::new(&shell, root.path());

        engine.start(&spec(Tier::Lite, Some(6123))).unwrap();

        assert_eq!(engine.adb_serial().unwrap(), "127.0.0.1:6123");
    }

    #[test]
    fn serial_is_unavailable_when_nothing_runs() {
        let docker = FakeDocker::new(Status::Absent);
        let shell = docker.shell();
        let root = FakeRoot::new();

        let failure = RedroidEngine::new(&shell, root.path())
            .adb_serial()
            .unwrap_err();

        assert!(failure.0.contains("No such container"), "{failure}");
    }

    #[test]
    fn stopping_removes_the_container_and_keeps_the_volume() {
        let docker = FakeDocker::new(Status::Running);
        let shell = docker.shell();
        let root = FakeRoot::new();
        let engine = RedroidEngine::new(&shell, root.path());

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
            let root = FakeRoot::new();

            assert_eq!(
                RedroidEngine::new(&shell, root.path()).status().unwrap(),
                expected
            );
        }
    }

    #[test]
    fn boot_failures_point_at_the_container_and_kernel_logs() {
        let docker = FakeDocker::new(Status::Running);
        let shell = docker.shell();
        let root = FakeRoot::new();

        assert_eq!(
            RedroidEngine::new(&shell, root.path()).diagnostics(),
            "Container logs (docker logs featherdroid):\ninit: critical service crashed\nFor kernel logs: sudo dmesg | tail -n 30"
        );
    }
}
