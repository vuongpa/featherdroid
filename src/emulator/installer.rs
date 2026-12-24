use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::emulator::frontend::{Frontend, Step};
use crate::emulator::packages::Package;
use crate::failure::Failure;
use crate::shell::Shell;

pub struct Installer<'a> {
    pub shell: &'a dyn Shell,
    pub frontend: &'a dyn Frontend,
    pub mac: bool,
    pub sdk: &'a Path,
    pub downloads: PathBuf,
}

impl Installer<'_> {
    pub fn install(&self, packages: &[&Package]) -> Result<(), Failure> {
        let total = packages.iter().map(|package| package.size).sum();
        let mut done = 0;
        for (index, package) in packages.iter().enumerate() {
            let label = format!("{} ({} of {})", package.name, index + 1, packages.len());
            let archive = self.downloads.join(package.file);
            self.download(
                package,
                &archive,
                &Step {
                    message: format!("Downloading {label}..."),
                    done,
                    total,
                    file: Some(&archive),
                },
            )?;
            done += package.size;
            self.unpack(
                package,
                &archive,
                &Step {
                    message: format!("Unpacking {label}..."),
                    done,
                    total,
                    file: None,
                },
            )?;
        }
        Ok(())
    }

    fn download(&self, package: &Package, archive: &Path, step: &Step<'_>) -> Result<(), Failure> {
        create_directory(&self.downloads)?;
        let size = fs::metadata(archive).map_or(0, |metadata| metadata.len());
        if size > package.size {
            discard(fs::remove_file(archive), archive)?;
        }
        self.proceed(step)?;
        if size != package.size {
            let target = archive.display().to_string();
            self.shell
                .run_attached(
                    "curl",
                    &[
                        "--fail",
                        "--location",
                        "--retry",
                        "3",
                        "--connect-timeout",
                        "30",
                        "--speed-limit",
                        "1024",
                        "--speed-time",
                        "60",
                        "--continue-at",
                        "-",
                        "--progress-bar",
                        "--output",
                        &target,
                        &package.url(),
                    ],
                )
                .map_err(|failure| {
                    Failure(format!(
                        "Could not download {}. Check your connection and free disk space, \
                         then run setup again to resume.\n{failure}",
                        package.name
                    ))
                })?;
        }
        self.verify(package, archive)
    }

    fn verify(&self, package: &Package, archive: &Path) -> Result<(), Failure> {
        let path = archive.display().to_string();
        let report = if self.mac {
            self.shell.run("shasum", &["-a", "1", &path])?
        } else {
            self.shell.run("sha1sum", &[&path])?
        };
        if report.split_whitespace().next() == Some(package.sha1) {
            return Ok(());
        }
        discard(fs::remove_file(archive), archive)?;
        Err(Failure(format!(
            "The download of {} is damaged (checksum mismatch) and was deleted. Run setup again.",
            package.name
        )))
    }

    fn unpack(&self, package: &Package, archive: &Path, step: &Step<'_>) -> Result<(), Failure> {
        self.proceed(step)?;
        let staging = self.sdk.join(".staging");
        discard(fs::remove_dir_all(&staging), &staging)?;
        create_directory(&staging)?;
        let source = archive.display().to_string();
        let target = staging.display().to_string();
        self.shell
            .run_attached("unzip", &["-q", "-o", &source, "-d", &target])
            .map_err(|failure| {
                Failure(format!(
                    "Could not unpack {}. Check your free disk space, then run setup again.\n{failure}",
                    package.name
                ))
            })?;
        let destination = self.sdk.join(package.component);
        let folder = destination.file_name().unwrap_or_default();
        let unpacked = staging.join(folder);
        if !unpacked.join(package.proof).is_file() {
            return Err(Failure(format!(
                "The archive of {} does not contain {}.",
                package.name, package.proof
            )));
        }
        create_directory(destination.parent().unwrap_or(self.sdk))?;
        discard(fs::remove_dir_all(&destination), &destination)?;
        fs::rename(&unpacked, &destination).map_err(|error| {
            Failure(format!(
                "Could not create {}: {error}",
                destination.display()
            ))
        })?;
        discard(fs::remove_dir_all(&staging), &staging)?;
        discard(fs::remove_file(archive), archive)
    }

    fn proceed(&self, step: &Step<'_>) -> Result<(), Failure> {
        if !self.frontend.cancelled() {
            self.frontend.progress(step);
        }
        if self.frontend.cancelled() {
            return Err(Failure("Setup was cancelled.".into()));
        }
        Ok(())
    }
}

fn create_directory(path: &Path) -> Result<(), Failure> {
    fs::create_dir_all(path)
        .map_err(|error| Failure(format!("Could not create {}: {error}", path.display())))
}

fn discard(removal: io::Result<()>, path: &Path) -> Result<(), Failure> {
    match removal {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Failure(format!(
            "Could not remove {}: {error}",
            path.display()
        ))),
        _ => Ok(()),
    }
}
