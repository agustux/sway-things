// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a page shows in place of its content: the library's [`Empty`] with a text whose paths and
//! commands are in monospace, and with a command to copy.

use gtk::prelude::*;
use sway_things_ui::Empty;

use sway_things_core::shell::Snippet;

use crate::i18n::{Rich, msg, tr};

/// The icon `icon`, `title` and an explanation.
pub fn new(icon: &str, title: &str, text: impl Into<Rich>) -> Empty {
    let empty = Empty::default();
    set(&empty, icon, title, text);
    empty
}

/// Shows another icon, title and explanation in `empty`.
pub fn set(empty: &Empty, icon: &str, title: &str, text: impl Into<Rich>) {
    empty.set(icon, title);
    super::verbatim::set(empty.text(), text);
}

/// For what failed: `title` and `text`, which says why.
pub fn failed(title: &str, text: impl Into<Rich>) -> Empty {
    let empty = Empty::failed(title);
    super::verbatim::set(empty.text(), text);
    empty
}

/// For a page that isn't built yet.
pub fn unbuilt() -> Empty {
    new(
        "emblem-system-symbolic",
        tr(msg!("Not built yet")),
        tr(msg!(
            "This page is planned for a later version of Sway Things"
        )),
    )
}

/// Adds `command`, to copy and run in a terminal, below the text: for a page that shows something
/// once the user ran it.
pub fn add_command(empty: &Empty, command: &str) {
    empty.append(super::CopyBlock::command(command).widget());
}

/// Adds `snippet`, a command to run or lines for a config file, below the text, as
/// [`add_command`] does.
pub fn add_snippet(empty: &Empty, snippet: &Snippet) {
    empty.append(super::CopyBlock::of(snippet).widget());
}

/// Shows `empty` in `slot` instead of what it holds. One there that says the same stays, so a page
/// that looks again every few seconds doesn't take the focus or the _Copied_ from its copy button.
/// Whether `slot` changed.
pub fn replace_in(empty: &Empty, slot: &gtk::Box) -> bool {
    let says = |empty: &Empty| (empty.icon(), super::list::labels_in(empty.upcast_ref()));
    let old = slot.first_child().and_downcast::<Empty>();
    if old.is_some_and(|old| says(&old) == says(empty)) {
        return false;
    }
    while let Some(child) = slot.first_child() {
        slot.remove(&child);
    }
    empty.set_hexpand(true);
    slot.append(empty);
    true
}
