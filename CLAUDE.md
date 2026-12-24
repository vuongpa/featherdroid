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

- `src/main.rs` wires the real implementations together.
- `src/cli.rs` parses arguments into `Command`.
- `src/app.rs` dispatches each command.
- `src/host.rs` probes the machine, `src/tier.rs` picks the profile.
- `src/engine.rs` holds the `Engine` trait and `RedroidEngine`.
- `src/device.rs` drives Android over adb and scrcpy.
- `src/shell.rs` holds the `Shell` trait and `ProcessShell`.
- `src/doctor.rs`, `src/setup.rs` and `src/up.rs` implement those flows.
- `src/testing.rs` provides the fakes used by tests.
- `docs/` and `docs/vi/` are the user documentation. Keep both languages in step.
- `site/` renders `docs/` and `site/pages/` into `site/dist`: `uv run --with-requirements site/requirements.txt python site/build.py`.
- `scripts/package.sh` builds the release archive and `scripts/install.sh` installs it.

## Traits

- `Shell` is the only way to run external programs. Tests use `FakeShell`, so they need no Docker, adb or scrcpy.
- `Engine` owns the Android instance: `start`, `stop`, `status`, `adb_serial`, `logs`. Callers depend on the trait, not on `RedroidEngine`.

## Rules

- No comments in code.
- No dependencies beyond std without a reason.
- Follow SOLID. Do not add patterns to small one-off code.
- Never name a type or file `*Repository` or `*Repo`.

## Adding an Engine

For example, one based on the Android Emulator for macOS:

1. Implement `Engine` in a new module and run every external command through `Shell`.
2. Make `adb_serial` return a serial that `Device` can pass to `adb -s`.
3. Select the implementation in `src/main.rs`.
4. Move redroid-specific parts behind the engine as needed. Today `LaunchSpec` carries a container image and a redroid GPU mode, `doctor` requires Docker and binder, and `setup`, the boot diagnostics in `up.rs` and the `down` message assume redroid.
5. Test it with a fake shell.

## End-to-end runs

`cargo test` runs without Android. Running Android end to end needs Linux with the `binder_linux` module and Docker.
