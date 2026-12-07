# OpenDeck Virtual Deck

OpenDeck device plugin: a virtual Stream Deck in a native window (Tauri), e.g. for an HDMI touchscreen.
Shows the keys configured in OpenDeck and sends taps back, so OpenDeck runs the actions.

## Build / install
    cargo build --release          # needs Rust + webkit2gtk-4.1
    cp target/release/virtualdeck org.local.virtualdeck.sdPlugin/bin/
    cp -r org.local.virtualdeck.sdPlugin ~/.config/opendeck/plugins/   # copy, not symlink: OpenDeck refuses icons behind symlinks
Restart OpenDeck, select "Virtual Deck" in the device dropdown.

## Settings
OpenDeck -> Plugins -> Virtual Deck -> Plugin settings: monitor, fullscreen, rows/columns, gap, radius,
background, show on start, Show/Hide deck. Stored in OpenDeck's global plugin settings.

## Focus (KDE)
The fullscreen deck must not steal keyboard focus (macros would type into it). KDE Wayland ignores the GTK
focus hint, so the plugin installs a KWin rule (exact title `VirtualDeck`: no focus, keep above, skip taskbar).
Other desktops: not handled yet (GNOME needs its own solution). Windowed mode is a normal window.
Hide the fullscreen deck via the settings window.
