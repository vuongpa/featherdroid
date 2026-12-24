set -ux
root=$PWD
test=$RUNNER_TEMP/test
mkdir -p out "$test"
exec >"$root/out/job.log" 2>&1
arch=$(uname -m)
sw_vers
echo "$arch"
sysctl kern.hv_support
swiftc --version

sh scripts/package.sh viewer && lipo -archs dist/featherdroid-viewer
swiftc -O -target "$arch-apple-macos12" -o "$test/viewer" macos/viewer.swift >out/swiftc.log 2>&1
cat out/swiftc.log
[ -x "$test/viewer" ] || exit 1
swiftc -O -o "$test/poke" .github/window-test/poke.swift

sed -i '' 's/from_secs(180)/from_secs(900)/' src/up.rs
sed -i '' 's/"host"/"swiftshader_indirect"/' src/emulator/engine.rs
grep -n swiftshader_indirect src/emulator/engine.rs
python3 - <<'PY'
from pathlib import Path
window = Path("src/emulator/window.rs")
window.write_text(window.read_text().replace("Heard::Line(line) => {\n", "Heard::Line(line) => {\n eprintln!(\"heard {line}\");\n"))
source = Path("macos/viewer.swift").read_text()
start = source.index("    func applicationDidResignActive(")
end = source.index("    func applicationShouldTerminateAfterLastWindowClosed(")
Path("base.swift").write_text(source[:start] + source[end:])
PY
swiftc -O -target "$arch-apple-macos12" -o "$test/viewer-base" base.swift >>out/swiftc.log 2>&1
cargo build --release

export APP=$test/Featherdroid.app
export POKE=$test/poke
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/featherdroid "$APP/Contents/MacOS/featherdroid"
cp "$test/viewer" "$APP/Contents/MacOS/featherdroid-viewer"
sed "s/@VERSION@/0.0.0/" assets/Info.plist >"$APP/Contents/Info.plist"
cp assets/featherdroid.icns "$APP/Contents/Resources/"

codesigner=apple-codesign-0.29.0-$([ "$arch" = arm64 ] && echo aarch64 || echo x86_64)-apple-darwin
curl -fsSL "https://github.com/indygreg/apple-platform-rs/releases/download/apple-codesign%2F0.29.0/$codesigner.tar.gz" | tar -xz -C "$test"
"$test/$codesigner/rcodesign" sign "$APP/Contents/MacOS/featherdroid-viewer"
"$test/$codesigner/rcodesign" sign "$APP"
codesign --verify --deep --strict --verbose=4 "$APP"
"$POKE" trusted

if [ "$arch" = x86_64 ]; then
	sdkmanager=$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager
	yes | "$sdkmanager" --licenses >/dev/null
	yes | "$sdkmanager" "platform-tools" "emulator" "system-images;android-30;google_apis_playstore;x86_64" >/dev/null
	"$ANDROID_HOME/emulator/emulator" -accel-check
	BASE=$test/viewer-base FIXED=$test/viewer CODESIGN=$test/$codesigner/rcodesign sh .github/window-test/focus.sh
fi
for image in out/*.png; do sips -Z 1600 "$image" >/dev/null; done
