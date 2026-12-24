# Android on a low-end Linux machine

featherdroid is a small command that runs Android in a [redroid](https://github.com/remote-android/redroid-doc) container and shows its screen in a window. It needs no virtual machine and no VT-x. Use it to run and test Android apps on a computer that is too weak for the Android Emulator.

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Download {{version}} for Linux x86_64</a>
<p>One static binary of about 500 KB. <a href="download.md">Checksum and other ways to install</a></p>
</div>

## Get Android running

First install what featherdroid drives, on Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in, then install featherdroid:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

Then three commands give you a running Android:

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

| Command | What happens |
| --- | --- |
| `setup` | Loads the `binder_linux` kernel module with `sudo`. Once per machine |
| `up` | Downloads the image on the first run (646 MB), then boots Android |
| `screen` | Opens Android in a window. A mouse click is a tap |

The [getting started guide](../../../docs/getting-started.md) goes through each step, installs an APK, and shuts Android down.

## What it looks like

<p class="caption">featherdroid help</p>

```text
Usage: featherdroid <command> [--engine redroid|emulator]

  doctor                 check whether this machine is ready
  setup                  prepare this machine
                         (redroid: load binder with sudo, emulator: download Android)
  up [--tier test|lite|standard|full|game] [--memory <MB>]
     [--image <image>] [--port <port>]     redroid only
     [--headless]                          emulator only
                         start Android
  screen                 open the Android screen
  install <apk>          install an APK file
  status                 show the current state
  down                   shut Android down and keep its data
  app                    create a macOS app in ~/Applications that runs up
  help                   show this help

The engine is emulator on macOS and redroid on Linux unless --engine says otherwise.
```

<p class="caption">featherdroid doctor, on a machine that still needs setup and scrcpy</p>

```text
[ok]      docker: server 29.10.1
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
[ok]      adb: Android Debug Bridge version 1.0.41
[missing] scrcpy: not installed
          Fix: sudo apt install scrcpy
[ok]      machine: RAM 61885 MB, 36 cores, GPU nouveau -> tier full, graphics guest
This machine is not ready. Fix the [error] items above.
```

## Measured on a weak machine

Ubuntu 24.04 virtual machine, 2 Xeon cores, 4 GB of RAM, SSD, no GPU, `lite` tier, 64-bit redroid Android 12:

| What | Result |
| --- | --- |
| First boot (image already pulled) | 13.7 s |
| Later boots | 7.1 s to 10.0 s |
| Container memory | 520 MiB to 1.02 GiB of a 2 GiB limit |
| scrcpy 1.25 | about 170 MB RSS |

Older CPUs or hard disks are slower.

## Before you install

- The default image is 64-bit only. APKs that ship only 32-bit libraries do not install.
- There is no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work.
- Windows is not supported. The [macOS version](../../../docs/macos.md) is experimental and has never run on a real Mac.

> **Security.** The container runs with `--privileged`, which is close to giving it root on your machine. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.
