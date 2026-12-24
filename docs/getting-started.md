# Getting started

In this guide you start Android, open its screen, install an APK, and shut Android down. The commands are the same on Linux and macOS. You need [featherdroid installed](install.md).

## 1. Prepare the machine

```bash
featherdroid setup
```

On Linux, `setup` loads the `binder_linux` kernel module now and on every boot. It prints the three `sudo` commands, then runs them.

On macOS, `setup` creates a virtual machine named `featherdroid`, installs Docker in it, and downloads Android. It needs no `sudo` on your Mac.

You do this once on each machine.

## 2. Check the machine

```bash
featherdroid doctor
```

Each line starts with `[ok]`, `[error]`, or `[missing]`. A line that is not `[ok]` comes with a `Fix:` line. This is output from a Linux machine where `setup` has not run and scrcpy is not installed:

```text
[ok]      docker: server 29.10.1
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
[ok]      adb: Android Debug Bridge version 1.0.41
[missing] scrcpy: not installed
          Fix: sudo apt install scrcpy
This machine is not ready. Fix the [error] items above.
```

On macOS, `doctor` checks Lima, adb, the virtual machine, and scrcpy instead.

Continue when no line starts with `[error]`.

## 3. Start Android

```bash
featherdroid up
```

`up` starts Android, waits for it to boot, and turns off animations. When Android is ready, `up` prints the boot time and the ADB address.

On Linux, the first run downloads the redroid image, a 646 MB download that takes 2.17 GB on disk. On a virtual machine with 2 cores and 4 GB of RAM, the first boot took 13.7 s with the image already downloaded.

On macOS, `up` also starts the virtual machine. To use the least memory, run `featherdroid up --tier test`. On an Apple M4, a cold `up` with that tier took 13.3 s.

## 4. Open the screen

```bash
featherdroid screen
```

A scrcpy window named `featherdroid` opens. A mouse click is a tap.

## 5. Install an app

```bash
featherdroid install app.apk
```

Replace `app.apk` with the path to your file. The default image is 64-bit only, so an APK that holds only 32-bit libraries does not install.

## 6. Shut Android down

```bash
featherdroid down
```

`down` removes the container and keeps your apps and data. On macOS it also stops the virtual machine, which frees its memory. The next `featherdroid up` brings your apps back.

Next: [all commands and tiers](commands.md). If a step failed, see [troubleshooting](troubleshooting.md).
