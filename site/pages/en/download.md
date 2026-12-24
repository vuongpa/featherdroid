# Download featherdroid

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip">Download the Mac app {{version}}</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Download {{version}} for Linux x86_64</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz">Command line, Mac</a>
<p>The app is a zip. Each tar.gz archive holds the command line program and its license</p>
</div>

| File | What it is |
| --- | --- |
| [Featherdroid-macos-arm64.zip](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip) | Featherdroid.app for a Mac with Apple Silicon |
| [Featherdroid-macos-arm64.zip.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/Featherdroid-macos-arm64.zip.sha256) | SHA-256 sum of the app |
| [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) | Static program for Linux x86_64 |
| [featherdroid-linux-x86_64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) | SHA-256 sum of the Linux archive |
| [featherdroid-macos-arm64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz) | Program for a Mac with Apple Silicon. Nobody has tried it with Android yet |
| [featherdroid-macos-arm64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz.sha256) | SHA-256 sum of the macOS archive |
| [All releases](https://github.com/vuongpa/featherdroid/releases) | Older versions and source archives |

## The Mac app

1. Download the zip. Safari unzips it for you.
2. Drag **Featherdroid** to **Applications**.
3. Open it. macOS refuses the first time because Apple has not notarized the app. Click **Done**, open **System Settings > Privacy & Security**, and click **Open Anyway**. On macOS 14 or earlier, Control-click the app and choose **Open**.

The first start asks you to accept Google's licenses, then downloads about 1.7 GB. The app needs macOS 12 or later and nothing else installed. It has not been tried on a Mac yet. The [macOS guide](../../../docs/macos.md#playing-a-landscape-game) has the details.

## Install the command line program with one line

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

The [install script](../../../scripts/install.sh) picks the file for your system, checks its SHA-256 sum, and copies the program to `~/.local/bin`. It does not use `sudo`.

## Check and install by hand on Linux

Download the Linux archive and its sum into an empty directory, then run:

```bash
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

## Check and install by hand on a Mac

Download the macOS archive and its sum into an empty directory, then run:

```bash
shasum -a 256 -c featherdroid-macos-arm64.tar.gz.sha256
tar -xzf featherdroid-macos-arm64.tar.gz
mkdir -p ~/.local/bin
install -m755 featherdroid ~/.local/bin/featherdroid
```

The program is not signed by an Apple developer. If macOS blocks a copy that you downloaded with a browser, run `xattr -d com.apple.quarantine featherdroid` before you install it.

## What the machine needs

| Linux | macOS |
| --- | --- |
| x86_64 kernel with the `binder_linux` module | Apple Silicon |
| Docker | [Lima](https://lima-vm.io) |
| adb | adb |
| scrcpy 1.25 or newer, to see the screen | scrcpy, to see the screen |

The [install guide](../../../docs/install.md) has the commands, and tells you how to build from source or uninstall.

## Intel Mac and Windows

There is no download for an Intel Mac. You can [build from source](../../../docs/install.md#build-from-source), but nobody has run featherdroid on one. Windows is not supported.
