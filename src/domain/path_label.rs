// SPDX-License-Identifier: GPL-3.0-or-later
//! How a folder's path is written where space is short.

use std::path::{Component, MAIN_SEPARATOR_STR, Path};

/// `path` written from longest to shortest, for the first form that fits: whole (home as `~`),
/// then with more of its middle replaced by `..`, ending at the folder's own name. The first
/// and last parts stay longest because they say which tree it is and which folder.
pub fn forms(path: &Path, home: Option<&Path>) -> Vec<String> {
    let in_home = home.and_then(|home| path.strip_prefix(home).ok());
    let rest = in_home.unwrap_or(path);
    let mut anchor = String::new();
    let mut names = Vec::new();
    for component in rest.components() {
        match component {
            Component::Prefix(prefix) => anchor.push_str(&prefix.as_os_str().to_string_lossy()),
            Component::RootDir => anchor.push_str(MAIN_SEPARATOR_STR),
            other => names.push(other.as_os_str().to_string_lossy().into_owned()),
        }
    }
    // What always leads a shortened form: `~`, or the root and its first folder.
    let head = if in_home.is_some() {
        "~".to_string()
    } else if names.len() > 1 {
        anchor + &names.remove(0)
    } else {
        anchor
    };
    let join = |parts: &[&str]| {
        let mut joined = String::new();
        for part in parts.iter().filter(|part| !part.is_empty()) {
            if !joined.is_empty() && !joined.ends_with(MAIN_SEPARATOR_STR) {
                joined.push_str(MAIN_SEPARATOR_STR);
            }
            joined.push_str(part);
        }
        joined
    };
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut forms = vec![join(&[&[head.as_str()], names.as_slice()].concat())];
    for hidden in 1..names.len() {
        forms.push(join(&[&[head.as_str(), ".."], &names[hidden..]].concat()));
    }
    if let Some(name) = names.last() {
        forms.push((*name).to_string());
    }
    forms.dedup();
    forms
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected forms are written with `/`; Windows joins with `\`.
    fn expect(forms: &[&str]) -> Vec<String> {
        forms
            .iter()
            .map(|form| form.replace('/', MAIN_SEPARATOR_STR))
            .collect()
    }

    fn home() -> &'static Path {
        Path::new("/home/sam")
    }

    #[test]
    fn a_folder_under_home_keeps_the_tilde_and_its_name_as_the_middle_goes() {
        assert_eq!(
            forms(Path::new("/home/sam/code/org/notes"), Some(home())),
            expect(&["~/code/org/notes", "~/../org/notes", "~/../notes", "notes"])
        );
    }

    #[test]
    fn a_folder_outside_home_keeps_its_first_folder() {
        assert_eq!(
            forms(Path::new("/srv/shared/team/docs"), Some(home())),
            expect(&[
                "/srv/shared/team/docs",
                "/srv/../team/docs",
                "/srv/../docs",
                "docs"
            ])
        );
    }

    #[test]
    fn short_paths_have_nothing_to_hide() {
        assert_eq!(forms(home(), Some(home())), expect(&["~"]));
        assert_eq!(
            forms(Path::new("/home/sam/notes"), Some(home())),
            expect(&["~/notes", "notes"])
        );
        assert_eq!(forms(Path::new("/"), None), expect(&["/"]));
        assert_eq!(forms(Path::new("/tmp"), None), expect(&["/tmp", "tmp"]));
    }
}
