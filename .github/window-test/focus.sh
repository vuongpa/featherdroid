. "$(dirname "$0")/common.sh"
ADB=$HOME/Library/Android/sdk/platform-tools/adb
STATE=$HOME/.local/share/featherdroid

adb_() { "$ADB" -s emulator-5580 "$@" 2>&1; }
qemu() { pgrep -f 'qemu-system.*-avd featherdroid' | head -1; }
launcher() { pgrep -f 'MacOS/featherdroid launch' | head -1; }
viewer() { pgrep -f 'MacOS/featherdroid-viewer videmulator' | head -1; }

procs() {
	log "processes ($1)"
	ps -axo pid,ppid,rss,%cpu,args | grep -E '[f]eatherdroid|[q]emu-system' | cut -c1-260 >>"$OUT/drive.log"
}

booted() {
	for i in $(seq 180); do
		[ "$(adb_ shell 'getprop sys.boot_completed; ls /data/local/tmp/featherdroid-game-trim-1' | tr '\n' ' ')" = "1 /data/local/tmp/featherdroid-game-trim-1 " ] && log "booted after $i tries, $(python3 "$HERE/probe.py")" && return 0
		if [ "$i" -gt 6 ] && [ -z "$(qemu)" ]; then return 1; fi
		"$POKE" windows | grep -q UserNotificationCenter && "$POKE" click 900 394
		[ $((i % 6)) = 0 ] && log "$(python3 "$HERE/probe.py")"
		[ $((i % 24)) = 0 ] && shot "boot-$((i / 24))"
		sleep 5
	done
	return 1
}

stopped() {
	for i in $(seq 90); do
		[ -z "$(qemu)$(launcher)$(viewer)" ] && log "everything stopped after ${i}s" && return 0
		sleep 1
	done
	procs "still running after 90s"
}

keep_logs() {
	cp "$STATE/launcher.log" "$OUT/$1.launcher.log" 2>/dev/null
	tail -n 150 "$STATE/emulator.log" >"$OUT/$1.emulator.log" 2>/dev/null
}

front() { lsappinfo info -only name "$(lsappinfo front)" | sed 's/.*=//'; }

install() {
	cp "$1" "$APP/Contents/MacOS/featherdroid-viewer"
	"$CODESIGN" sign "$APP/Contents/MacOS/featherdroid-viewer" >/dev/null 2>&1
	"$CODESIGN" sign "$APP" >/dev/null 2>&1
}

quit_all() {
	for i in $(seq 40); do
		[ -z "$(qemu)$(launcher)$(viewer)" ] && log "$1 everything stopped after ${i}s" && return 0
		sleep 1
	done
	procs "$1 still running"
	shot "$1-stuck"
	"$POKE" key 36
	stopped
}

session() {
	open "$APP"
	at=0
	for t in 3 6 10 15 22 30 45; do
		sleep $((t - at))
		at=$t
		"$POKE" windows | grep -q UserNotificationCenter && "$POKE" click 900 394 && log "$1 dismissed a system dialog"
		log "$1 t=$t front=$(front)"
	done
	shot "$1"
	"$POKE" key 12 cmd
	sleep 3
	quit_all "$1"
	keep_logs "$1"
}

install "$BASE"
session base-fresh
session base-snapshot
session base-again
install "$FIXED"
session fixed-1
session fixed-2
session fixed-3
install "$BASE"
launchctl setenv QT_MAC_DISABLE_FOREGROUND_APPLICATION_TRANSFORM 1
session env-1
session env-2
launchctl unsetenv QT_MAC_DISABLE_FOREGROUND_APPLICATION_TRANSFORM

field() {
	adb_ shell uiautomator dump /data/local/tmp/ui.xml >/dev/null
	printf '%s field %s: %s\n' "$(date +%H:%M:%S)" "$1" "$(adb_ shell cat /data/local/tmp/ui.xml | tr '<' '\n' | grep 'class="android.widget.EditText"' | grep -o ' text="[^"]*"')" >>"$OUT/drive.log"
}

install "$FIXED"
open "$APP"
sleep 5
if ! booted; then
	"$POKE" key 36
	stopped
	open "$APP"
	sleep 5
	booted || { keep_logs paste-boot-failed; exit 0; }
fi
sleep 60
log "booted front=$(front)"
adb_ shell am start -a android.settings.APP_SEARCH_SETTINGS >/dev/null
sleep 30
"$POKE" type 'ab'
sleep 12
field "typed ab"
printf 'cd' | pbcopy
"$POKE" key 9 cmd
sleep 12
field "pasted cd"
printf ' hello big world a\\b pasted' | pbcopy
"$POKE" key 9 cmd
sleep 20
field "pasted long"
shot paste
printf 'auth %s\nevent text \\u0020direct\\u0020console\nquit\n' "$(cat "$HOME/.emulator_console_auth_token")" | nc 127.0.0.1 5580 >>"$OUT/drive.log" 2>&1
sleep 20
field "after direct console"
log "before quit front=$(front)"
"$POKE" key 12 cmd
sleep 3
quit_all paste
keep_logs paste
