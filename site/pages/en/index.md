# Android for low-end Linux machines and for testing on a Mac

featherdroid is a small command that runs Android in a [redroid](https://github.com/remote-android/redroid-doc) container and shows its screen in a window. Use it to run and test Android apps where the Android Emulator is too heavy. On Linux it needs no virtual machine and no VT-x. On macOS it runs the same container inside a small [Lima](https://lima-vm.io) virtual machine.

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip">Download the Mac app {{version}}</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Download {{version}} for Linux x86_64</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz">Command line, Mac</a>
<p>The Mac app is for Apple Silicon and plays games. The command line program is about 500 KB on Linux. Neither Mac download has been tried on a Mac yet. <a href="download.md">Checksums and other ways to install</a></p>
</div>

## Play a game on a Mac

Download the app, drag **Featherdroid** to **Applications**, and open it. It asks you to accept Google's licenses, downloads Android with Google Play, and opens the game screen. No Java, Homebrew, or terminal. macOS asks you to allow the app once: the [macOS guide](../../../docs/macos.md#macos-blocks-it-the-first-time) shows how.

## Get Android running

First install what featherdroid drives. On Ubuntu:

```bash
sudo apt install docker.io adb scrcpy
sudo usermod -aG docker $USER
```

Log out and back in. On a Mac:

```bash
brew install lima android-platform-tools scrcpy
```

Then install featherdroid, on either system:

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

Three commands give you a running Android:

```bash
featherdroid setup
featherdroid up
featherdroid screen
```

| Command | What happens |
| --- | --- |
| `setup` | Linux: loads the `binder_linux` kernel module with `sudo`. macOS: creates the virtual machine and downloads Android. Once per machine |
| `up` | Boots Android. On Linux the first run also downloads the image (646 MB) |
| `screen` | Opens Android in a window. A mouse click is a tap |

The [getting started guide](../../../docs/getting-started.md) goes through each step, installs an APK, and shuts Android down.

## What it looks like

<p class="caption">featherdroid help, on Linux</p>

```text
Usage: featherdroid <command>

  doctor                 check whether this machine is ready
  setup                  load the binder module (needs sudo)
  up [--tier test|lite|standard|full] [--image <image>] [--port <port>]
                         start Android
  screen                 open the Android screen with scrcpy
  install <apk>          install an APK file
  status                 show the current state
  down                   shut Android down and keep its data
  help                   show this help

Add --game to a command to use the Android Emulator, with Google Play and
hardware graphics: a 640x360 screen, or up to 1920x1080, for one landscape game.
  up --game [--memory <MB>]     2048 MB unless you say otherwise
```

<p class="caption">featherdroid doctor, on a Linux machine that still needs setup and scrcpy</p>

```text
[ok]      docker: server 29.10.1
[error]   binder: the kernel has not loaded binder
          Fix: featherdroid setup
[ok]      adb: Android Debug Bridge version 1.0.41
[missing] scrcpy: not installed
          Fix: sudo apt install scrcpy
This machine is not ready. Fix the [error] items above.
```

## Measured on a weak Linux machine

Ubuntu 24.04 virtual machine, 2 Xeon cores, 4 GB of RAM, SSD, no GPU, `lite` tier, 64-bit redroid Android 12:

| What | Result |
| --- | --- |
| First boot (image already pulled) | 13.7 s |
| Later boots | 7.1 s to 10.0 s |
| Container memory | 520 MiB to 1.02 GiB of a 2 GiB limit |
| scrcpy 1.25 | about 170 MB RSS |

Older CPUs or hard disks are slower.

## Measured on a Mac

Apple M4 (10 cores, 16 GB RAM), macOS 15.8.3, `test` tier, F-Droid open, built from source. Median of 5 runs, next to the Android Emulator (ATD API 31, headless):

| What | featherdroid | Android Emulator |
| --- | --- | --- |
| Memory footprint of the VM process | 777 MB | 2415 MB |
| Helper processes, resident | 35 MB | 20 MB |
| Idle CPU, percent of one core | 1.6 | 3.6 |
| CPU seconds from start to 45 s after app launch | 16.4 | 12.6 |
| Cold start | 13.3 s | 9.9 s |

featherdroid uses about a third of the memory. It starts more slowly and spends more CPU while starting. The [macOS guide](../../../docs/macos.md) has the ranges.

## Before you install

- The default image is 64-bit only. APKs that ship only 32-bit libraries do not install.
- redroid has no Google Play. Apps that check Play Integrity and games with anti-cheat usually do not work there.
- On macOS, the CPU renders all graphics without `--game`.
- There is no download for an Intel Mac, and Windows is not supported.
- To play a landscape game, add `--game`: it runs the Android Emulator with Google Play. On a Mac, download the app. See the [macOS guide](../../../docs/macos.md#playing-a-landscape-game).

> **Security.** The container runs with `--privileged`, which is close to giving it root on the machine that runs it. On macOS that machine is the virtual machine, which shares no folder with your Mac. ADB listens on `127.0.0.1` only. Do not expose it to the network, and do not install APKs you do not trust.
