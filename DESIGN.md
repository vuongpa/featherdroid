# featherdroid: lightweight Android for low-end machines

A manager written in Rust on top of [redroid](https://github.com/remote-android/redroid-doc) (Apache 2.0). The screen is shown with [scrcpy](https://github.com/Genymobile/scrcpy).

## Why redroid

| Option | Needs VT-x | Cost | Host operating system |
| --- | --- | --- | --- |
| redroid (chosen) | No | Shares the kernel, no virtualization layer | Linux |
| Android Emulator, Android-x86 on QEMU | Yes | An extra kernel and fixed RAM allocation | Linux, Windows, macOS |
| Cuttlefish on crosvm | Yes | Heaviest, aimed at CI | Linux |
| Own VMM on rust-vmm | Yes | Months of work for GPU, display and input | Linux |

redroid is a container, not a virtual machine. macOS has no Linux kernel to share, so featherdroid runs the container inside a small Lima VM. The Android Emulator was tried first and used 2.4 GB against 0.8 GB. It gives an API 31 guest at least 2 GB unless forced with `-qemu -m`, and forced down to 768 MiB it still used 1.4 GB. Windows needs another `Engine`.

## Shape

- `main` is the only place that looks at the operating system. It picks an `Engine` and a `Provision`.
- `Engine` is the life of one Android instance: start, stop, status, ADB serial, boot diagnostics, boot commands and platform wording.
- `Provision` is the machine around it: host facts, `doctor` checks and `setup`.
- `redroid/` holds the container engine, the kernel probes (GPU, binder, ashmem) and the binder setup.
- `vm/` holds the macOS engine: the Lima VM, a `Shell` that runs commands inside it, and the list of apps to disable. It reuses the redroid engine unchanged.
- `Host` is the shared probed data: RAM and core count.
- `Tier` (`Test`, `Lite`, `Standard`, `Full`) each has a `Profile` in a table. The default tier is derived purely from `Host`; `Test` is only chosen by name.
- `Device` talks to Android over adb.
- The `Shell` trait wraps process execution so tests do not need Docker or a VM.

## Keeping the VM small

- 768 MiB and 1 CPU for the `test` tier. At 640 MiB the app did not stay up.
- 1 GiB of zstd zram swap with `vm.swappiness=100`.
- `DefaultTasksMax=infinity`. systemd caps a container at 15% of the kernel thread limit, which is 722 threads in a 768 MiB VM, and Android crash-looped on it.
- Unused system apps are disabled once per data volume.
- `lite` gets 1 GiB, a third less than 1.5 GiB, at the cost of about 450 MB in swap under a React Native app.
- Unused Ubuntu services are disabled, which freed about 55 MB. That includes automatic updates, so the VM is patched only when it is recreated.
- Tried and dropped: `ro.config.low_ram=true` (16 low-memory kills against 0 to 2), disabling SystemUI (boot went from about 3 s to 32 s).

## Game screen

`--game` selects `emulator/`: the Android Emulator with a Google Play image. It is a separate `Engine` and `Provision`, not a redroid variant, because it needs hardware graphics and Google Play. `SdkShell` points `adb` at the SDK copy, so the app works without a shell `PATH`. The default profile is 640x360, 120 dpi, 30 fps and 2048 MB. On Linux with software rendering, going there from 960x540, 60 fps and 3072 MB cut host memory from 4.4 GB to 3.1 GB. Disabling more system apps did not change memory beyond the spread between runs.

## Game setup without tools

- `packages.rs` pins the URL, size, and SHA-1 of three archives from Google's repository for Apple Silicon and for Linux x86_64. `sdkmanager` needed Java and Homebrew, which the person who downloads an app does not have. Updating a component means updating its row.
- An SDK that already has the emulator, adb, and the image is used as is. Otherwise featherdroid installs into `~/.local/share/featherdroid/sdk`.
- Nothing is downloaded before the person accepts the licenses that cover it.
- curl resumes a partial archive. An archive is unpacked into a staging directory and renamed into place, so a half-unpacked component never looks installed.
- featherdroid writes the virtual device files itself and never rewrites an existing one.

## Mac app

- `Featherdroid.app` holds the same program. Opened with no arguments from inside a bundle, it restarts itself as `launch` with its output in `launcher.log`.
- `launch` runs setup and then `up --game`. `Frontend` has two forms: the terminal prompt and the native dialogs.
- Dialogs are AppleScript and the progress window is JavaScript for Automation, both run by `osascript`. This needs no Xcode project and no dependency. The window reads a status file and the size of the archive being downloaded, so Rust only says what is happening.
- `scripts/package.sh macos` builds the bundle. On Linux it links with Zig and signs ad hoc with rcodesign. The viewer needs the macOS SDK, so the release builds it on a macOS runner and hands it to the Linux job. It is not notarized, which needs a paid Apple account.

## Game window

The app shows Android in its own window. Without `featherdroid-viewer` next to the program, as with the command line install, the emulator keeps its own window.

- The emulator runs hidden (`-qt-hide-window` on macOS, so graphics work as with its window) with `-share-vid`, which puts every frame in the POSIX shared memory `videmulator5580`: width, height, frame rate, frame counter and timestamp in 24 bytes, then BGRA pixels.
- On macOS the hidden emulator would still take keyboard focus from the window, and Command-Q would then quit the emulator instead of the app. `QT_MAC_DISABLE_FOREGROUND_APPLICATION_TRANSFORM` keeps it in the background.
- `macos/viewer.swift` draws that memory, prints one line for each input event and shows the settings window. All decisions about Android are in Rust.
- Touches, text and Enter go to the emulator console, which answers in under a millisecond. Its `event send` does not reach the guest, so the other keys use `adb shell input keyevent`.
- The console treats a backslash as an escape and refuses a lone space, so both are escaped. It drops characters outside ASCII. Its input queue is small: 24 characters in one command all vanish, so text goes 8 characters at a time, 30 ms apart.
- The emulator leaves the shared memory behind when it exits. The viewer removes it before a new emulator starts, so an old frame is never shown.
- A running emulator that does not share its screen is restarted. One that does is reused.

## Game settings

- The window offers resolution, frame rate and graphics. It sends one `settings` line, and Rust saves it in `settings` under the state directory, then restarts the emulator and the window. A missing or unreadable value means its default. The mouse cursor belongs to the viewer and stays in its `UserDefaults`.
- Density follows the width, so Android lays out the same at every resolution.
- The emulator refuses a quickboot snapshot made with another screen or renderer, a frame rate change included, and boots cold. `sync` runs in Android before the restart, so a cold boot finds everything written.
- If Android does not finish booting with changed settings, they are deleted.

## Commands

`doctor`, `setup`, `up [--tier] [--image] [--port]`, `screen`, `install <apk>`, `status`, `down`.

## Constraints

- No dependencies beyond std.
- The ADB port binds to `127.0.0.1` only, because the container runs with `--privileged` and ADB gives root access.
- Android data lives in the `featherdroid-data` Docker volume, which on macOS is on the VM disk. `down` does not delete it.
- The macOS VM shares no host folder.
