# <img src="assets/logo.svg" width="44" alt="" align="top"> featherdroid

Android on a Linux machine that is too weak for the Android Emulator, and a light way to play a landscape mobile game on a Mac. featherdroid is one small command with two engines.

| Engine | Default on | What runs Android | Screen |
| --- | --- | --- | --- |
| `redroid` | Linux | A [redroid](https://github.com/remote-android/redroid-doc) container, no VT-x and no hypervisor | [scrcpy](https://github.com/Genymobile/scrcpy) |
| `emulator` | macOS | The official Android Emulator from the Android SDK | The emulator window, or scrcpy with `up --headless` |

**This is the `macos` branch.** The macOS path is experimental and **has never run on a real Mac**. The releases are built from `main` and hold the redroid engine only. Windows is not supported.

[Website](https://vuongpa.github.io/featherdroid/) · [Download](https://vuongpa.github.io/featherdroid/download.html) · [Documentation](docs/getting-started.md) · [Tiếng Việt](docs/vi/getting-started.md)

## macOS

Install [Homebrew](https://brew.sh) and [Rust](https://rustup.rs), then:

```bash
brew install --cask android-commandlinetools temurin
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
featherdroid setup
featherdroid up
featherdroid app
```

`setup` downloads the emulator and an Android 11 image with Google Play, several GB. `up` starts a 640x360 landscape screen. `app` creates `~/Applications/Featherdroid.app`, which runs `up` when you open it. On an Intel Mac, set `ANDROID_HOME` first. Read [the macOS guide](docs/macos.md), which also covers installing a game. Games may refuse to run on an emulator, or penalise accounts that play on one.

## Linux

You need Linux x86_64 with the `binder_linux` module, plus Docker, adb, and scrcpy. On Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in. Then install the latest release, which has the redroid engine:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

You can also download [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) and its [SHA-256 sum](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256), or [build this branch](docs/install.md#build-from-source).

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

`setup` loads the kernel module with `sudo`, once per machine. `up` boots Android. `screen` opens it in a window. Then `featherdroid install app.apk` installs an app and `featherdroid down` shuts Android down and keeps your data.

## Measured

redroid engine: Ubuntu 24.04 virtual machine, 2 Xeon cores, 4 GB of RAM, SSD, no GPU, `lite` tier, 64-bit redroid Android 12.

| What | Result |
| --- | --- |
| First boot (image already pulled) | 13.7 s |
| Later boots | 7.1 s to 10.0 s |
| Container memory | 520 MiB to 1.02 GiB of a 2 GiB limit |
| scrcpy 1.25 | about 170 MB RSS |
| Static `featherdroid` binary | about 500 KB |

The redroid image is a 646 MB download and takes 2.17 GB on disk. Older CPUs or hard disks are slower.

Emulator engine, `game` tier: Linux host with 36 threads, Android 11 x86_64 image, headless, software rendering. Each value is the mean of two runs, taken four minutes after a cold boot. It has not been measured on a Mac.

| What | 960x540, 60 fps, 3072 MB | 640x360, 30 fps, 2048 MB (current) |
| --- | --- | --- |
| Cold boot | 49 s | 40 s |
| Host memory used by the emulator | 4.4 GB | 3.1 GB |
| Host CPU while scrolling | 4.3 cores | 1.5 cores |
| Memory free inside Android | 2.0 GB of 2.9 GB | 1.1 GB of 1.9 GB |

The next boot from the saved snapshot took 5 s. Disabling more apps did not change memory or CPU by more than the spread between runs.

## Limits

- The default redroid image is 64-bit only. APKs that ship only 32-bit libraries do not install.
- redroid has no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work.
- featherdroid does not hide the emulator and does not spoof the device.

## Security

The redroid container runs with `--privileged`, which is close to giving it root on your machine. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.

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

[Apache-2.0](LICENSE). The logo is composed from [Noto Emoji](https://github.com/googlefonts/noto-emoji) artwork, [Apache-2.0](assets/noto-emoji/LICENSE). Android runs in [redroid](https://github.com/remote-android/redroid-doc) or the [Android Emulator](https://developer.android.com/studio/run/emulator), and [scrcpy](https://github.com/Genymobile/scrcpy) shows the screen.
