# Commands and tiers

```bash
featherdroid <command> [--engine redroid|emulator]
```

featherdroid has two engines. The default is `redroid` on Linux and `emulator` on macOS. Every command except `app` and `help` accepts `--engine`. The released version has the redroid engine only.

## Commands

| Command | What it does |
| --- | --- |
| `doctor` | Checks what the engine needs and prints how to fix problems: Docker, binder, and adb, or the emulator, adb, and the virtual device. Both report scrcpy and the machine |
| `setup` | redroid: loads `binder_linux` now and on every boot, with `sudo`, and prints each command before it runs them. emulator: downloads Android and creates the virtual device |
| `up` | Starts Android, waits for it to boot, and turns off animations. The emulator engine also disables apps that a game does not use |
| `screen` | Opens the screen with scrcpy. An emulator that has a window needs no scrcpy |
| `install <apk>` | Installs an APK file |
| `status` | Shows whether Android is not created, running, or stopped |
| `app` | macOS only: creates `~/Applications/Featherdroid.app`, which runs `up` |
| `down` | Shuts Android down and keeps the data |
| `help` | Shows the list of commands |

## Options of `up`

| Option | Meaning | Default |
| --- | --- | --- |
| `--tier test`, `lite`, `standard`, `full`, or `game` | Screen size, frame rate, and memory limit | redroid: chosen from your machine. emulator: `game` |
| `--memory <MB>` | Memory for Android, 1024 or more | from the tier |
| `--image <image>` | redroid only: the image to run | `redroid/redroid:12.0.0_64only-latest` |
| `--port <port>` | redroid only: ADB port on `127.0.0.1` | 5599 |
| `--headless` | emulator only: start without a window | off |

If Android is already running, `up` reuses it and ignores new values. To change an option, run `featherdroid down` first.

`up` waits 180 s at most for Android to boot.

## Tiers

| Tier | When it is used | Screen | FPS | Memory limit |
| --- | --- | --- | --- | --- |
| `test` | Only with `--tier test`, for automated tests | 270x480, 120 dpi | 15 | 2048 MB |
| `lite` | redroid: under 5500 MB of RAM, or 2 cores or fewer | 540x960, 240 dpi | 24 | 2048 MB |
| `standard` | redroid: under 12000 MB of RAM | 720x1280, 320 dpi | 30 | 3072 MB |
| `full` | redroid: everything else | 1080x1920, 420 dpi | 60 | none |
| `game` | The default of the emulator engine | 640x360, 120 dpi, landscape | 30 | 2048 MB |

The emulator engine gives Android 2 to 4 cores, which is the core count of the machine minus 2 within those limits. It gives the `full` tier 4096 MB.

With the `i915`, `xe`, `amdgpu`, and `virtio_gpu` drivers, both engines use hardware graphics on Linux. Other cards, including NVIDIA, render on the CPU. On macOS, the emulator always uses hardware graphics.

## Names on your machine

| What | Name |
| --- | --- |
| Docker container | `featherdroid` |
| Docker volume with your data | `featherdroid-data` |
| redroid ADB address | `127.0.0.1:5599`, or the port you gave |
| Emulator virtual device | `featherdroid` |
| Emulator ADB serial | `emulator-5580` |
| Emulator process id and logs | `~/.local/share/featherdroid/` |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command succeeded |
| 1 | The command failed, or `doctor` found an `[error]` |
| 2 | Unknown command or wrong arguments |
