# Appearance roles

## Rule

Light and dark appearance use the same layout and component states; semantic color roles carry their meaning in either appearance.

## Applies when

The system appearance changes, the user chooses an appearance, or a surface changes state.

## Expected result

- Selection and active controls use the current accent; text and icons on an accent fill use the corresponding on-accent color.
- File, folder, warning, and danger colors remain distinct from selection.
- Theme values and component styles have one implementation home: [`src/ui/theme.rs`](../../src/ui/theme.rs).
