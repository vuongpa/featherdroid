pub const BOOT_COMMANDS: &[&[&str]] = &[&[DISABLE_UNUSED_APPS]];

const DISABLE_UNUSED_APPS: &str = "[ -f /data/local/tmp/featherdroid-game-trim-1 ] || { for p in \
    com.google.android.youtube com.google.android.apps.youtube.music com.google.android.apps.maps \
    com.google.android.apps.photos com.google.android.apps.messaging com.google.android.dialer \
    com.google.android.gm com.google.android.apps.docs com.google.android.videos \
    com.google.android.calendar com.google.android.apps.wellbeing \
    com.google.android.googlequicksearchbox com.google.android.apps.tachyon \
    com.google.android.projection.gearhead com.android.bluetooth com.google.android.ims \
    com.android.service.ims com.android.service.ims.presence com.google.android.apps.wallpaper \
    com.google.android.apps.wallpaper.nexus com.breel.wallpapers18 \
    com.android.wallpaper.livepicker com.android.dreams.basic com.android.egg com.android.dialer \
    com.android.contacts com.android.camera2 com.google.android.deskclock com.android.printspooler \
    com.google.android.printservice.recommendation com.android.bips com.google.android.tts \
    com.google.android.markup com.google.android.feedback com.google.android.soundpicker \
    com.android.musicfx com.google.android.apps.restore com.google.android.apps.pixelmigrate \
    com.android.stk com.android.emergency com.android.cellbroadcastreceiver \
    com.google.android.cellbroadcastreceiver com.android.traceur org.chromium.webview_shell; \
    do pm disable-user --user 0 $p >/dev/null 2>&1; done; \
    touch /data/local/tmp/featherdroid-game-trim-1; }";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_a_game_needs_stay_enabled() {
        for essential in [
            "vending",
            "gms",
            "chrome",
            "webview ",
            "inputmethod",
            "launcher",
        ] {
            assert!(!DISABLE_UNUSED_APPS.contains(essential), "{essential}");
        }
    }
}
