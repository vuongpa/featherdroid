# Install featherdroid

featherdroid runs on Linux x86_64 and on macOS. Windows is not supported.

To play a game on a Mac with Apple Silicon you need nothing on this page. Download [the app](macos.md#playing-a-landscape-game).

## Requirements

On Linux:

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

On a Mac with Apple Silicon, install Lima, adb, and scrcpy with [Homebrew](https://brew.sh):

```bash
brew install lima android-platform-tools scrcpy
```

## Install the latest release

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

The [install script](../scripts/install.sh) picks the file for your system, checks its SHA-256 sum, and copies the program to `~/.local/bin/featherdroid`. It does not use `sudo`. If it asks you to, add `~/.local/bin` to your `PATH`.

There is no release for an Intel Mac. [Build from source](#build-from-source) there.

## Install by hand

On Linux, run these commands in an empty directory:

```bash
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

On a Mac with Apple Silicon:

```bash
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz
curl -fLO https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz.sha256
shasum -a 256 -c featherdroid-macos-arm64.tar.gz.sha256
tar -xzf featherdroid-macos-arm64.tar.gz
mkdir -p ~/.local/bin
install -m755 featherdroid ~/.local/bin/featherdroid
```

Each archive holds the program and the license. Nobody has tried the macOS download with Android yet. The macOS program is not signed by an Apple developer. If macOS blocks a copy that you downloaded with a browser, run `xattr -d com.apple.quarantine featherdroid` before you install it.

## Build from source

You need Rust 1.85 or newer. This works on Linux and on macOS:

```bash
cargo install --git https://github.com/vuongpa/featherdroid
```

To build the static Linux binary that the releases ship, run these commands in a clone:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
install -Dm755 target/x86_64-unknown-linux-musl/release/featherdroid ~/.local/bin/featherdroid
```

To build Featherdroid.app and the command line archive for macOS, run this in a clone. The files land in `dist/`. On Linux x86_64 it cross-compiles and needs [Zig](https://ziglang.org) and [rcodesign](https://github.com/indygreg/apple-platform-rs).

```bash
rustup target add aarch64-apple-darwin
sh scripts/package.sh macos
```

## Uninstall

These commands delete your Android apps and data for good.

On Linux:

```bash
featherdroid down
docker volume rm featherdroid-data
docker rmi redroid/redroid:12.0.0_64only-latest
sudo rm -f /etc/modules-load.d/featherdroid.conf /etc/modprobe.d/featherdroid.conf
rm ~/.local/bin/featherdroid
```

On macOS:

```bash
featherdroid down
limactl delete featherdroid
rm ~/.local/bin/featherdroid
```

Next: [start Android for the first time](getting-started.md).
