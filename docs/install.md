# Install featherdroid

This page installs featherdroid on Linux x86_64. A Mac needs the [experimental macOS path](macos.md). Windows is not supported.

This is the documentation of the `macos` branch. The releases are built from `main` and hold the redroid engine only. [Build from source](#build-from-source) to get the emulator engine.

## Requirements

- A Linux x86_64 kernel with the `binder_linux` module
- Docker
- adb
- scrcpy 1.25 or newer, to see the screen

On Ubuntu, install the three programs and add yourself to the `docker` group:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in so that the group takes effect. A member of the `docker` group can get root access on the machine.

## Install the latest release

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

The [install script](../scripts/install.sh) downloads the latest release, checks its SHA-256 sum, and copies the program to `~/.local/bin/featherdroid`. It does not use `sudo`. If it asks you to, add `~/.local/bin` to your `PATH`.

## Install by hand

Run these commands in an empty directory:

```bash
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

The archive holds a static binary and the license.

## Build from source

You need Rust 1.85 or newer.

```bash
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
```

To build a static binary like the released one, run these commands in a clone of the `macos` branch:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
install -Dm755 target/x86_64-unknown-linux-musl/release/featherdroid ~/.local/bin/featherdroid
```

## Uninstall

The second command deletes your Android apps and data for good.

```bash
featherdroid down
docker volume rm featherdroid-data
docker rmi redroid/redroid:12.0.0_64only-latest
sudo rm -f /etc/modules-load.d/featherdroid.conf /etc/modprobe.d/featherdroid.conf
rm ~/.local/bin/featherdroid
```

Next: [start Android for the first time](getting-started.md).
