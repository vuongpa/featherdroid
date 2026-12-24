# <img src="assets/logo.svg" width="44" alt="" align="top"> featherdroid

Lightweight Android for low-end Linux machines and for automated tests on macOS. featherdroid is one small command that runs a [redroid](https://github.com/remote-android/redroid-doc) container and shows its screen with [scrcpy](https://github.com/Genymobile/scrcpy). On Linux the container runs directly, with no VT-x or hypervisor. On macOS it runs inside a small [Lima](https://lima-vm.io) virtual machine.

[Website](https://vuongpa.github.io/featherdroid/) · [Download](https://vuongpa.github.io/featherdroid/download.html) · [Documentation](docs/getting-started.md) · [Tiếng Việt](docs/vi/getting-started.md)

## Play a game on a Mac

Download [Featherdroid-macos-arm64.zip](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip), drag **Featherdroid** to **Applications**, and open it. It asks you to accept Google's licenses, downloads the Android Emulator and Android with Google Play (about 1.7 GB), and opens the game screen. No Java, Homebrew, or terminal.

The app is not notarized by Apple, so allow it once in **System Settings > Privacy & Security** with **Open Anyway**. The app has not been tried on a Mac yet. A game may refuse to run on an emulator, or penalise accounts that play on one, so check its rules first. The [macOS guide](docs/macos.md#playing-a-landscape-game) has the details.

## Install

On Linux x86_64 you need the `binder_linux` module, Docker, adb, and scrcpy. On Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in. On a Mac with Apple Silicon:

```bash
brew install lima android-platform-tools scrcpy
```

Then install the latest release, on either system:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

| Download | SHA-256 sum |
| --- | --- |
| [Featherdroid app, macOS, Apple Silicon](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip) | [sum](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip.sha256) |
| [Command line, Linux x86_64](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) | [sum](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) |
| [Command line, macOS, Apple Silicon](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz) | [sum](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz.sha256) |

Nobody has tried the macOS download with Android yet. The Mac measurements below come from a build from source. See [install by hand](docs/install.md#install-by-hand). There is no download for an Intel Mac. [Build from source](docs/install.md#build-from-source) there; nobody has run featherdroid on one.

## Run Android

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

`setup` prepares the machine once. On Linux it loads the kernel module with `sudo`. On macOS it creates the virtual machine and downloads Android. `up` boots Android, and `screen` opens it in a window. Then `featherdroid install app.apk` installs an app and `featherdroid down` shuts Android down and keeps your data.

For automated tests on a Mac, start with `featherdroid up --tier test`. It uses the least memory.

## Measured

### Linux

Ubuntu 24.04 virtual machine, 2 Xeon cores, 4 GB of RAM, SSD, no GPU, `lite` tier, 64-bit redroid Android 12:

| What | Result |
| --- | --- |
| First boot (image already pulled) | 13.7 s |
| Later boots | 7.1 s to 10.0 s |
| Container memory | 520 MiB to 1.02 GiB of a 2 GiB limit |
| scrcpy 1.25 | about 170 MB RSS |
| Static `featherdroid` binary | about 500 KB |

The image is a 646 MB download and takes 2.17 GB on disk. Older CPUs or hard disks are slower.

### macOS

Apple M4 (10 cores, 16 GB RAM), macOS 15.8.3, Lima 2.3.1, `test` tier, F-Droid open, built from source. Median of 5 runs, with the range. The last column is the Android Emulator (ATD API 31, headless) that featherdroid used before, measured in alternating runs:

| What | redroid in Lima | Android Emulator |
| --- | --- | --- |
| Memory footprint of the VM process (`top`) | 777 MB (776 to 778) | 2415 MB (2411 to 2795) |
| Helper processes, resident | 35 MB (32 to 74) | 20 MB (12 to 26) |
| Idle CPU, percent of one core | 1.6 (1.0 to 2.9) | 3.6 (3.2 to 4.2) |
| CPU seconds from start to 45 s after app launch | 16.4 (14.9 to 33.5) | 12.6 (12.1 to 27.5) |
| Cold `up`, wall time | 13.3 s (13.0 to 41.5) | 9.9 s (8.9 to 19.1) |
| Screen | 270x480, 120 dpi | 270x480, 120 dpi |

The redroid VM uses about a third of the memory and idles lower. It starts more slowly and spends more CPU while starting. The first `setup` took 203 s on a fast connection, and the VM took 4.9 GB of disk.

## Limits

- The default image is 64-bit only. APKs that ship only 32-bit libraries do not install.
- redroid has no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work there.
- On macOS, the CPU renders all graphics without `--game`.
- `monkey` does not start apps on redroid. Use `adb shell am start`.
- Windows is not supported.

## Security

The container runs with `--privileged`, which is close to giving it root on the machine that runs it. On macOS that machine is the virtual machine, which shares no folder with your Mac. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.

## Documentation

| English | Tiếng Việt |
| --- | --- |
| [Install](docs/install.md) | [Cài đặt](docs/vi/install.md) |
| [Getting started](docs/getting-started.md) | [Bắt đầu](docs/vi/getting-started.md) |
| [Commands and tiers](docs/commands.md) | [Lệnh và cấu hình](docs/vi/commands.md) |
| [macOS](docs/macos.md) | [macOS](docs/vi/macos.md) |
| [Troubleshooting](docs/troubleshooting.md) | [Xử lý sự cố](docs/vi/troubleshooting.md) |

Contributors: [design](DESIGN.md).

## License and credits

[Apache-2.0](LICENSE). The logo is composed from [Noto Emoji](https://github.com/googlefonts/noto-emoji) artwork, [Apache-2.0](assets/noto-emoji/LICENSE). [redroid](https://github.com/remote-android/redroid-doc) runs Android in a container, [Lima](https://lima-vm.io) runs the virtual machine on macOS, and [scrcpy](https://github.com/Genymobile/scrcpy) shows and controls the screen.
