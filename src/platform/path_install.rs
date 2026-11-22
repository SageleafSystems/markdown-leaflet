// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts the running binary on the user's PATH (issues #89, #104) without an installer: a symlink
//! in `~/.local/bin`, plus on Linux a `.desktop` entry and icon so it shows up as an app.
//! Everything is under the home folder, so no privileges are needed. `home` and `exe` are
//! parameters so tests use a scratch folder.

use std::io;
use std::path::{Path, PathBuf};

const NAME: &str = "markdown-leaflet";

/// What `install` wrote, for the confirmation message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The symlink on the PATH.
    pub link: PathBuf,
    /// Desktop entry and icon (Linux only).
    pub extras: Vec<PathBuf>,
}

fn link_path(home: &Path) -> PathBuf {
    home.join(".local/bin").join(NAME)
}

/// True when the PATH link exists and points at `exe`.
pub fn is_installed(home: &Path, exe: &Path) -> bool {
    std::fs::read_link(link_path(home)).is_ok_and(|target| target == exe)
}

/// True when `dir` is one of the folders in the `PATH` value.
pub fn dir_in_path(dir: &Path, path_var: Option<&std::ffi::OsStr>) -> bool {
    path_var.is_some_and(|value| std::env::split_paths(value).any(|entry| entry == dir))
}

pub fn bin_dir(home: &Path) -> PathBuf {
    home.join(".local/bin")
}

#[cfg(unix)]
pub fn install(home: &Path, exe: &Path) -> io::Result<Installed> {
    let link = link_path(home);
    std::fs::create_dir_all(bin_dir(home))?;
    match std::fs::symlink_metadata(&link) {
        Ok(meta) if meta.file_type().is_symlink() => std::fs::remove_file(&link)?,
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!(
                    "{} exists and is not a link; remove it first",
                    link.display()
                ),
            ));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    std::os::unix::fs::symlink(exe, &link)?;
    let extras = linux::install_desktop(home, &link)?;
    Ok(Installed { link, extras })
}

#[cfg(unix)]
pub fn uninstall(home: &Path) -> io::Result<Vec<PathBuf>> {
    let link = link_path(home);
    let mut removed = Vec::new();
    // Only ever remove a symlink; a real file there is somebody else's install (install.sh).
    if std::fs::symlink_metadata(&link).is_ok_and(|meta| meta.file_type().is_symlink()) {
        std::fs::remove_file(&link)?;
        removed.push(link);
    }
    removed.extend(linux::uninstall_desktop(home)?);
    Ok(removed)
}

#[cfg(not(unix))]
pub fn install(_home: &Path, _exe: &Path) -> io::Result<Installed> {
    Err(unsupported())
}

#[cfg(not(unix))]
pub fn uninstall(_home: &Path) -> io::Result<Vec<PathBuf>> {
    Err(unsupported())
}

#[cfg(not(unix))]
fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "adding to PATH is not supported on Windows yet",
    )
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{NAME, io};
    use std::path::{Path, PathBuf};

    const DESKTOP: &str = include_str!("../../assets/linux/markdown-leaflet.desktop");
    const ICON: &[u8] = include_bytes!("../../assets/brand/markdown-leaflet-icon.png");

    fn desktop_path(home: &Path) -> PathBuf {
        home.join(".local/share/applications")
            .join(format!("{NAME}.desktop"))
    }

    fn icon_path(home: &Path) -> PathBuf {
        home.join(".local/share/icons/hicolor/1024x1024/apps")
            .join(format!("{NAME}.png"))
    }

    /// The shipped entry, with `Exec` pointing at the link so it works off-PATH too.
    fn desktop_entry(link: &Path) -> String {
        DESKTOP.replace(
            &format!("Exec={NAME} %f"),
            &format!("Exec=\"{}\" %f", link.display()),
        )
    }

    pub fn install_desktop(home: &Path, link: &Path) -> io::Result<Vec<PathBuf>> {
        let (desktop, icon) = (desktop_path(home), icon_path(home));
        for (path, bytes) in [
            (&desktop, desktop_entry(link).into_bytes()),
            (&icon, ICON.to_vec()),
        ] {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(path, bytes)?;
        }
        Ok(vec![desktop, icon])
    }

    pub fn uninstall_desktop(home: &Path) -> io::Result<Vec<PathBuf>> {
        let mut removed = Vec::new();
        for path in [desktop_path(home), icon_path(home)] {
            match std::fs::remove_file(&path) {
                Ok(()) => removed.push(path),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(removed)
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
mod linux {
    use super::io;
    use std::path::{Path, PathBuf};

    pub fn install_desktop(_: &Path, _: &Path) -> io::Result<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    pub fn uninstall_desktop(_: &Path) -> io::Result<Vec<PathBuf>> {
        Ok(Vec::new())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::testutil::scratch_dir;

    #[test]
    fn install_links_the_binary_and_reports_installed() {
        let home = scratch_dir("pi-install");
        let exe = home.path().join("app/markdown-leaflet");
        let done = install(home.path(), &exe).unwrap();
        assert_eq!(done.link, home.path().join(".local/bin/markdown-leaflet"));
        assert_eq!(std::fs::read_link(&done.link).unwrap(), exe);
        assert!(is_installed(home.path(), &exe));
        assert!(!is_installed(home.path(), &home.path().join("elsewhere")));
    }

    #[test]
    fn reinstall_repoints_a_stale_link() {
        let home = scratch_dir("pi-repoint");
        install(home.path(), &home.path().join("old")).unwrap();
        let new = home.path().join("new");
        install(home.path(), &new).unwrap();
        assert!(is_installed(home.path(), &new));
    }

    #[test]
    fn install_refuses_to_replace_a_real_file() {
        let home = scratch_dir("pi-real");
        let target = bin_dir(home.path()).join("markdown-leaflet");
        std::fs::create_dir_all(bin_dir(home.path())).unwrap();
        std::fs::write(&target, "binary").unwrap();
        let error = install(home.path(), &home.path().join("exe")).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "binary");
    }

    #[test]
    fn uninstall_removes_the_link_but_never_a_real_file() {
        let home = scratch_dir("pi-uninstall");
        let exe = home.path().join("exe");
        install(home.path(), &exe).unwrap();
        assert!(!uninstall(home.path()).unwrap().is_empty());
        assert!(!is_installed(home.path(), &exe));

        let target = bin_dir(home.path()).join("markdown-leaflet");
        std::fs::write(&target, "binary").unwrap();
        uninstall(home.path()).unwrap();
        assert!(target.exists());
    }

    #[test]
    fn path_check_matches_whole_entries() {
        let dir = Path::new("/home/u/.local/bin");
        let value = std::ffi::OsString::from("/usr/bin:/home/u/.local/bin");
        assert!(dir_in_path(dir, Some(&value)));
        assert!(!dir_in_path(
            dir,
            Some(std::ffi::OsStr::new("/home/u/.local/bin2"))
        ));
        assert!(!dir_in_path(dir, None));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_install_writes_a_desktop_entry_that_launches_the_link() {
        let home = scratch_dir("pi-desktop");
        let done = install(home.path(), &home.path().join("exe")).unwrap();
        let entry = std::fs::read_to_string(&done.extras[0]).unwrap();
        assert!(entry.contains(&format!("Exec=\"{}\" %f", done.link.display())));
        assert!(done.extras[1].exists());
        uninstall(home.path()).unwrap();
        assert!(!done.extras[0].exists() && !done.extras[1].exists());
    }
}
