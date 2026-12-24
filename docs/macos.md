# macOS

featherdroid runs redroid on a Mac inside a small [Lima](https://lima-vm.io) virtual machine. redroid is a container and needs a Linux kernel, so the virtual machine provides one. It runs Ubuntu 24.04 with Docker, the `binder_linux` module, and compressed swap. It shares no folder with your Mac.

featherdroid has been measured on an Apple M4 with macOS 15.8.3 and Lima 2.3.1. Those runs used a build from source. Nobody has tried the macOS download with Android yet, and nobody has run featherdroid on an Intel Mac.

## Install

```bash
brew install lima android-platform-tools scrcpy
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

See [install featherdroid](install.md) for the manual steps.

## Run Android

```bash
featherdroid setup
featherdroid up --tier test
featherdroid install app.apk
adb -s 127.0.0.1:5599 shell am start -n <package>/<activity>
featherdroid down
```

`setup` creates the virtual machine and downloads the Android image. The first `setup` took 203 s on a fast connection, and the virtual machine took 4.9 GB of disk.

`monkey` does not start apps on redroid, so use `am start`. To see the screen, run `featherdroid screen`.

`down` stops the virtual machine, which frees its memory. Your Android data stays on its disk.

## Memory and tiers

The tier sets the size of the virtual machine. Without `--tier`, a Mac with 12 GB of RAM or more gets `full`, so pass `--tier test` for tests. If an app is killed for lack of memory there, use `--tier lite`. A new tier takes effect after `featherdroid down`.

| Tier | VM memory | VM CPUs |
| --- | --- | --- |
| `test` | 768 MiB | 1 |
| `lite` | 1 GiB | up to 4 |
| `standard` | 3 GiB | up to 4 |
| `full` | 4 GiB | up to 4 |

A React Native shop app was measured on the `lite` screen, 540x960, while its home feed was scrolled. Median of 3 runs on an Apple M4:

| VM memory | Memory footprint | Time stalled on memory | Background processes killed |
| --- | --- | --- | --- |
| 768 MiB | 777 MB | 4.2% | 1 or 2 |
| 1 GiB | 1033 MB | 1.2% | 0 |
| 1.5 GiB | 1538 MB | 0.1% | 0 |

The app stayed running in every run. Heavier screens were not measured. If yours needs more memory, use `--tier standard`.

The virtual machine also turns off Ubuntu services it does not need, such as multipath, modem, disk and automatic update services.

## Disabled system apps

To save memory, `up` disables system apps that tests rarely need, among them Bluetooth, telephony, printing, calendar, contacts, clock, camera, gallery, music, and backup. They stay disabled in that data volume. To turn one back on, run:

```bash
adb -s 127.0.0.1:5599 shell pm enable <package>
```

## Graphics

The CPU renders all graphics. A game that needs a graphics processor is slow or does not run.

## Measurements

Apple M4 (10 cores, 16 GB RAM), macOS 15.8.3, Lima 2.3.1, `test` tier, F-Droid open, built from source. Median of 5 runs, with the range. The last column is the Android Emulator (ATD API 31, headless) that featherdroid used before, measured in alternating runs.

| What | redroid in Lima | Android Emulator |
| --- | --- | --- |
| Memory footprint of the VM process (`top`) | 777 MB (776 to 778) | 2415 MB (2411 to 2795) |
| Helper processes, resident | 35 MB (32 to 74) | 20 MB (12 to 26) |
| Idle CPU, percent of one core | 1.6 (1.0 to 2.9) | 3.6 (3.2 to 4.2) |
| CPU seconds from start to 45 s after app launch | 16.4 (14.9 to 33.5) | 12.6 (12.1 to 27.5) |
| Cold `up`, wall time | 13.3 s (13.0 to 41.5) | 9.9 s (8.9 to 19.1) |
| Screen | 270x480, 120 dpi | 270x480, 120 dpi |

The redroid VM uses about a third of the memory and idles lower. It starts more slowly and spends more CPU while starting.

## Remove

This deletes your Android apps and data for good.

```bash
featherdroid down
limactl delete featherdroid
```

## Playing a landscape game

`--game` runs the Android Emulator instead of redroid. It has Google Play and hardware graphics, on a 640x360 screen capped at 30 fps. It has no sound. It is in the releases since 0.2.0. It has not been tried on a Mac yet, and no game has been tried.

> **Check the rules of your game first.** A game may refuse to run on an emulator, or restrict or penalise accounts that play on one. featherdroid does not hide the emulator and does not spoof the device.

```bash
brew install --cask android-commandlinetools temurin
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
featherdroid setup --game
featherdroid up --game
```

`setup --game` downloads the emulator and an Android 11 image with Google Play, several GB. Accept the licenses when asked. Then sign in to **Play Store** in the emulator window, install the game, and open it. A mouse click is a tap.

`featherdroid app` creates `~/Applications/Featherdroid.app`, which starts the game screen when you open it. Its output goes to `~/.local/share/featherdroid/launcher.log`.

`featherdroid down --game` shuts it down and keeps your data.

If a game closes on its own or does not load, give Android more memory:

```bash
featherdroid down --game
featherdroid up --game --memory 3072
```

The app from `featherdroid app` always uses 2048 MB.

`up --game` turns off animations and disables what a game does not use, among them YouTube, Maps, Photos, Gmail, Meet, Android Auto, Bluetooth, printing and speech. Play Store, Play services, Chrome, the keyboard and the launcher stay.

It also runs on Linux x86_64. There, with software rendering and no window, a cold start took 40 s and the emulator used 3.1 GB of memory.
