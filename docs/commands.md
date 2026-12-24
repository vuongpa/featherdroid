# Commands and tiers

```bash
featherdroid <command>
```

The commands are the same on Linux and macOS.

## Commands

| Command | What it does |
| --- | --- |
| `doctor` | Checks what featherdroid needs and prints how to fix problems. Linux: Docker, binder, adb, scrcpy, and the machine. macOS: Lima, adb, the virtual machine, scrcpy, and the machine |
| `setup` | Linux: loads `binder_linux` now and on every boot, with `sudo`, and prints each command before it runs them. macOS: creates the virtual machine and downloads Android |
| `up` | Starts Android, waits for it to boot, and turns off animations. On macOS it also disables system apps that tests rarely need |
| `screen` | Opens the screen with scrcpy |
| `install <apk>` | Installs an APK file |
| `status` | Shows whether Android is not created, running, or stopped |
| `down` | Removes the container and keeps the data. On macOS it also stops the virtual machine |
| `help` | Shows the list of commands |

Add `--game` to `doctor`, `setup`, `up`, `screen`, `install`, `status` or `down` to use the Android Emulator. See [playing a landscape game](macos.md#playing-a-landscape-game). With `--game`, `up` takes only `--memory <MB>` (1024 or more, 2048 by default), and the ADB serial is `emulator-5580`. `setup --game` asks you to accept Google's licenses and downloads the emulator and Android from Google. It downloads nothing if `ANDROID_HOME`, Homebrew, or Android Studio already has them.

## Options of `up`

| Option | Meaning | Default |
| --- | --- | --- |
| `--tier test`, `lite`, `standard`, or `full` | Screen size, frame rate, and memory | chosen from your machine |
| `--image <image>` | redroid image to run | `redroid/redroid:12.0.0_64only-latest` |
| `--port <port>` | ADB port on `127.0.0.1` | 5599 |

If Android is already running, `up` reuses it and ignores new values. To change an option, run `featherdroid down` first.

`up` waits 180 s at most for Android to boot.

## Tiers

| Tier | When it is used | Screen | FPS | Container memory limit |
| --- | --- | --- | --- | --- |
| `test` | Only with `--tier test`, for automated tests | 270x480, 120 dpi | 15 | 2048 MB |
| `lite` | Under 5500 MB of RAM, or 2 cores or fewer | 540x960, 240 dpi | 24 | 2048 MB |
| `standard` | Under 12000 MB of RAM | 720x1280, 320 dpi | 30 | 3072 MB |
| `full` | Everything else | 1080x1920, 420 dpi | 60 | none |

On macOS, the tier also sets the size of the virtual machine, which is what limits Android there:

| Tier | VM memory | VM CPUs |
| --- | --- | --- |
| `test` | 768 MiB | 1 |
| `lite` | 1 GiB | up to 4 |
| `standard` | 3 GiB | up to 4 |
| `full` | 4 GiB | up to 4 |

A Mac with 12 GB of RAM or more gets `full` when you do not pass `--tier`.

On Linux, hardware graphics are used with the `i915`, `xe`, `amdgpu`, and `virtio_gpu` drivers. Other cards, including NVIDIA, render on the CPU. On macOS, the CPU renders all graphics.

## Names on your machine

| What | Name |
| --- | --- |
| Docker container | `featherdroid` |
| Docker volume with your data | `featherdroid-data` |
| Virtual machine, macOS only | `featherdroid` |
| ADB address | `127.0.0.1:5599`, or the port you gave |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command succeeded |
| 1 | The command failed, or `doctor` found an `[error]` |
| 2 | Unknown command or wrong arguments |
