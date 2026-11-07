# Product roadmap

Working list for the next iterations, ordered by user impact. Revisit the order after trying the app with real Markdown folders.

## Next

1. **Responsive toolbar (implemented; visual check pending).** Keep Open, the current document, search, and document actions usable when the window is narrow. Check both light and dark appearances on a real display.
2. **Recent files and folders (implemented).** Show a short recent list on the welcome screen and in the Open menu. Reopening an item should restore the useful context, including the selected file in a folder.
3. **Keyboard navigation (implemented).** Add shortcuts for opening files and folders, focus search from the folder view, and let arrow keys move through the file list. Show shortcuts in the interface where they help discovery.
4. **Folder refresh (implemented).** Reflect added, removed, and renamed Markdown files in an open folder without requiring the user to reopen it. Keep the current selection when its file still exists.

## After that

5. **Better folder navigation (implemented).** Group files by relative folder with collapsible groups. Filtering by filename or relative path temporarily shows matching files across all groups.
6. **Reliable heading jumps (implemented).** Locate the rendered heading and scroll to its measured position, including in documents with large code blocks or uneven section lengths.
7. **Clearer recovery from errors (implemented).** Explain which file or action failed and offer a useful next step; keep other open content available when possible.

## Validation

- Try the main flows on a real display at narrow and wide window sizes, in both themes.
- Use a folder with duplicate filenames, nested paths, and hundreds of Markdown files to judge navigation and search speed.
