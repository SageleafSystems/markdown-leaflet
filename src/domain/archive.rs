// SPDX-License-Identifier: GPL-3.0-or-later
//! Extracting a dropped `.zip` file in place, so its contents can be browsed like any folder.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("Couldn't read “{}”: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("“{}” isn't a valid zip file.", .0.display())]
    Invalid(PathBuf),
    #[error(
        "Couldn't unzip “{}”: a file or folder named “{}” already exists.",
        zip_path.display(), destination.display()
    )]
    DestinationExists {
        zip_path: PathBuf,
        destination: PathBuf,
    },
    #[error("Couldn't write “{}”: {source}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

/// Extracts `zip_path`'s contents into a new sibling folder named after the zip file (its file
/// stem), so dropping `notes.zip` shows a `notes` folder beside it. Refuses to overwrite an
/// existing file or folder at that destination; an entry whose name would escape the destination
/// (absolute, or containing `..`) is skipped rather than followed.
pub fn extract_in_place(zip_path: &Path) -> Result<PathBuf, ArchiveError> {
    let destination = sibling_destination(zip_path);
    if destination.exists() {
        return Err(ArchiveError::DestinationExists {
            zip_path: zip_path.to_path_buf(),
            destination,
        });
    }
    let file = fs::File::open(zip_path).map_err(|source| ArchiveError::Read {
        path: zip_path.to_path_buf(),
        source,
    })?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|_source| ArchiveError::Invalid(zip_path.to_path_buf()))?;
    fs::create_dir_all(&destination).map_err(|source| ArchiveError::Write {
        path: destination.clone(),
        source,
    })?;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|_source| ArchiveError::Invalid(zip_path.to_path_buf()))?;
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        let out_path = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|source| ArchiveError::Write {
                path: out_path.clone(),
                source,
            })?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|source| ArchiveError::Write {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let mut out_file = fs::File::create(&out_path).map_err(|source| ArchiveError::Write {
            path: out_path.clone(),
            source,
        })?;
        io::copy(&mut entry, &mut out_file).map_err(|source| ArchiveError::Write {
            path: out_path.clone(),
            source,
        })?;
    }
    Ok(destination)
}

/// The folder a zip file's contents extract into: its own parent, under its own file stem.
fn sibling_destination(zip_path: &Path) -> PathBuf {
    match zip_path.file_stem() {
        Some(stem) => zip_path.with_file_name(stem),
        None => zip_path.with_extension(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let file = fs::File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, contents) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(contents).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn extracts_files_and_nested_folders_beside_the_zip() {
        let dir = crate::testutil::scratch_dir("archive-extract");
        let zip_path = dir.join("notes.zip");
        write_zip(&zip_path, &[("a.md", b"# a"), ("sub/b.md", b"# b")]);

        let destination = extract_in_place(&zip_path).unwrap();

        assert_eq!(destination, dir.join("notes"));
        assert_eq!(fs::read(destination.join("a.md")).unwrap(), b"# a");
        assert_eq!(fs::read(destination.join("sub/b.md")).unwrap(), b"# b");
    }

    #[test]
    fn refuses_to_overwrite_an_existing_destination() {
        let dir = crate::testutil::scratch_dir("archive-collision");
        let zip_path = dir.join("notes.zip");
        write_zip(&zip_path, &[("a.md", b"# a")]);
        fs::create_dir_all(dir.join("notes")).unwrap();

        let result = extract_in_place(&zip_path);

        assert!(matches!(
            result,
            Err(ArchiveError::DestinationExists { .. })
        ));
    }

    #[test]
    fn reports_a_file_that_is_not_a_zip() {
        let dir = crate::testutil::scratch_dir("archive-invalid");
        let not_a_zip = dir.join("notes.zip");
        fs::write(&not_a_zip, b"not a zip").unwrap();

        let result = extract_in_place(&not_a_zip);

        assert!(matches!(result, Err(ArchiveError::Invalid(_))));
    }
}
