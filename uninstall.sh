#!/bin/sh
ID=io.github.achmed20.virtualdeck
rm -rf "${1:-$HOME/.config/opendeck/plugins}/$ID.sdPlugin" && echo "Removed. Restart OpenDeck."
