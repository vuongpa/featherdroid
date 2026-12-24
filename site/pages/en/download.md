# Download featherdroid

<div class="download">
<a class="button" href="https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz">Download {{version}} for Linux x86_64</a>
<p>A static binary and its license, in a tar.gz archive</p>
</div>

| File | What it is |
| --- | --- |
| [featherdroid-linux-x86_64.tar.gz](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz) | The program, for Linux x86_64 |
| [featherdroid-linux-x86_64.tar.gz.sha256](https://github.com/vuongpa/featherdroid/releases/latest/download/featherdroid-linux-x86_64.tar.gz.sha256) | SHA-256 sum of the archive |
| [All releases](https://github.com/vuongpa/featherdroid/releases) | Older versions and source archives |

## Install with one line

```bash
curl -fsSL https://raw.githubusercontent.com/vuongpa/featherdroid/main/scripts/install.sh | sh
```

The [install script](../../../scripts/install.sh) checks the SHA-256 sum and copies the program to `~/.local/bin`. It does not use `sudo`.

## Check and install by hand

Download both files into an empty directory, then run:

```bash
sha256sum -c featherdroid-linux-x86_64.tar.gz.sha256
tar -xzf featherdroid-linux-x86_64.tar.gz
install -Dm755 featherdroid ~/.local/bin/featherdroid
```

## What the machine needs

- A Linux x86_64 kernel with the `binder_linux` module
- Docker
- adb
- scrcpy 1.25 or newer, to see the screen

The [install guide](../../../docs/install.md) has the commands, and tells you how to build from source or uninstall.

## macOS and Windows

There is no download for macOS. The experimental macOS version is built with cargo from the `macos` branch, and it has never run on a real Mac. Read [the macOS guide](../../../docs/macos.md) first.

Windows is not supported.
