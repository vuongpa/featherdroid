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

- `src/main.rs` reads the environment and wires the real implementations together.
- `src/cli.rs` parses arguments into `Command`.
- `src/app.rs` dispatches each Android action.
- `src/os.rs` names the target system, `src/host.rs` probes the machine, `src/tier.rs` holds the profiles.
- `src/engine.rs` holds `EngineKind` and the `Engine`, `Provision` and `Backend` traits.
- `src/redroid.rs` is the redroid engine; `src/binder.rs` loads its kernel module.
- `src/emulator.rs` is the Android Emulator engine, with `src/sdk.rs` (SDK paths), `src/avd.rs` (virtual device config) and `src/process.rs` (pid and log files).
- `src/device.rs` drives Android over adb and scrcpy.
- `src/shell.rs` holds the `Shell` trait and `ProcessShell`.
- `src/doctor.rs` and `src/up.rs` implement those flows; `src/wait.rs` is the polling policy.
- `src/bundle.rs` writes the macOS app.
- `src/testing.rs` provides the fakes used by tests.
- `docs/` and `docs/vi/` are the user documentation. Keep both languages in step.
- `site/` renders `docs/` and `site/pages/` into `site/dist`: `uv run --with-requirements site/requirements.txt python site/build.py`.
- `scripts/package.sh` builds the release archive and `scripts/install.sh` installs it.

## Traits

- `Shell` is the only way to run external programs. Tests use `FakeShell` and temporary directories, so they need no Docker, Android SDK or scrcpy.
- `Engine` owns the Android instance and `Provision` owns what the machine needs. Callers depend on the traits, not on an engine type.
- Anything specific to one engine, including user-facing wording, lives in that engine.

## Rules

- No comments in code.
- No dependencies beyond std without a reason.
- Follow SOLID. Do not add patterns to small one-off code.
- Never name a type or file `*Repository` or `*Repo`.

## Adding an Engine

1. Implement `Engine` and `Provision` in a new module and run every external command through `Shell`.
2. Return a `Device` that reaches the instance over TCP or through a local adb.
3. Add a variant to `EngineKind` and build it in `src/main.rs`.
4. Test it with a fake shell.

## End-to-end runs

`cargo test` runs without Android. Running Android end to end needs Linux with `binder_linux` and Docker (redroid), or the Android SDK and hardware virtualization (emulator). The macOS path has not been run on real hardware.
