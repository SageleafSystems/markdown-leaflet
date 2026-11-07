# Desktop release check

Run this on a real Linux desktop and a real macOS desktop before describing either as verified. Record the OS version, Rust version, result, and any screenshot or issue link. Use a disposable folder so reload and delete tests cannot affect personal notes.

1. Build and launch with `cargo run --locked -- path/to/test-folder`. Confirm the window opens, the folder appears, and a nested Markdown file can be selected.
2. Open a Markdown file with the file dialog and with a path argument. Check headings, code blocks, links, the outline, and heading jumps.
3. Open a folder through the dialog. Expand and collapse nested folders, search by filename and relative path, and use the arrow keys to move through visible files.
4. Edit the selected Markdown file externally. Confirm its content updates. Add and remove a Markdown file in the open folder and confirm the list updates.
5. Open a missing recent path and an unreadable or removed file. Confirm the error explains the problem and the app remains usable.
6. Resize the window narrowly. Check the toolbar, sidebar, search field, inspector, and document remain reachable.
7. Restart once in light appearance and once in dark appearance. Check text contrast, focus visibility, and icon legibility.
8. Try Open With using an editor installed on that machine. Check Share copies the raw Markdown source. Verify the documented shortcuts, including quit.

Capture one screenshot with a sample document that contains no private data, and add it to the README when both platforms have been checked. Report any unverified step rather than silently treating it as passed.
