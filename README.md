# OpenDeck Virtual Deck

An [OpenDeck](https://github.com/nekename/OpenDeck) device plugin that shows a virtual Stream Deck in a native
window, e.g. on an HDMI touchscreen. It displays the keys configured in OpenDeck and sends taps back, so OpenDeck
runs the actions. Supports an infobar (e.g. the Info Clock plugin).

- Three modes: fullscreen, borderless click-through **widget** (left/centre/right), normal window
- Never steals keyboard focus (so macros type into the app you were using)
- Configurable rows/columns, square keys with automatic spacing, gap, radius, background colour and opacity

<!-- screenshot: add docs/screenshot.png and reference it here -->

## Install
**From a release:** download `io.github.achmed20.virtualdeck.sdPlugin.zip` from the Releases page and install it
in OpenDeck (Plugins tab), or unzip it into `~/.config/opendeck/plugins/`.

**From source:** needs Rust and the `webkit2gtk-4.1` + `gtk3` development packages.

    ./install.sh        # builds and copies the plugin to ~/.config/opendeck/plugins
    ./uninstall.sh

Restart OpenDeck, then select **Virtual Deck** in the device dropdown.

## Settings
OpenDeck -> Plugins -> Virtual Deck -> Plugin settings. Mode (fullscreen / widget / window), monitor, rows and
columns, infobar, widget alignment / margin / width, square keys, gap, corner radius, background and opacity.
Settings are stored in OpenDeck's global plugin settings.

## Known limits
- Developed and tested on KDE Plasma (Wayland) only. Fullscreen/widget modes must not steal keyboard focus (macros
  would type into the deck); KDE Wayland ignores the GTK hint, so on start the plugin installs a KWin rule
  (title `VirtualDeck`: no focus, keep above, skip taskbar). GNOME and others: not handled yet.
- GNOME: the Blur my Shell extension can crash gnome-shell (mutter) with the deck window; disable it or exclude
  the `VirtualDeck` window.
- Widget click-through uses a GTK input region; behaviour on other compositors is untested.
- Encoders and touch strips are not supported.

License: GPL-3.0-or-later.
