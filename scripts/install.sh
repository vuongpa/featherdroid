#!/bin/sh
set -eu

fail() {
	echo "featherdroid install: $*" >&2
	exit 1
}

fetch() {
	curl -fsSL -o "$work/$1" "$release/$1" || fail "could not download $release/$1"
}

main() {
	release=${FEATHERDROID_RELEASE_URL:-https://github.com/vuongpa/featherdroid/releases/latest/download}
	archive=featherdroid-linux-x86_64.tar.gz
	bin=${HOME:?HOME is not set}/.local/bin

	[ "$(uname -s)/$(uname -m)" = Linux/x86_64 ] ||
		fail "the release is for Linux x86_64 only. See https://github.com/vuongpa/featherdroid#readme"
	for tool in curl tar sha256sum install; do
		command -v "$tool" >/dev/null 2>&1 || fail "$tool is required"
	done

	work=$(mktemp -d)
	trap 'rm -rf "$work"' EXIT
	trap 'exit 1' INT TERM

	fetch "$archive"
	fetch "$archive.sha256"
	(cd "$work" && sha256sum -c "$archive.sha256" >/dev/null 2>&1) ||
		fail "checksum mismatch, nothing was installed"
	tar -xzf "$work/$archive" -C "$work" featherdroid
	install -Dm755 "$work/featherdroid" "$bin/featherdroid"

	echo "Installed $bin/featherdroid"
	case ":$PATH:" in
	*":$bin:"*) echo "Next: featherdroid setup" ;;
	*) echo "Add $bin to your PATH, then run: featherdroid setup" ;;
	esac
}

main
