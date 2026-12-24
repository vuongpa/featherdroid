#!/bin/sh
set -eu

cd "$(dirname "$0")/.."

case "$(uname -s)/$(uname -m)" in
Linux/x86_64)
	target=x86_64-unknown-linux-musl
	archive=featherdroid-linux-x86_64.tar.gz
	;;
Darwin/arm64)
	target=aarch64-apple-darwin
	archive=featherdroid-macos-arm64.tar.gz
	;;
*)
	echo "featherdroid package: releases are built on Linux x86_64 or macOS arm64" >&2
	exit 1
	;;
esac

cargo build --release --locked --target "$target"

rm -rf dist
mkdir -p dist/stage
install -m755 "target/$target/release/featherdroid" dist/stage/featherdroid
install -m644 LICENSE dist/stage/LICENSE

if [ "$target" = aarch64-apple-darwin ]; then
	COPYFILE_DISABLE=1 tar -C dist/stage -czf "dist/$archive" featherdroid LICENSE
	cd dist
	shasum -a 256 "$archive" >"$archive.sha256"
else
	tar -C dist/stage --owner=0 --group=0 --numeric-owner -czf "dist/$archive" featherdroid LICENSE
	cd dist
	sha256sum "$archive" >"$archive.sha256"
fi

rm -rf stage
ls -l "$archive" "$archive.sha256"
