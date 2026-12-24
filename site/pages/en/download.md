# Download featherdroid

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Download {{version}} for Linux x86_64</a>
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz">Download {{version}} for Mac, Apple Silicon</a>
<p>Each tar.gz archive holds the program and its license</p>
</div>

| File | What it is |
| --- | --- |
| [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) | Static program for Linux x86_64 |
| [featherdroid-linux-x86_64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) | SHA-256 sum of the Linux archive |
| [featherdroid-macos-arm64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz) | Program for a Mac with Apple Silicon. Nobody has tried it with Android yet |
| [featherdroid-macos-arm64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-macos-arm64.tar.gz.sha256) | SHA-256 sum of the macOS archive |
| [All releases](https://github.com/vuongpa/featherdroid/releases) | Older versions and source archives |

## Install with one line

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
