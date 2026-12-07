# Marketplace submission (manual steps)

1. Create https://github.com/achmed20/opendeck-virtualdeck and push this repo.
2. Repo settings: add topic `openaction`; set the sidebar description to exactly:
   `Virtual Stream Deck for OpenDeck in a native window, e.g. on a touchscreen (Linux)`
3. `git tag v0.1.0 && git push origin v0.1.0` -> the release workflow attaches
   `io.github.achmed20.virtualdeck.sdPlugin.zip`. Check it is on the latest release, and that OpenDeck installs it.
4. Fork https://github.com/OpenActionAPI/plugins, then:
   - add `catalogue-entry.json` to `catalogue.json` in the "Native OpenAction plugins" section,
     sorted alphabetically by repository URL;
   - copy `io.github.achmed20.virtualdeck.png` to `icons/`.
5. Open a PR. CI (`validate_submission.py`) checks topic, description, manifest name/author, release zip, icon.
