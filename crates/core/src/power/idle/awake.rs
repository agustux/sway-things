// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Keeping the computer awake for a while, from the button of swaync's panel: the swayidle Sway
//! Things started runs without its timeouts until it is switched off again or the user logs out.
//!
//! A note in `$XDG_RUNTIME_DIR` says so, which [`super::sync_with`] reads, so a reload of sway or
//! a change of the settings leaves it on.

use std::path::{Path, PathBuf};

use super::{MARKER, SWAYIDLE, Settings, SyncError, sync_with};
use crate::session::process;

/// The note's name in `$XDG_RUNTIME_DIR`.
const NOTE: &str = "sway-things-awake";

/// What the note says when Sway Things ran swayidle as it was switched on.
const RAN: &str = "swayidle ran\n";

/// Where the note is.
fn note() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|dir| !dir.is_empty())
        .map(|dir| Path::new(&dir).join(NOTE))
}

/// Whether the computer is kept awake.
pub fn is_on() -> bool {
    note().is_some_and(|note| note.exists())
}

/// Keeps the computer awake, or no longer. A swayidle Sway Things started is started again
/// without its timeouts, or with them as `settings` say; where it runs none, none is started.
///
/// # Blocking
///
/// Like [`sync_with`].
///
/// # Errors
///
/// Those of [`sync_with`]; [`SyncError::NoSession`] if the note can't be written.
pub fn set(on: bool, settings: impl FnOnce() -> Settings) -> Result<(), SyncError> {
    if on == is_on() {
        return Ok(());
    }
    let note = note().ok_or(SyncError::NoSession)?;
    let ran = if on {
        let runs = !process::marked(SWAYIDLE, MARKER).is_empty();
        std::fs::write(&note, if runs { RAN } else { "" }).map_err(|_| SyncError::NoSession)?;
        runs
    } else {
        let ran = std::fs::read_to_string(&note).is_ok_and(|text| text == RAN);
        std::fs::remove_file(&note).map_err(|_| SyncError::NoSession)?;
        ran
    };
    if ran {
        sync_with(settings, false)?;
    }
    Ok(())
}
