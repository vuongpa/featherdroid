#!/bin/sh
set -eu

fail() {
	echo "featherdroid install: $*" >&2
	exit 1
}

fetch() {
	curl -fsSL -o "$work/$1" "$release/$1" || fail "could not download $release/$1"
}

verify() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum -c "$1"
	else
		shasum -a 256 -c "$1"
	fi
}

main() {
	system="$(uname -s)/$(uname -m)"
	case $system in
	Linux/x86_64) archive=featherdroid-linux-x86_64.tar.gz ;;
	Darwin/arm64) archive=featherdroid-macos-arm64.tar.gz ;;
	*) fail "there is no release for $system. See https://github.com/vuongpa/featherdroid#readme" ;;
	esac
	release=${FEATHERDROID_RELEASE_URL:-https://github.com/vuongpa/featherdroid/releases/latest/download}
	bin=${HOME:?HOME is not set}/.local/bin

	for tool in curl tar install; do
		command -v "$tool" >/dev/null 2>&1 || fail "$tool is required"
	done
	command -v sha256sum >/dev/null 2>&1 || command -v shasum >/dev/null 2>&1 ||
		fail "sha256sum or shasum is required"

	work=$(mktemp -d)
	trap 'rm -rf "$work"' EXIT
	trap 'exit 1' INT TERM

	fetch "$archive"
	fetch "$archive.sha256"
	(cd "$work" && verify "$archive.sha256" >/dev/null 2>&1) ||
		fail "checksum mismatch, nothing was installed"
	tar -xzf "$work/$archive" -C "$work" featherdroid
	mkdir -p "$bin"
	install -m755 "$work/featherdroid" "$bin/featherdroid"

	echo "Installed $bin/featherdroid"
	case ":$PATH:" in
	*":$bin:"*) echo "Next: featherdroid setup" ;;
	*) echo "Add $bin to your PATH, then run: featherdroid setup" ;;
	esac
}

main
