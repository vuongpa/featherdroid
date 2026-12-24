. "$(dirname "$0")/common.sh"
viewer="$APP/Contents/MacOS/featherdroid-viewer"

python3 "$HERE/frames.py" 8 90 &
frames=$!
sleep 1
(sleep 85 | "$viewer" videmulator5580 640 360 >"$OUT/frames-events.txt"; echo "viewer exit $?" >>"$OUT/drive.log") &
sleep 4
shot f1-waiting
sleep 8
shot f2-frame
log "window $(window)"

expect() {
	log "--- $1"
	echo "--- $1" >>"$OUT/frames-events.txt.marks"
	sleep 1
	log "events: $(tail -n "${2:-4}" "$OUT/frames-events.txt" | tr '\n' ';')"
}

click 320 180
expect "click at 320,180"
click 2 2
expect "click top left 2,2"
click 637 357
expect "click bottom right 637,357"
"$POKE" drag $(at 100 100) $(at 300 200)
expect "drag 100,100 to 300,200" 6
"$POKE" scroll $(at 320 180) -20
expect "scroll up 20px" 6
"$POKE" type 'ab !\z'
expect "type ab !\\z" 8
"$POKE" key 53
"$POKE" key 36
"$POKE" key 51
"$POKE" key 48
expect "esc return delete tab"
printf 'pasted words\nsecond' | pbcopy
"$POKE" key 9 cmd
expect "paste two lines"
for name in Back Home "Recent Apps" "Screenshot to Desktop"; do
	toolbar "$name"
done
expect "toolbar buttons"

set -- $(window)
log "before resize $*"
"$POKE" drag $(($1 + $3 - 2)) $(($2 + $4 - 2)) $(($1 + $3 - 300)) $(($2 + $4 - 60))
sleep 2
log "after resize $(window)"
shot f3-resized
click 320 180
expect "click centre after resize"

toolbar "Full Screen"
sleep 4
shot f4-fullscreen
"$POKE" move 500 400
sleep 2
shot f5-fullscreen-resting
"$POKE" click $("$POKE" trusted | python3 -c 'import re,sys; n=[float(x) for x in re.findall(r"[0-9.]+", sys.stdin.read())]; print(int(n[2]/2), int(n[3]/2))')
expect "click centre in full screen"
"$POKE" key 3 cmd ctrl
sleep 4
shot f6-windowed-again

"$POKE" key 13 cmd
sleep 3
log "viewer after close: $(pgrep -f 'featherdroid-viewer videmulator' || echo gone)"
kill "$frames" 2>/dev/null

python3 "$HERE/frames.py" 0 60 &
frames=$!
sleep 2
"$viewer" --discard videmulator5580
log "discard exit $?, segment afterwards: $(python3 -c 'import _posixshmem,os
try:
    _posixshmem.shm_open("videmulator5580", os.O_RDONLY, mode=0)
    print("still there")
except FileNotFoundError:
    print("gone")')"
kill "$frames" 2>/dev/null
