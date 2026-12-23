# featherdroid: lightweight Android for low-end machines

A manager written in Rust on top of [redroid](https://github.com/remote-android/redroid-doc) (Apache 2.0). The screen is shown with [scrcpy](https://github.com/Genymobile/scrcpy).

## Why redroid

| Option | Needs VT-x | Cost | Host operating system |
| --- | --- | --- | --- |
| redroid (chosen) | No | Shares the kernel, no virtualization layer | Linux |
| Android Emulator, Android-x86 on QEMU | Yes | An extra kernel and fixed RAM allocation | Linux, Windows, macOS |
| Cuttlefish on crosvm | Yes | Heaviest, aimed at CI | Linux |
| Own VMM on rust-vmm | Yes | Months of work for GPU, display and input | Linux |

redroid is a container, not a virtual machine. Windows and macOS need another `Engine`.

## Shape

- `main` parses the arguments into a `Command` enum.
- `Host` is the probed data: RAM, core count, GPU driver, binder, ashmem.
- `Tier` (`Test`, `Lite`, `Standard`, `Full`) each has a `Profile` in a table. The default tier is derived purely from `Host`; `Test` is only chosen by name.
- The `Engine` trait (start, stop, status, ADB serial, logs). The first implementation is `RedroidEngine`.
- `Device` talks to Android over adb: wait for boot, turn off animations, install APKs, open the screen.
- The `Shell` trait wraps process execution so tests do not need Docker.

## Commands

`doctor`, `setup`, `up [--tier] [--image] [--port]`, `screen`, `install <apk>`, `status`, `down`.

## Constraints

- No dependencies beyond std.
- The ADB port binds to `127.0.0.1` only, because the container runs with `--privileged` and ADB gives root access.
- Android data lives in the `featherdroid-data` Docker volume. `down` does not delete it.
