HERE=$(cd "$(dirname "$0")" && pwd)
OUT=$PWD/out
BUNDLE_ID=io.github.vuongpa.featherdroid
mkdir -p "$OUT"

log() {
	echo "$(date +%H:%M:%S) $*" | tee -a "$OUT/drive.log"
}

shot() {
	screencapture -x "$OUT/$1.png"
	"$POKE" windows >"$OUT/$1.windows.txt"
	log "shot $1"
}

window() {
	"$POKE" windows | awk -F'|' '$1 ~ /^(Featherdroid|featherdroid-viewer) *$/ && $3 ~ /layer 0 / { split($4, b, " "); if (b[3] > 300) { print b[1], b[2], b[3], b[4]; exit } }'
}

at() {
	echo "$(window) $1 $2" | awk '{ s = $3 / 640; printf "%d %d", $1 + $5 * s, $2 + $4 - $3 * 9 / 16 + $6 * s }'
}

click() {
	"$POKE" click $(at "$1" "$2")
}

toolbar() {
	osascript -e "tell application \"System Events\" to tell (first process whose bundle identifier is \"$BUNDLE_ID\" and background only is false) to click (first button of toolbar 1 of window 1 whose description is \"$1\")" >>"$OUT/drive.log" 2>&1
	log "toolbar $1 -> $?"
}
