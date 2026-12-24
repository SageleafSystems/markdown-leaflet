# Document metadata

## Rule

A valid frontmatter block supplies document metadata without becoming rendered body content. The
reader can ask to see it, as written, above the preview.

## Applies when

An opened Markdown file starts with a frontmatter block.

## Expected result

- A valid `title` becomes the display title; otherwise the filename is used.
- The Details panel shows parsed fields. Body statistics exclude valid frontmatter.
- Copy and Select All still include the original file text.

## Exceptions

Invalid frontmatter remains visible as Markdown and does not block the document. It is not shown as parsed metadata. See [`src/domain/document.rs`](../../src/domain/document.rs) for parsing behavior.
