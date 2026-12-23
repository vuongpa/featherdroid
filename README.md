# featherdroid

Lightweight Android for low-end Linux machines, and a light way to play a landscape mobile game on a Mac.

`featherdroid` is a manager written in Rust with two engines:

| Engine | Default on | What runs Android | Screen |
| --- | --- | --- | --- |
| `redroid` | Linux | A [redroid](https://github.com/remote-android/redroid-doc) container, no VT-x and no hypervisor | [scrcpy](https://github.com/Genymobile/scrcpy) |
| `emulator` | macOS | The official Android Emulator from the Android SDK | The emulator window, or scrcpy with `up --headless` |

Pick the other one with `--engine redroid` or `--engine emulator`. Windows is not supported.

## macOS

**The macOS path has not been tested on real Mac hardware yet.** It is covered by unit tests with fake tools and it type-checks for Apple Silicon. Expect rough edges and please report them.

Install [Homebrew](https://brew.sh) and [Rust](https://rustup.rs), then:

```bash
brew install --cask android-commandlinetools temurin
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
featherdroid setup
featherdroid up
featherdroid app
```

- `setup` downloads the emulator and an Android 11 image with Google Play (several GB) and creates the `featherdroid` virtual device. Accept the licenses when asked.
- `up` starts a 960x540 landscape screen, 60 fps, 3072 MB of RAM and 2 to 4 cores, with no audio, camera, GPS or sensors. It turns off animations and disables bundled apps you do not need (YouTube, Maps, Photos, Gmail and similar). Play Store, Play services, Chrome, the keyboard and the launcher stay.
- `app` creates `~/Applications/Featherdroid.app`, which runs `up` when you open it. Its output goes to `~/.local/share/featherdroid/launcher.log`. Run `app` again if you move the `featherdroid` binary. The app does not see variables from your shell, such as `ANDROID_HOME`.
- `down` saves a snapshot, so the next `up` starts faster.

`featherdroid` looks for the Android SDK in `$ANDROID_HOME`, then `/opt/homebrew/share/android-commandlinetools`, `~/Library/Android/sdk` and `~/Android/Sdk`.

### Installing a game

1. Run `featherdroid up` and wait for the emulator window.
2. Open **Play Store** in the window and sign in with a Google account.
3. Search for the game, for example Summoners War, and tap **Install**.
4. Open it from the app drawer. A mouse click is a tap.

Games may refuse to run on an emulator, or restrict or penalise accounts that play on one. Check the rules of your game first. `featherdroid` does not hide the emulator and does not spoof the device.

## Linux

### Requirements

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

### Install

```bash
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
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
| `doctor` | Checks what the engine needs (Docker, binder, adb, or the SDK and virtual device) and prints how to fix problems |
| `setup` | redroid: loads `binder_linux` now and on every boot (uses sudo and prints each command before running it). emulator: downloads Android and creates the virtual device |
| `up` | Starts Android, waits for it to boot, turns off animations |
| `up --tier test\|lite\|standard\|full\|game` | Picks a tier yourself |
| `up --image <image>` | redroid only: uses another image (default `redroid/redroid:12.0.0_64only-latest`) |
| `up --port <port>` | redroid only: ADB port on `127.0.0.1` (default 5599) |
| `up --headless` | emulator only: starts without a window |
| `screen` | Opens the screen with scrcpy |
| `install <apk>` | Installs an APK |
| `status` | Shows whether Android is not created, running or stopped |
| `app` | macOS only: creates the app in `~/Applications` |
| `down` | Shuts Android down and keeps its data |

If Android is already running, `up` reuses it. To change `--tier`, `--image`, `--port` or `--headless`, run `featherdroid down` first.

The emulator engine also runs on Linux with `--engine emulator`. It uses the emulator ADB port `emulator-5580`.

## Tiers

| Tier | When it is used | Screen | FPS | Memory limit |
| --- | --- | --- | --- | --- |
| test | only with `--tier test`, for automated tests | 270x480, 120 dpi | 15 | 2048 MB |
| lite | under 5500 MB of RAM, or 2 cores or fewer | 540x960, 240 dpi | 24 | 2048 MB |
| standard | under 12000 MB of RAM | 720x1280, 320 dpi | 30 | 3072 MB |
| full | everything else | 1080x1920, 420 dpi | 60 | none |
| game | default for the emulator engine | 960x540 landscape, 160 dpi | 60 | 3072 MB |

The emulator engine gives Android between 2 and 4 cores (host cores minus 2), and 4096 MB for the `full` tier. On Linux it uses host graphics only with the drivers below; on macOS it always does.

Hardware graphics are used only with the `i915`, `xe`, `amdgpu` and `virtio_gpu` drivers. Other cards, including NVIDIA, render on the CPU.

## Measurements

These are redroid numbers. The emulator engine has not been measured.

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

- The default redroid image is 64-bit only. APKs that ship only 32-bit libraries will not install.
- redroid has no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work.
- To delete the redroid data for good: `featherdroid down && docker volume rm featherdroid-data`.
- To delete the emulator data for good: `featherdroid down --engine emulator`, then `avdmanager delete avd --name featherdroid`.

## Security

The redroid container runs with `--privileged`, which is close to giving it root on your machine. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.

## License

[Apache-2.0](LICENSE)

## Credits

- [redroid](https://github.com/remote-android/redroid-doc) runs Android in a container.
- The [Android Emulator](https://developer.android.com/studio/run/emulator) runs Android on macOS.
- [scrcpy](https://github.com/Genymobile/scrcpy) shows and controls the screen.
