# Product roadmap

This is a working list. Feedback from people using the first source release will set the order.

## Before the first public release

- Verify file and folder opening, search, navigation, outline jumps, reload, and error recovery on a real Linux and macOS display.
- Check narrow windows and both system appearances. Capture a representative screenshot for the README.
- Confirm the license, code and icon ownership, and a private security reporting route.
- Review the exact public snapshot and create a fresh one-commit history.

## Platform packaging

- Release a Linux AppImage with a desktop launcher and the new app icon; test launching and opening Markdown files on a clean Linux desktop.
- Sign a macOS `.app` with a Developer ID, notarize the `.dmg`, and attach it to releases. `scripts/bundle-macos.sh` builds the `.app` and `.dmg` with the `.icns` icon; Dock and Finder appearance still need a visual check.

## Possible next improvements

- Make folder scanning and search responsive with large directory trees.
- Show clearer feedback for unreadable folders and failed recent-item persistence.
- Add keyboard help and improve accessibility of navigation controls.
