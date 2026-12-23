# featherdroid

Lightweight Android for low-end Linux machines. No VT-x, no hypervisor.

`featherdroid` is a manager written in Rust on top of [redroid](https://github.com/remote-android/redroid-doc) and [scrcpy](https://github.com/Genymobile/scrcpy). It runs one redroid container and shows its screen with scrcpy.

## Platforms

Only Linux can run Android today. The code compiles for macOS so you can work on it there, but running Android needs a Linux kernel with `binder_linux`. Windows and macOS are not supported yet.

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

## Limits

- The default image is 64-bit only. APKs that ship only 32-bit libraries will not install.
- There is no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work.
- To delete the Android data for good: `featherdroid down && docker volume rm featherdroid-data`.

## Security

The container runs with `--privileged`, which is close to giving it root on your machine. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.

## License

[Apache-2.0](LICENSE)

## Credits

- [redroid](https://github.com/remote-android/redroid-doc) runs Android in a container.
- [scrcpy](https://github.com/Genymobile/scrcpy) shows and controls the screen.
