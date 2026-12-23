# featherdroid: lightweight Android for low-end machines

A manager written in Rust on top of [redroid](https://github.com/remote-android/redroid-doc) (Apache 2.0). The screen is shown with [scrcpy](https://github.com/Genymobile/scrcpy).

## Why redroid

| Option | Needs VT-x | Cost | Host operating system |
| --- | --- | --- | --- |
| redroid (chosen) | No | Shares the kernel, no virtualization layer | Linux |
| Android Emulator, Android-x86 on QEMU | Yes | An extra kernel and fixed RAM allocation | Linux, Windows, macOS |
| Cuttlefish on crosvm | Yes | Heaviest, aimed at CI | Linux |
| Own VMM on rust-vmm | Yes | Months of work for GPU, display and input | Linux |

redroid is a container, not a virtual machine. macOS has no Linux kernel to share, so it uses the Android Emulator. Windows needs another `Engine`.

## Shape

- `main` is the only place that looks at the operating system. It picks an `Engine` and a `Provision`.
- `Engine` is the life of one Android instance: start, stop, status, ADB serial, boot diagnostics, boot properties and platform wording.
- `Provision` is the machine around it: host facts, `doctor` checks and `setup`.
- `redroid/` holds the container engine, the kernel probes (GPU, binder, ashmem) and the binder setup.
- `emulator/` holds the SDK locations, the AVD files, the process lookup, the emulator engine and its setup.
- `Host` is the shared probed data: RAM and core count.
- `Tier` (`Test`, `Lite`, `Standard`, `Full`) each has a `Profile` in a table. The default tier is derived purely from `Host`; `Test` is only chosen by name.
- `Device` talks to Android over adb. It runs `adb connect` only for `host:port` serials.
- The `Shell` trait wraps process execution so tests do not need Docker or an emulator.

## Emulator choices

- `android-31;aosp_atd`: Android 12 like the redroid image. It cold boots in about 8 s. The API 30 ATD image took 44 s because it waited for the 30 s window manager boot timeout.
- ATD images set `debug.hwui.drawing_enabled=0`, so `up` sets it to 1.
- No snapshots: every boot is cold, so tests start from the same state.
- The process table is the only record of a running emulator. Nothing is cached on disk.
- `down` sends `reboot -p` until Android accepts it, then falls back to `kill`.

## Commands

`doctor`, `setup`, `up [--tier] [--image] [--port]`, `screen`, `install <apk>`, `status`, `down`.

## Constraints

- No dependencies beyond std.
- The redroid ADB port binds to `127.0.0.1` only, because the container runs with `--privileged` and ADB gives root access.
- Android data lives in the `featherdroid-data` Docker volume or the `featherdroid` AVD. `down` does not delete it.
