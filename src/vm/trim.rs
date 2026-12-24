pub const BOOT_COMMANDS: &[&[&str]] = &[&[DISABLE_UNUSED_APPS]];

const DISABLE_UNUSED_APPS: &str = "[ -f /data/local/tmp/featherdroid-trim-1 ] || { for p in \
    com.android.bluetooth com.android.bluetoothmidiservice com.android.se com.android.phone \
    com.android.server.telecom com.android.mms.service com.android.smspush \
    com.android.simappdialog com.android.providers.blockednumber com.android.printspooler \
    com.android.bips com.android.printservice.recommendation com.android.calendar \
    com.android.providers.calendar com.android.contacts com.android.deskclock \
    com.android.camera2 com.android.cameraextensions com.android.gallery3d com.android.music \
    com.android.musicfx com.android.soundpicker com.android.quicksearchbox \
    com.android.localtransport com.android.wallpaperbackup com.android.statementservice \
    com.android.onetimeinitializer com.android.managedprovisioning com.android.dynsystem \
    com.android.egg com.android.dreams.basic com.android.dreams.phototable \
    com.android.wallpaper.livepicker com.android.traceur com.android.bookmarkprovider \
    com.android.htmlviewer com.android.mtp; \
    do pm disable-user --user 0 $p >/dev/null 2>&1; done; \
    touch /data/local/tmp/featherdroid-trim-1; }";
