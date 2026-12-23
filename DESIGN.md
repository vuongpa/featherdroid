# featherdroid: lightweight Android for low-end machines

A manager written in Rust with two engines. Everything that does not help the app on screen is turned off to leave more for performance.

## Engines

| Option | Needs virtualization | Cost | Host operating system |
| --- | --- | --- | --- |
| redroid (default on Linux) | No | Shares the kernel, no virtualization layer | Linux |
| Android Emulator (default on macOS) | Yes | An extra kernel and fixed RAM allocation | macOS, Linux |
| Cuttlefish on crosvm | Yes | Heaviest, aimed at CI | Linux |
| Own VMM on rust-vmm | Yes | Months of work for GPU, display and input | Linux |

redroid is a container, so it needs a Linux kernel. macOS uses the official emulator, which runs arm64 Android natively on Apple Silicon and ships images with Google Play.

## Shape

- `main` parses the arguments into a `Command`, then builds the chosen engine.
- `EngineKind` is `Redroid` or `Emulator`. The default comes from `Os::current`, the only place that looks at the target system.
- `Host` is the probed data: RAM, core count, GPU driver, binder, ashmem. Memory comes from `/proc/meminfo`, or `sysctl` where there is no `/proc`.
- `Tier` (`Test`, `Lite`, `Standard`, `Full`, `Game`) each has a `Profile` in a table. redroid derives its default tier from `Host`; the emulator engine defaults to `Game`.
- `Engine` is the running instance: start, stop, status, device, screen, post-boot tuning, diagnostics and wording.
- `Provision` is what the machine needs: default tier, requirement checks, summary and setup. `Backend` is both.
- `Device` talks to Android over adb: wait for boot, turn off animations, disable packages, install APKs, open the screen.
- The `Shell` trait wraps process execution so tests do not need Docker or the Android SDK.

## Emulator engine

- `AndroidSdk` finds the SDK and names its tools. The engine uses the SDK's `adb`, not the one on `PATH`.
- `Avd` rewrites the keys it owns in `config.ini` before each start and keeps the rest.
- `TrackedProcess` keeps the pid and log under `~/.local/share/featherdroid/`. A pid counts only if the process command names this virtual device and port.
- `down` asks the emulator to quit so that it can save a snapshot, then signals the process if it does not exit.

## Commands

`doctor`, `setup`, `up [--tier] [--image] [--port] [--headless]`, `screen`, `install <apk>`, `status`, `down`, `app`. All but `app` accept `--engine`.

## Constraints

- No dependencies beyond std.
- No device spoofing and no hiding of the emulator.
- The redroid ADB port binds to `127.0.0.1` only, because the container runs with `--privileged` and ADB gives root access.
- redroid data lives in the `featherdroid-data` Docker volume and emulator data in the `featherdroid` virtual device. `down` deletes neither.
