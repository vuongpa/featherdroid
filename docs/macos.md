# macOS

To play a game, download the app: see [playing a landscape game](#playing-a-landscape-game). The rest of this page is about testing Android apps with the command line.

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

Featherdroid.app runs the Android Emulator instead of redroid. It has Google Play and hardware graphics. The screen is 640x360 at 30 fps unless you change it in [Settings](#settings). It has no sound. You need a Mac with Apple Silicon and macOS 12 or later. You do not need Java, Homebrew, or a terminal.

> **Check the rules of your game first.** A game may refuse to run on an emulator, or restrict or penalise accounts that play on one. featherdroid does not hide the emulator and does not spoof the device.

### Install the app

1. Download [Featherdroid-macos-arm64.zip](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip). Safari unzips it for you. With another browser, double-click the zip.
2. Drag **Featherdroid** to **Applications**.
3. Open it.

### macOS blocks it the first time

The app is signed ad hoc, not with an Apple Developer ID, and Apple has not notarized it. So macOS refuses to open a downloaded copy and says that Apple could not verify it. Allow it once for each version you download:

- macOS 15 or later: click **Done**, open **System Settings**, then **Privacy & Security**, scroll down, click **Open Anyway** next to Featherdroid, and confirm.
- macOS 14 or earlier: Control-click the app, choose **Open**, then **Open** again.

### The first start

1. A dialog asks you to accept two Google licenses. **Read licenses** opens their text. **Accept** starts the download. **Quit** downloads nothing.
2. A window shows the download: about 1.7 GB from Google, checked against Google's checksums. Closing the window cancels it. Open Featherdroid again to continue where it stopped.
3. Android starts in the Featherdroid window. Sign in to **Play Store**, install the game, and open it. A mouse click is a tap.

Plan for about 7 GB of disk after the first start. It grows with what you install.

Later starts boot straight away. Closing the window or pressing Command-Q shuts Android down. Your apps and Google login stay in the virtual device, `~/.android/avd/featherdroid.avd`.

If you already have an Android SDK with the emulator, platform tools, and the Android 11 Google Play image, for example from Homebrew, featherdroid uses it and downloads nothing. Otherwise it keeps its own in `~/.local/share/featherdroid/sdk`.

If something fails, a dialog gives the reason. The full output is in `~/.local/share/featherdroid/launcher.log`.

### The game window

The window shows only Android, without the emulator's side toolbar. It keeps the shape of the game screen when you resize it, and opens at the size and place you left it.

| To do this | Do this |
| --- | --- |
| Tap or swipe | Click or drag |
| Scroll | Scroll wheel or two fingers on the trackpad |
| Back | The back button in the title bar, or Esc |
| Home, recent apps | The buttons in the title bar |
| Save a screenshot to the Desktop | The camera button |
| Full screen | The arrows button, or Control-Command-F |
| Type and paste | The keyboard, and Command-V |
| Change the settings | The gear button, or Command-Comma |

In full screen, move the pointer to the top of the screen to reach the buttons. macOS may ask you to let Featherdroid use the Desktop folder the first time you save a screenshot.

The keyboard sends only unaccented Latin letters, digits and punctuation. For other characters, click the keys of Android's on-screen keyboard.

If you made an app with `featherdroid app` in version 0.2, delete `~/Applications/Featherdroid.app`. The download replaces that command.

### Settings

| Setting | Choices | Default |
| --- | --- | --- |
| Mouse cursor over the game | White Hand, Open Hand, Arrow, Crosshair, Touch Dot | White Hand |
| Resolution | 640x360, 960x540, 1280x720, 1600x900, 1920x1080 | 640x360 |
| Frame rate | 30 fps, 60 fps | 30 fps |
| Graphics | GPU, Software | GPU |

The cursor changes at once. The other three apply when you click **Apply and Restart**: Android shuts down and starts again, and your apps and Google login stay. A higher resolution is sharper and 60 fps is smoother, and both make your Mac work harder. Text and buttons keep their size at every resolution.

**Android is using** names what Android draws with. With **GPU** it should name the graphics chip of your Mac. If it says SwiftShader, the processor is drawing.

If Android does not finish starting with changed settings, featherdroid puts the three back to their defaults and says so. Open it again. You can also open the settings and change them while Android is still starting. They are saved in `~/.local/share/featherdroid/settings`.

### More memory

The app gives Android 2048 MB. If a game closes on its own or does not load, quit Featherdroid and start it with more memory from a terminal. The setting lasts until you quit:

```bash
/Applications/Featherdroid.app/Contents/MacOS/featherdroid launch --memory 3072
```

### From a terminal

The command line program does the same without the app. It asks about the licenses with a `y/N` prompt, and shows Android in the emulator's own window. This also works on Linux x86_64.

```bash
featherdroid setup --game
featherdroid up --game
featherdroid down --game
```

`up --game` also uses the saved resolution, frame rate and graphics. On Linux, **GPU** lets the emulator choose.

On Linux x86_64, with software rendering and no window, a cold start took 40 s and the emulator used 3.1 GB of memory.

### What has been tried

`up --game` has run a game on a Mac with Apple Silicon, with an SDK from Homebrew, and the app has set itself up and booted Android on one.

The settings window and the five cursors were driven on an Intel Mac, with a test picture in place of Android. Changing the resolution, frame rate and graphics of an existing virtual device was checked on Linux x86_64 with an Android 16 image. The settings have not been tried on Apple Silicon.

The game window has not been tried on Apple Silicon yet. It was driven on an Intel Mac with software graphics: Android booted in it, and clicking, scrolling, typing, the title bar buttons, screenshots, full screen, closing and reopening worked. Pasting long text was checked against a real emulator on Linux x86_64.

`up --game` turns off animations and disables what a game does not use, among them YouTube, Maps, Photos, Gmail, Meet, Android Auto, Bluetooth, printing and speech. Play Store, Play services, Chrome, the keyboard and the launcher stay.

### Remove the app

This deletes your games and Google login in the virtual device for good. Delete Featherdroid from Applications, then run:

```bash
rm -rf ~/.local/share/featherdroid ~/.android/avd/featherdroid.avd ~/.android/avd/featherdroid.ini
```
