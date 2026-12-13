// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text quoted for a shell: for the commands Sway Things shows, which the user runs in a
//! terminal, and for the lines of config files that a program gives to a shell. Sway Things
//! itself runs no shell.

use std::path::{Path, PathBuf};

/// `text` in single quotes for a shell.
pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// `path` for a POSIX shell: `~/` and the rest where it is in the home directory, quoted where
/// it needs to be.
pub fn path(path: &Path) -> String {
    let quote = |text: &str| {
        let plain = !text.is_empty()
            && text
                .chars()
                .all(|char| char.is_ascii_alphanumeric() || "_./-+,:@%=".contains(char));
        if plain { text.to_owned() } else { quoted(text) }
    };
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match home
        .as_deref()
        .and_then(|home| path.strip_prefix(home).ok())
    {
        Some(relative) => format!("~/{}", quote(&relative.display().to_string())),
        None => quote(&path.display().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_needs_quotes_gets_them() {
        assert_eq!(path(Path::new("/a-b/c.conf")), "/a-b/c.conf");
        assert_eq!(path(Path::new("/a b/c")), "'/a b/c'");
        assert_eq!(path(Path::new("/it's")), "'/it'\\''s'");
        assert_eq!(quoted("$x"), "'$x'");
    }
}
