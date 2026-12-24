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

session focus-1
session focus-2
session focus-3
