# <img src="assets/logo.svg" width="44" alt="" align="top"> featherdroid

Android on a Linux machine that is too weak for the Android Emulator, or that has no virtualization. featherdroid is one small command that runs a [redroid](https://github.com/remote-android/redroid-doc) container and shows its screen with [scrcpy](https://github.com/Genymobile/scrcpy). Use it to run and test Android apps.

[Website](https://vuongpa.github.io/featherdroid/) · [Download](https://vuongpa.github.io/featherdroid/download.html) · [Documentation](docs/getting-started.md) · [Tiếng Việt](docs/vi/getting-started.md)

## Install

You need Linux x86_64 with the `binder_linux` module, plus Docker, adb, and scrcpy. On Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in, then install the latest release:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

You can also download [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) and its [SHA-256 sum](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) and [install by hand](docs/install.md#install-by-hand).

## Run Android

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

`setup` loads the kernel module with `sudo`, once per machine. `up` boots Android. `screen` opens it in a window. Then `featherdroid install app.apk` installs an app and `featherdroid down` shuts Android down and keeps your data.

## Measured

Ubuntu 24.04 virtual machine, 2 Xeon cores, 4 GB of RAM, SSD, no GPU, `lite` tier, 64-bit redroid Android 12:

| What | Result |
| --- | --- |
| First boot (image already pulled) | 13.7 s |
| Later boots | 7.1 s to 10.0 s |
| Container memory | 520 MiB to 1.02 GiB of a 2 GiB limit |
| scrcpy 1.25 | about 170 MB RSS |
| `featherdroid` binary | about 500 KB |

The redroid image is a 646 MB download and takes 2.17 GB on disk. Older CPUs or hard disks are slower.

## Limits

- The default image is 64-bit only. APKs that ship only 32-bit libraries do not install.
- There is no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work.
- The release is for Linux x86_64. Windows is not supported.

## Security

The container runs with `--privileged`, which is close to giving it root on your machine. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.

## macOS (experimental)

The [`macos` branch](https://github.com/vuongpa/featherdroid/tree/macos) drives the official Android Emulator to play a landscape game on a Mac. **It has never run on a real Mac**, and no release includes it.

```bash
brew install --cask android-commandlinetools temurin
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
```

Read [the macOS guide](docs/macos.md) before you start.

## Documentation

| English | Tiếng Việt |
| --- | --- |
| [Install](docs/install.md) | [Cài đặt](docs/vi/install.md) |
| [Getting started](docs/getting-started.md) | [Bắt đầu](docs/vi/getting-started.md) |
| [Commands and tiers](docs/commands.md) | [Lệnh và cấu hình](docs/vi/commands.md) |
| [macOS (experimental)](docs/macos.md) | [macOS (thử nghiệm)](docs/vi/macos.md) |
| [Troubleshooting](docs/troubleshooting.md) | [Xử lý sự cố](docs/vi/troubleshooting.md) |

Contributors: [design](DESIGN.md).

## License and credits

[Apache-2.0](LICENSE). The logo is composed from [Noto Emoji](https://github.com/googlefonts/noto-emoji) artwork, [Apache-2.0](assets/noto-emoji/LICENSE).
