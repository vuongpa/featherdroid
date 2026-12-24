#!/bin/sh
set -eu

cd "$(dirname "$0")/.."
target=x86_64-unknown-linux-musl
archive=featherdroid-linux-x86_64.tar.gz

cargo build --release --locked --target "$target"

rm -rf dist
mkdir -p dist/stage
install -m755 "target/$target/release/featherdroid" dist/stage/featherdroid
install -m644 LICENSE dist/stage/LICENSE
tar -C dist/stage --owner=0 --group=0 --numeric-owner -czf "dist/$archive" featherdroid LICENSE
rm -rf dist/stage
cd dist
sha256sum "$archive" > "$archive.sha256"
ls -l "$archive" "$archive.sha256"
