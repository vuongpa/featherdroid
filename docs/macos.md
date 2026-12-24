# macOS (experimental)

> **This path has never run on a real Mac.** It is covered by unit tests with fake tools, and it type-checks for Apple Silicon. Expect rough edges and [report them](https://github.com/vuongpa/featherdroid/issues).

The code is on the [`macos` branch](https://github.com/vuongpa/featherdroid/tree/macos). The releases do not include it, so you build it with cargo.

redroid needs a Linux kernel. On a Mac, featherdroid drives the official Android Emulator with an Android 11 image that has Google Play. The goal is to play a landscape mobile game with as little memory and CPU as possible.

## Install

Install [Homebrew](https://brew.sh) and [Rust](https://rustup.rs), then run:

```bash
brew install --cask android-commandlinetools temurin
cargo install --git https://github.com/vuongpa/featherdroid --branch macos
```

featherdroid looks for the Android SDK in `$ANDROID_HOME`, then in `/opt/homebrew/share/android-commandlinetools`, `~/Library/Android/sdk`, and `~/Android/Sdk`. On an Intel Mac, Homebrew installs under `/usr/local`, which is not in that list. Set `ANDROID_HOME` before you continue:

```bash
export ANDROID_HOME=/usr/local/share/android-commandlinetools
```

## Set up and start

```bash
featherdroid setup
featherdroid up
```

`setup` downloads the emulator and the Android image, several GB, and creates a virtual device named `featherdroid`. Accept the licenses when it asks.

`up` opens a landscape screen of 640x360 at 30 frames per second, with 2048 MB of RAM and 2 to 4 cores. There is no audio, camera, GPS, motion sensor, or SIM card. `up` turns off animations and disables apps that a game does not use, such as YouTube, Maps, Photos, and Gmail. Play Store, Play services, Chrome, the keyboard, and the launcher stay.

To start Android from Finder, create an app:

```bash
featherdroid app
```

`app` writes `~/Applications/Featherdroid.app`, which runs `featherdroid up`. Its output goes to `~/.local/share/featherdroid/launcher.log`. Run `featherdroid app` again if you move the `featherdroid` program. The app does not see variables from your shell, such as `ANDROID_HOME`.

## Install a game

> **Check the rules of your game first.** A game may refuse to run on an emulator, or restrict or penalise accounts that play on one. featherdroid does not hide the emulator and does not spoof the device.

1. Run `featherdroid up` and wait for the emulator window.
2. Open **Play Store** in the window and sign in with a Google account.
3. Search for the game and tap **Install**.
4. Open the game from the app drawer. A mouse click is a tap.

## If a game closes or does not load

Give Android more memory:

```bash
featherdroid down
featherdroid up --memory 3072
```

The app from `featherdroid app` always uses the default 2048 MB.

## If the screen looks soft

A Retina display stretches the small screen to the window. For a sharper screen in portrait, run `featherdroid down`, then `featherdroid up --tier standard`.

## Stop and remove

`featherdroid down` shuts Android down and saves a snapshot, so the next `up` starts faster.

To delete the Android apps and data for good:

```bash
featherdroid down
avdmanager delete avd --name featherdroid
```

## Try it on Linux

The emulator engine also runs on Linux with `--engine emulator` on each command. It needs hardware virtualization and the Android command-line tools in `~/Android/Sdk/cmdline-tools/latest`, or wherever `ANDROID_HOME` points.

## Measurements

No measurement comes from a Mac. These numbers are from a Linux host with 36 threads that ran the same `game` tier without a window and with software rendering. Each value is the mean of two runs.

| What | Result |
| --- | --- |
| Cold boot | 40 s |
| Next boot from the saved snapshot | 5 s |
| Host memory used by the emulator | 3.1 GB |
| Host CPU while scrolling | 1.5 cores |
