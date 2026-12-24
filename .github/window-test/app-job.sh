set -ux
root=$PWD
mkdir -p out "$RUNNER_TEMP/it" "$RUNNER_TEMP/test"
exec >"$root/out/job.log" 2>&1
sw_vers
sysctl kern.hv_support
unzip -q dist/Featherdroid-macos-arm64.zip -d "$RUNNER_TEMP/it"
arm=$RUNNER_TEMP/it/Featherdroid.app
codesign --verify --deep --strict --verbose=4 "$arm"
for binary in "$arm"/Contents/MacOS/*; do
	ls -l "$binary"
	lipo -archs "$binary"
	codesign -dv "$binary"
	otool -l "$binary" | grep -A4 LC_BUILD_VERSION
done

cargo build --release
swiftc -O -target x86_64-apple-macos12 -o "$RUNNER_TEMP/test/viewer" macos/viewer.swift
swiftc -O -o "$RUNNER_TEMP/test/poke" .github/window-test/poke.swift
export APP=$RUNNER_TEMP/test/Featherdroid.app
export POKE=$RUNNER_TEMP/test/poke
cp -R "$arm" "$APP"
cp target/release/featherdroid "$APP/Contents/MacOS/featherdroid"
cp "$RUNNER_TEMP/test/viewer" "$APP/Contents/MacOS/featherdroid-viewer"
codesign --force --sign - "$APP/Contents/MacOS/featherdroid-viewer"
codesign --force --sign - "$APP"
"$POKE" trusted

sh .github/window-test/frames-test.sh

sdkmanager=$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager
yes | "$sdkmanager" --licenses >/dev/null
yes | "$sdkmanager" "platform-tools" "emulator" "system-images;android-30;google_apis_playstore;x86_64" >/dev/null
echo "ANDROID_HOME=$ANDROID_HOME"
ls -d "$HOME/Library/Android/sdk"
"$ANDROID_HOME/emulator/emulator" -accel-check

sh .github/window-test/drive.sh
for image in out/*.png; do sips -Z 1600 "$image" >/dev/null; done
