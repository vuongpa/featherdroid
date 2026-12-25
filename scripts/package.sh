#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

fail() {
	echo "featherdroid package: $*" >&2
	exit 1
}

checksum() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" >"$1.sha256"
	else
		shasum -a 256 "$1" >"$1.sha256"
	fi
}

build_linux() {
	target=x86_64-unknown-linux-musl
	archive=featherdroid-linux-x86_64.tar.gz
	cargo build --release --locked --target "$target"
	install -m755 "target/$target/release/featherdroid" "$work/cli/featherdroid"
	tar -C "$work/cli" --owner=0 --group=0 --numeric-owner -czf "dist/$archive" featherdroid LICENSE
	(cd dist && checksum "$archive" && ls -l "$archive" "$archive.sha256")
}

sign() {
	if [ "$host" = Darwin/arm64 ]; then
		codesign --force --sign - "$1"
	else
		"$rcodesign" sign "$1"
	fi
}

build_viewer() {
	[ "$(uname -s)" = Darwin ] || fail "the game window viewer is built on macOS; set FEATHERDROID_VIEWER to a built one"
	swiftc -O -target arm64-apple-macos12 -o "$1" macos/viewer.swift
}

compile_macos() {
	if [ "$host" = Darwin/arm64 ]; then
		cargo build --release --locked --target "$target"
		return
	fi
	command -v zig >/dev/null 2>&1 || fail "zig is required to build for macOS on this system"
	command -v "$rcodesign" >/dev/null 2>&1 || fail "rcodesign is required to sign for macOS on this system"
	printf '#!/bin/sh\nexec zig cc -target aarch64-macos.12.0 "$@"\n' >"$work/linker"
	chmod +x "$work/linker"
	CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER="$work/linker" \
		cargo build --release --locked --target "$target"
}

build_macos() {
	target=aarch64-apple-darwin
	archive=featherdroid-macos-arm64.tar.gz
	application=Featherdroid-macos-arm64.zip
	rcodesign=${RCODESIGN:-rcodesign}
	command -v zip >/dev/null 2>&1 || fail "zip is required"
	compile_macos
	binary=target/$target/release/featherdroid

	install -m755 "$binary" "$work/cli/featherdroid"
	sign "$work/cli/featherdroid"
	COPYFILE_DISABLE=1 tar -C "$work/cli" -czf "dist/$archive" featherdroid LICENSE

	contents=$work/app/Featherdroid.app/Contents
	mkdir -p "$contents/MacOS" "$contents/Resources"
	install -m755 "$binary" "$contents/MacOS/featherdroid"
	viewer=${FEATHERDROID_VIEWER:-}
	if [ -z "$viewer" ]; then
		viewer=$work/featherdroid-viewer
		build_viewer "$viewer"
	fi
	install -m755 "$viewer" "$contents/MacOS/featherdroid-viewer"
	sign "$contents/MacOS/featherdroid-viewer"
	version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
	sed "s/@VERSION@/$version/" assets/Info.plist >"$contents/Info.plist"
	install -m644 assets/featherdroid.icns "$contents/Resources/featherdroid.icns"
	mkdir -p "$contents/Resources/cursors"
	install -m644 assets/cursors/*.png "$contents/Resources/cursors/"
	install -m644 LICENSE "$contents/Resources/LICENSE"
	sign "$work/app/Featherdroid.app"
	rm -f "dist/$application"
	(cd "$work/app" && zip -qry - Featherdroid.app) >"dist/$application"

	(cd dist && checksum "$archive" && checksum "$application" &&
		ls -l "$archive" "$archive.sha256" "$application" "$application.sha256")
}

host="$(uname -s)/$(uname -m)"
platform=${1:-}
if [ -z "$platform" ]; then
	case $host in
	Linux/x86_64) platform=linux ;;
	Darwin/arm64) platform=macos ;;
	*) fail "releases are built on Linux x86_64 or macOS arm64" ;;
	esac
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 1' INT TERM
mkdir -p dist "$work/cli"
install -m644 LICENSE "$work/cli/LICENSE"

case $platform in
linux) build_linux ;;
macos) build_macos ;;
viewer) build_viewer dist/featherdroid-viewer ;;
*) fail "usage: package.sh [linux|macos|viewer]" ;;
esac
