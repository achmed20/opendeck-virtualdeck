# Virtual Deck

Start `./kiosk.sh <x-offset>` for a fullscreen touch UI on the HDMI screen.

## Don't steal focus (KDE Wayland)
`kiosk.sh` installs this rule automatically on first run. Manual steps, if needed:
System Settings -> Window Management -> Window Rules -> Add New:
- Window class (application): Exact Match `virtualdeck`
- Add property "Accept focus": Force **No**
- Add property "Keep above": Force **Yes**
- Add property "Skip taskbar": Force **Yes**

Apply, then restart `kiosk.sh`.

Close the (unfocusable) window with `./kiosk.sh stop`.
