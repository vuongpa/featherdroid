# Guidance for coding agents

## Commands

```bash
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release --target x86_64-unknown-linux-musl
```

## Layout

- `src/main.rs` wires the real implementations together and picks Linux or macOS.
- `src/cli.rs` parses arguments into `Command`.
- `src/app.rs` dispatches each command.
- `src/host.rs` probes the machine, `src/tier.rs` picks the profile.
- `src/engine.rs` holds the `Engine` trait and `src/provision.rs` the `Provision` trait.
- `src/redroid/` is the Linux implementation: container, kernel module, setup.
- `src/vm/` is the macOS implementation: redroid inside a Lima virtual machine.
- `src/emulator/` is the `--game` implementation: the Android Emulator, the pinned downloads, its SDK and virtual device, and the dialogs of the macOS app. `scripts/` inside it holds the AppleScript and JavaScript that `osascript` runs.
- `src/device.rs` drives Android over adb and scrcpy.
- `src/shell.rs` holds the `Shell` trait and `ProcessShell`.
- `src/doctor.rs` and `src/up.rs` implement those flows.
- `src/testing.rs` provides the fakes used by tests.
- `docs/` and `docs/vi/` are the user documentation. Keep both languages in step.
- `site/` renders `docs/` and `site/pages/` into `site/dist`: `uv run --with-requirements site/requirements.txt python site/build.py`.
- `scripts/package.sh [linux|macos]` builds the release files, including `Featherdroid.app`, and `scripts/install.sh` installs the command line program.
- `assets/featherdroid.icns` is generated from the logo: `uv run --no-project --with resvg-py==0.2.3 scripts/icon.py`.

## Traits

- `Shell` is the only way to run external programs. Tests use `FakeShell`, so they need no Docker, adb, Lima or scrcpy.
- `Engine` owns the Android instance and `Provision` owns what the machine needs. Callers depend on the traits, not on an implementation.

## Rules

- No comments in code.
- No dependencies beyond std without a reason.
- Follow SOLID. Do not add patterns to small one-off code.
- Never name a type or file `*Repository` or `*Repo`.

## Adding an Engine

1. Implement `Engine` and `Provision` in a new module and run every external command through `Shell`.
2. Make `adb_serial` return a serial that `Device` can pass to `adb -s`.
3. Select the implementation in `src/main.rs`.
4. Test it with a fake shell.

## End-to-end runs

`cargo test` runs without Android. Running Android end to end needs Linux with the `binder_linux` module and Docker, or macOS with Lima.
