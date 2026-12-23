# featherdroid

Lightweight Android for low-end Linux machines and for automated tests on macOS.

`featherdroid` is a manager written in Rust on top of [redroid](https://github.com/remote-android/redroid-doc) and [scrcpy](https://github.com/Genymobile/scrcpy). On Linux it runs one redroid container, with no VT-x or hypervisor. On macOS it runs the same container inside a small [Lima](https://lima-vm.io) virtual machine.

## Platforms

Linux and macOS. Windows is not supported. The sections from Requirements to Measurements describe Linux; see [macOS](#macos) for the differences.

## Requirements

- Linux x86_64 with the `binder_linux` module
- Docker
- adb
- scrcpy 1.25 or newer
- A Rust toolchain to install

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in so the `docker` group takes effect.

## Install

```bash
cargo install --git https://github.com/vuongpa/featherdroid
```

To build a static binary instead, run this from a clone:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
install -Dm755 target/x86_64-unknown-linux-musl/release/featherdroid ~/.local/bin/featherdroid
```

## Usage

```bash
featherdroid setup
featherdroid doctor
featherdroid up
featherdroid screen
featherdroid install app.apk
featherdroid down
```

| Command | What it does |
| --- | --- |
| `doctor` | Checks Docker, binder, adb, scrcpy and the machine, and prints how to fix problems |
| `setup` | Loads `binder_linux` now and on every boot (uses sudo and prints each command before running it) |
| `up` | Starts Android, waits for it to boot, turns off animations |
| `up --tier test\|lite\|standard\|full` | Picks a tier yourself |
| `up --image <image>` | Uses another redroid image (default `redroid/redroid:12.0.0_64only-latest`) |
| `up --port <port>` | ADB port on `127.0.0.1` (default 5599) |
| `screen` | Opens the screen with scrcpy |
| `install <apk>` | Installs an APK |
| `status` | Shows whether Android is not created, running or stopped |
| `down` | Removes the container and keeps the data in the `featherdroid-data` volume |

If Android is already running, `up` reuses that container. To change `--tier`, `--image` or `--port`, run `featherdroid down` first.

## Tiers

| Tier | When it is used | Screen | FPS | Memory limit |
| --- | --- | --- | --- | --- |
| test | only with `--tier test`, for automated tests | 270x480, 120 dpi | 15 | 2048 MB |
| lite | under 5500 MB of RAM, or 2 cores or fewer | 540x960, 240 dpi | 24 | 2048 MB |
| standard | under 12000 MB of RAM | 720x1280, 320 dpi | 30 | 3072 MB |
| full | everything else | 1080x1920, 420 dpi | 60 | none |

Hardware graphics are used only with the `i915`, `xe`, `amdgpu` and `virtio_gpu` drivers. Other cards, including NVIDIA, render on the CPU.

## Measurements

Ubuntu 24.04 virtual machine, 2 Xeon cores, 4 GB of RAM, SSD, no GPU, `lite` tier, 64-bit redroid Android 12:

| What | Result |
| --- | --- |
| First boot (image already pulled) | 13.7 s |
| Later boots | 7.1 s to 10.0 s |
| Container memory | 520 MiB to 1.02 GiB of a 2 GiB limit |
| scrcpy 1.25 | about 170 MB RSS |
| Static `featherdroid` binary | about 500 KB |

The image is a 646 MB download and takes 2.17 GB on disk. Older CPUs or hard disks will be slower than these numbers.

## macOS

```bash
brew install lima android-platform-tools scrcpy
cargo install --git https://github.com/vuongpa/featherdroid

featherdroid setup
featherdroid up --tier test
featherdroid install app.apk
adb -s 127.0.0.1:5599 shell am start -n <package>/<activity>
featherdroid down
```

`setup` creates a Lima VM named `featherdroid` (Ubuntu 24.04, no host folders shared), installs Docker, loads `binder_linux`, adds compressed swap and pulls the redroid image. Commands, `--port` and `--image` work as on Linux. `down` stops the VM, which frees its memory, and keeps the Android data on the VM disk.

| Tier | VM memory | VM CPUs |
| --- | --- | --- |
| test | 768 MiB | 1 |
| lite | 1.5 GiB | up to 4 |
| standard | 3 GiB | up to 4 |
| full | 4 GiB | up to 4 |

Without `--tier`, a Mac with 12 GB of RAM or more gets `full`. For tests, pass `--tier test`. If an app is killed for lack of memory there, use `--tier lite`. Only the resources above change when the tier changes, after `down`.

To save memory, `up` disables system apps that tests rarely need, among them Bluetooth, telephony, printing, calendar, contacts, clock, camera, gallery, music and backup. They stay disabled in that data volume. Turn one back on with `adb -s 127.0.0.1:5599 shell pm enable <package>`.

Graphics are rendered on the CPU. `monkey` does not start apps on redroid, so use `am start`.

Measured on an Apple M4 (10 cores, 16 GB RAM), macOS 15.8.3, Lima 2.3.1, `test` tier, F-Droid open. Median of 5 runs, with the range. The last column is the Android Emulator (ATD API 31, headless) that featherdroid used before, measured in alternating runs:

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

- The default image is 64-bit only. APKs that ship only 32-bit libraries will not install.
- There is no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work.
- To delete the Android data for good: `featherdroid down && docker volume rm featherdroid-data` on Linux, `featherdroid down && limactl delete featherdroid` on macOS.

## Security

The container runs with `--privileged`, which is close to giving it root on your machine. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.

## License

[Apache-2.0](LICENSE)

## Credits

- [redroid](https://github.com/remote-android/redroid-doc) runs Android in a container.
- [scrcpy](https://github.com/Genymobile/scrcpy) shows and controls the screen.
