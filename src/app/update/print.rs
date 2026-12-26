// SPDX-License-Identifier: GPL-3.0-or-later
//! `File > Print…` (TASK-023, decision-1): renders the current document to a temporary PDF
//! with `domain::print`, then hands it to the OS through `State::opener` — the same seam
//! `external_link.rs` uses to open a file externally, so the OS's own viewer supplies the
//! actual print dialog and printer picker. `mermaid` fences are drawn off the UI thread first,
//! and the PDF is written when they come back.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::app::{ErrorNotice, Message, State};
use crate::domain::{diagrams, images, print};
use crate::ui::fonts;
use iced::Task;

static NEXT_PRINT_ID: AtomicU64 = AtomicU64::new(0);

fn save_print_pdf(title: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let directory = loop {
        let id = NEXT_PRINT_ID.fetch_add(1, Ordering::Relaxed);
        let directory = std::env::temp_dir().join(format!(
            "markdown-leaflet-print-{}-{id}",
            std::process::id()
        ));
        match std::fs::create_dir(&directory) {
            Ok(()) => break directory,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    let destination = directory.join(format!("{title}.pdf"));
    std::fs::write(&destination, bytes)?;
    Ok(destination)
}

impl State {
    pub(crate) fn print_current_document(&mut self) -> Task<Message> {
        let Some(doc) = self.current_document() else {
            return Task::none();
        };
        let sources: Vec<String> = diagrams::mermaid_sources(&doc.items)
            .into_iter()
            .map(str::to_string)
            .collect();
        if sources.is_empty() {
            self.finish_print(&HashMap::new());
            return Task::none();
        }
        let path = doc.path.clone();
        Task::perform(
            async move {
                // A failed task leaves every fence printing as source.
                tokio::task::spawn_blocking(move || draw_diagrams(sources))
                    .await
                    .unwrap_or_default()
            },
            move |drawn| Message::PrintDiagramsDrawn(path.clone(), drawn),
        )
    }

    /// Prints, unless another document was opened while its diagrams were being drawn.
    pub(crate) fn print_diagrams_drawn(
        &mut self,
        path: &Path,
        drawn: &HashMap<String, print::Diagram>,
    ) -> Task<Message> {
        if self.current_document().is_some_and(|doc| doc.path == path) {
            self.finish_print(drawn);
        }
        Task::none()
    }

    fn finish_print(&mut self, drawn: &HashMap<String, print::Diagram>) {
        let Some(doc) = self.current_document() else {
            return;
        };

        let title = doc.path.file_stem().map_or_else(
            || "Document".to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        );

        // Only images already resolved to a local file are embedded: a remote image that
        // hasn't been fetched into one (or was never allowed to be, per `ImageStore`) falls
        // back to its alt text, same as the preview's own placeholder — see `doc-1`'s scope
        // note on this being a v1 limitation.
        let mut resolved_images = HashMap::new();
        for url in images::image_urls(&doc.items) {
            if let Some(path) = self.images.path(url)
                && let Ok(bytes) = std::fs::read(path)
            {
                resolved_images.insert(url.to_string(), bytes);
            }
        }

        let pdf_bytes = print::render(&title, &doc.items, &resolved_images, drawn);
        let destination = match save_print_pdf(&title, &pdf_bytes) {
            Ok(destination) => destination,
            Err(error) => {
                self.error = Some(ErrorNotice::new(
                    format!("Couldn't prepare “{title}” for printing: {error}"),
                    None,
                ));
                return;
            }
        };
        if let Err(error) = self.opener.open_link(&destination.to_string_lossy()) {
            self.error = Some(ErrorNotice::new(
                format!("Couldn't open “{title}” for printing: {error}"),
                None,
            ));
        }
    }
}

fn draw_diagrams(sources: Vec<String>) -> HashMap<String, print::Diagram> {
    sources
        .into_iter()
        .filter_map(|source| {
            let drawn = print::diagram(&source, &fonts::DIAGRAM_FONTS)?;
            Some((source, drawn))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Mode;
    use crate::domain::document::Document;
    use crate::testutil::{OpenerCall, RecordingOpener};

    fn state_with_document() -> (State, crate::testutil::ScratchDir) {
        let dir = crate::testutil::scratch_dir("print");
        std::fs::write(dir.join("a.md"), "# Title\n\nSome body text.\n").unwrap();
        let mut state = State::blank();
        state.mode = Mode::Folder {
            root: dir.to_path_buf(),
            files: vec![dir.join("a.md")],
            query: String::new(),
            selected: Document::open(dir.join("a.md")).ok(),
        };
        (state, dir)
    }

    #[test]
    fn prints_the_open_document_to_a_pdf_and_hands_it_to_the_opener() {
        let (mut state, _dir) = state_with_document();
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());

        let _ = state.print_current_document();

        assert!(state.error.is_none());
        let calls = opener.calls();
        let [OpenerCall::Link(uri)] = calls.as_slice() else {
            panic!("expected one Link call, got {calls:?}");
        };
        let path = std::path::PathBuf::from(uri);
        assert!(path.ends_with("a.pdf"), "{path:?}");
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn repeated_prints_of_the_same_document_use_distinct_paths() {
        let (mut state, _dir) = state_with_document();
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());

        let _ = state.print_current_document();
        let _ = state.print_current_document();

        let calls = opener.calls();
        let [OpenerCall::Link(first), OpenerCall::Link(second)] = calls.as_slice() else {
            panic!("expected two Link calls, got {calls:?}");
        };
        assert_ne!(first, second);
        for path in [first, second] {
            let path = std::path::Path::new(path);
            assert!(std::fs::read(path).unwrap().starts_with(b"%PDF"));
            let _ = std::fs::remove_dir_all(path.parent().unwrap());
        }
    }

    #[test]
    fn a_document_with_diagrams_prints_once_they_are_drawn() {
        let (mut state, dir) = state_with_document();
        let path = dir.join("a.md");
        std::fs::write(&path, "```mermaid\nflowchart LR\nA --> B\n```\n").unwrap();
        let Mode::Folder { selected, .. } = &mut state.mode else {
            unreachable!()
        };
        *selected = Document::open(path.clone()).ok();
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());

        let _ = state.print_current_document();
        assert!(opener.calls().is_empty());

        let drawn = draw_diagrams(vec!["flowchart LR\nA --> B\n".to_string()]);
        let _ = state.print_diagrams_drawn(&dir.join("other.md"), &drawn);
        assert!(opener.calls().is_empty(), "stale result must not print");

        let _ = state.print_diagrams_drawn(&path, &drawn);
        let calls = opener.calls();
        let [OpenerCall::Link(pdf)] = calls.as_slice() else {
            panic!("expected one Link call, got {calls:?}");
        };
        let _ = std::fs::remove_dir_all(Path::new(pdf).parent().unwrap());
    }

    #[test]
    fn does_nothing_when_nothing_is_open() {
        let mut state = State::blank();
        let opener = RecordingOpener::default();
        state.opener = Box::new(opener.clone());

        let _ = state.print_current_document();

        assert!(opener.calls().is_empty());
    }

    #[test]
    fn surfaces_an_error_notice_when_the_opener_refuses() {
        let (mut state, _dir) = state_with_document();
        state.opener = Box::new(RecordingOpener::failing());

        let _ = state.print_current_document();

        assert!(state.error.is_some());
    }
}
