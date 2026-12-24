# Troubleshooting

Run `featherdroid doctor` first. It names what is missing and prints a `Fix:` line.

The sections up to the emulator engine are about redroid, the default on Linux.

## The kernel has not loaded binder

```text
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
```

Run `featherdroid setup`. Then check that the kernel lists binder:

```bash
grep -w binder /proc/filesystems
```

The command prints a line that ends with `binder`.

If `setup` reports that the module `binder_linux` is not found, install the extra kernel modules and run `setup` again:

```bash
sudo apt install linux-modules-extra-$(uname -r)
featherdroid setup
```

redroid cannot run on a kernel that has no binder module.

## Docker says permission denied

Your user is not in the `docker` group, or the group is not active yet.

```bash
sudo usermod -aG docker $USER
```

Log out and back in, then run `featherdroid doctor` again.

## Docker is not running

If `doctor` reports that it cannot connect to the Docker daemon, start it:

```bash
sudo systemctl enable --now docker
```

## scrcpy is not installed

Only `featherdroid screen` needs scrcpy. The other commands work without it.

```bash
sudo apt install scrcpy
```

featherdroid expects scrcpy 1.25 or newer.

## Android stops or does not finish booting

`up` prints the last lines of the container log. To read more, run:

```bash
docker logs featherdroid
sudo dmesg | tail -n 30
```

Then start from a new container:

```bash
featherdroid down
featherdroid up
```

## Port 5599 is already in use

Pick another port:

```bash
featherdroid down
featherdroid up --port 6000
```

## An APK does not install

The default image is 64-bit only. An APK that holds only 32-bit libraries does not install.

## An app or a game refuses to run

redroid has no Google Play. Apps that check Play Integrity, and games with anti-cheat, usually do not work. The emulator engine has Google Play, but a game may still refuse to run on an emulator.

## The emulator engine reports sdkmanager not found

Install the Android command-line tools, or set `ANDROID_HOME` to the SDK that has them. On a Mac:

```bash
brew install --cask android-commandlinetools temurin
```

## The emulator engine says the virtual device does not exist

Run `featherdroid setup`. On Linux, add `--engine emulator`.

## The emulator stops while starting

`up` prints the last lines of the emulator log. The whole log is in `~/.local/share/featherdroid/emulator.log`.

## Start again with an empty Android

This deletes your Android apps and data for good.

```bash
featherdroid down
docker volume rm featherdroid-data
featherdroid up
```

If your problem is not here, [open an issue](https://github.com/vuongpa/featherdroid/issues) and include the output of `featherdroid doctor`.
