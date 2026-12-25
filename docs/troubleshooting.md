# Troubleshooting

Run `featherdroid doctor` first. It names what is missing and prints a `Fix:` line.

## Linux: the kernel has not loaded binder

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

## Linux: Docker says permission denied

Your user is not in the `docker` group, or the group is not active yet.

```bash
sudo usermod -aG docker $USER
```

Log out and back in, then run `featherdroid doctor` again.

## Linux: Docker is not running

If `doctor` reports that it cannot connect to the Docker daemon, start it:

```bash
sudo systemctl enable --now docker
```

## macOS: Lima or adb is not installed

`doctor` reports `limactl` or `adb` as an `[error]`. Install them:

```bash
brew install lima android-platform-tools
```

## macOS: the virtual machine is not created

`doctor` reports `virtual machine` as `[missing]`. Run `featherdroid setup`. `featherdroid up` also creates it on its first run.

## macOS: an app is killed for lack of memory

The `test` tier is small. Start again with a bigger virtual machine:

```bash
featherdroid down
featherdroid up --tier lite
```

## macOS: Featherdroid.app does not open

macOS blocks the first start of a downloaded copy. See [macOS blocks it the first time](macos.md#macos-blocks-it-the-first-time).

If the app starts and then fails, its dialog gives the reason. The full output is in `~/.local/share/featherdroid/launcher.log`, and the emulator's own log is in `~/.local/share/featherdroid/emulator.log`.

## The game does not start or looks wrong after a settings change

Open the settings with Command-Comma and click **Restore Defaults**, then **Apply and Restart**. If the window does not open, delete the settings file and open Featherdroid again:

```bash
rm ~/.local/share/featherdroid/settings
```

This keeps your apps and Google login.

## The game download stops or fails

Run `featherdroid setup --game`, or open Featherdroid.app, again. The download continues where it stopped. A download that does not match Google's checksum is deleted and fetched again on the next run. Check that you have free disk space.

## scrcpy is not installed

Only `featherdroid screen` needs scrcpy. The other commands work without it. On Linux run `sudo apt install scrcpy`. On macOS run `brew install scrcpy`. featherdroid expects scrcpy 1.25 or newer.

## Android stops or does not finish booting

`up` prints the last lines of the container log. To read more on Linux, run:

```bash
docker logs featherdroid
sudo dmesg | tail -n 30
```

On macOS, both logs are inside the virtual machine:

```bash
limactl shell featherdroid sudo docker logs featherdroid
limactl shell featherdroid sudo dmesg | tail -n 30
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

## An app does not start from a test script

`monkey` does not start apps on redroid. Use `adb shell am start -n <package>/<activity>`.

## An app or a game refuses to run

redroid has no Google Play. Apps that check Play Integrity, and games with anti-cheat, usually do not work.

## Start again with an empty Android

This deletes your Android apps and data for good.

On Linux:

```bash
featherdroid down
docker volume rm featherdroid-data
featherdroid up
```

On macOS:

```bash
featherdroid down
limactl delete featherdroid
featherdroid setup
```

If your problem is not here, [open an issue](https://github.com/vuongpa/featherdroid/issues) and include the output of `featherdroid doctor`.
