# Commands and tiers

```bash
featherdroid <command>
```

These commands are in the released version. The [experimental macOS branch](macos.md) has more of them.

## Commands

| Command | What it does |
| --- | --- |
| `doctor` | Checks Docker, binder, adb, scrcpy, and the machine, and prints how to fix problems |
| `setup` | Loads `binder_linux` now and on every boot. It uses `sudo` and prints each command before it runs them |
| `up` | Starts Android, waits for it to boot, and turns off animations |
| `screen` | Opens the screen with scrcpy |
| `install <apk>` | Installs an APK file |
| `status` | Shows whether Android is not created, running, or stopped |
| `down` | Removes the container and keeps the data |
| `help` | Shows the list of commands |

## Options of `up`

| Option | Meaning | Default |
| --- | --- | --- |
| `--tier test`, `lite`, `standard`, or `full` | Screen size, frame rate, and memory limit | chosen from your machine |
| `--image <image>` | redroid image to run | `redroid/redroid:12.0.0_64only-latest` |
| `--port <port>` | ADB port on `127.0.0.1` | 5599 |

If Android is already running, `up` reuses it and ignores new values. To change an option, run `featherdroid down` first.

`up` waits 180 s at most for Android to boot.

## Tiers

| Tier | When it is used | Screen | FPS | Memory limit |
| --- | --- | --- | --- | --- |
| `test` | Only with `--tier test`, for automated tests | 270x480, 120 dpi | 15 | 2048 MB |
| `lite` | Under 5500 MB of RAM, or 2 cores or fewer | 540x960, 240 dpi | 24 | 2048 MB |
| `standard` | Under 12000 MB of RAM | 720x1280, 320 dpi | 30 | 3072 MB |
| `full` | Everything else | 1080x1920, 420 dpi | 60 | none |

Hardware graphics are used with the `i915`, `xe`, `amdgpu`, and `virtio_gpu` drivers. Other cards, including NVIDIA, render on the CPU.

## Names on your machine

| What | Name |
| --- | --- |
| Docker container | `featherdroid` |
| Docker volume with your data | `featherdroid-data` |
| ADB address | `127.0.0.1:5599`, or the port you gave |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The command succeeded |
| 1 | The command failed, or `doctor` found an `[error]` |
| 2 | Unknown command or wrong arguments |
