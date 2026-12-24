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

log "open the app"
open "$APP"
sleep 4
shot 01-starting
sleep 6
shot 02-starting-later
if ! booted; then
	shot 03-boot-failed
	procs "boot failed"
	keep_logs boot-failed
	"$POKE" key 36
	stopped
	log "open the app again after the failed first boot"
	open "$APP"
	sleep 5
	if ! booted; then
		shot 03-boot-failed-again
		keep_logs boot-failed-again
		exit 0
	fi
fi
sleep 60
shot 04-booted
procs "booted"
log "window $(window)"
"$ADB" version >>"$OUT/drive.log"
"$HOME/Library/Android/sdk/emulator/emulator" -version 2>&1 | head -1 >>"$OUT/drive.log"

adb_ shell am start -a android.settings.SETTINGS >/dev/null
sleep 24
shot 05-settings
"$POKE" scroll $(at 320 250) -20
sleep 9
shot 06-scrolled
toolbar Home
sleep 12
shot 07-home
adb_ shell am start -a android.settings.SETTINGS >/dev/null
sleep 15
click 320 130
sleep 15
shot 08-tapped
toolbar Back
sleep 12
shot 09-back
toolbar "Recent Apps"
sleep 12
shot 10-recents
"$POKE" key 53
sleep 9
shot 11-escape

field() {
	adb_ shell uiautomator dump /data/local/tmp/ui.xml >/dev/null
	log "field $1: $(adb_ shell cat /data/local/tmp/ui.xml | tr '<' '\n' | grep 'class="android.widget.EditText"' | grep -o ' text="[^"]*"')"
}

keys_during() {
	name=$1
	shift
	adb_ shell 'rm -f /data/local/tmp/keys.txt'
	"$ADB" -s emulator-5580 shell 'getevent -l > /data/local/tmp/keys.txt' &
	recorder=$!
	sleep 9
	"$@"
	sleep 12
	kill "$recorder"
	log "keys $name: $(adb_ shell cat /data/local/tmp/keys.txt | awk '/EV_KEY/ && /DOWN/ { sub("KEY_", "", $(NF-1)); printf "%s ", $(NF-1) }')"
}

search() {
	toolbar Home
	sleep 6
	adb_ shell am force-stop com.google.android.settings.intelligence >/dev/null
	adb_ shell am force-stop com.android.settings.intelligence >/dev/null
	adb_ shell am start -a android.settings.APP_SEARCH_SETTINGS >/dev/null
	sleep 24
}

search
shot 12-search
keys_during typed "$POKE" type 'hello big world a\b !? end'
field typed
shot 13-typed
keys_during erase "$POKE" key 51
field "after delete"
search
printf 'hello big world a\\b pasted' | pbcopy
keys_during pasted "$POKE" key 9 cmd
field pasted
shot 14-pasted
"$POKE" key 36
sleep 9
shot 15-enter

toolbar "Screenshot to Desktop"
sleep 18
shot 16-screenshot-taken
ls -l "$HOME/Desktop" >>"$OUT/drive.log" 2>&1
cp "$HOME/Desktop/Featherdroid "*.png "$OUT/17-desktop-file.png" 2>/dev/null

toolbar Home
sleep 9
toolbar "Full Screen"
sleep 12
shot 18-fullscreen
"$POKE" key 3 cmd ctrl
sleep 12
procs "idle on the home screen"

log "open the app again while it runs"
before=$(qemu)
open "$APP"
sleep 24
shot 19-opened-twice
procs "opened twice"
log "qemu before $before after $(qemu)"

log "close the window"
"$POKE" key 13 cmd
sleep 6
shot 20-window-closed
stopped
keep_logs first-session

log "second start, from the saved snapshot"
open "$APP"
sleep 15
shot 21-second-start
booted
sleep 15
shot 22-second-booted
procs "second start"

log "kill the launcher, the window must follow and Android stay"
before=$(qemu)
kill -9 "$(launcher)"
sleep 15
log "after launcher kill: viewer=$(viewer) qemu=$(qemu)"
open "$APP"
sleep 15
shot 23-reattached
log "reattach: qemu before $before after $(qemu)"
"$POKE" key 13 cmd
stopped
keep_logs reattach

log "an emulator with its own window is already running"
"$APP/Contents/MacOS/featherdroid" up --game >>"$OUT/drive.log" 2>&1
sleep 10
shot 24-old-google-window
before=$(qemu)
open "$APP"
sleep 15
booted
sleep 15
shot 25-restarted-in-own-window
log "restart: qemu before $before after $(qemu)"
procs "restarted"

log "quit while booting"
"$POKE" key 12 cmd
stopped
open "$APP"
sleep 9
"$POKE" key 12 cmd
sleep 3
shot 26-quit-while-booting
stopped

log "the emulator dies"
open "$APP"
sleep 24
booted
sleep 10
kill -9 "$(qemu)"
sleep 24
shot 27-emulator-died
procs "emulator died"
"$POKE" key 36
stopped

log "the viewer dies"
open "$APP"
sleep 24
booted
sleep 10
kill -9 "$(viewer)"
sleep 45
shot 28-viewer-died
procs "viewer died"
"$POKE" key 36
stopped
keep_logs last
