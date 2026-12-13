// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bindings whose keys are a setting of another page: the terminal's and the launcher's of
//! Apps & Autostart ([`RowKind::App`]) and the keys of Screenshots & Clipboard
//! ([`RowKind::Feature`]). Their keys are changed on the Keyboard Shortcuts page only; the setting
//! stays where they are stored, so the command line and earlier settings keep working.
//!
//! Choosing a terminal or launcher takes over the binding that opens it already, so there is
//! never a second one: the user's binding that runs `exec $term` or `exec $menu` as written (also
//! one changed on the page), the one on the default keys among several, else the default keys.
//! Clearing the choice puts the user's binding back on its own keys.
//!
//! Each function returns the settings to store, with their new values; `None` resets one to its
//! default.

use super::edit::{Displaced, without};
use super::listing::{Listing, Row, RowKind};
use super::ours::{self, item_text, resolve};
use crate::apps::launchers::Binding;
use crate::registry::Value;
use crate::sway_config::bindings::keys::{self, Modifiers};
use crate::sway_config::bindings::{DEFAULT_MODE, Keymap, Line};

/// The settings an edit changes, each with its new value; `None` resets it to its default.
pub type Changes = Vec<(&'static str, Option<Value>)>;

/// The key of the setting with the keys of `kind`; `None` for a row whose keys aren't a setting.
pub fn keys_setting(kind: &RowKind) -> Option<&'static str> {
    match kind {
        RowKind::App { key } => Binding::of(key).map(|binding| binding.keys_key),
        RowKind::Feature { key } => Some(key),
        _ => None,
    }
}

/// The keys of `line` as a setting stores them: the main modifier `modifier` as [`keys::MOD`].
pub fn stored_keys(line: &Line, modifier: Modifiers) -> String {
    line.keys
        .split('+')
        .map(|part| {
            if Modifiers::from_name(part) == Some(modifier) {
                keys::MOD
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// The changes that give the binding of the row at `index` the keys `text` (with
/// [`keys::MOD`]). Bindings of Sway Things on those keys go, a change of the user's binding there
/// keeps only its unbind; a binding of the user's there gives way by itself (`--no-warn`).
pub fn rekey(
    listing: &Listing,
    items: &[String],
    index: usize,
    text: &str,
    keymap: Option<&dyn Keymap>,
) -> Changes {
    let Some(row) = listing.rows().get(index) else {
        return Vec::new();
    };
    let Some(setting) = keys_setting(&row.kind) else {
        return Vec::new();
    };
    let line = Line {
        keys: text.to_owned(),
        ..row.line.clone()
    };
    let line = resolve(&line, listing.modifier());
    let mut changes = vec![(setting, Some(Value::Text(text.to_owned())))];
    let after = Displaced::of(listing, &line, keymap, Some(index)).clear(items, None);
    if after != items {
        changes.push((ours::BINDINGS, Some(Value::List(after))));
    }
    changes
}

/// The changes that remove the binding of the row at `index`: for the terminal or launcher, the
/// choice goes ([`clear`]); a key of another page is emptied.
pub fn remove(listing: &Listing, items: &[String], index: usize) -> Changes {
    match listing.rows().get(index).map(|row| &row.kind) {
        Some(RowKind::App { key }) => {
            Binding::of(key).map_or_else(Vec::new, |binding| clear(listing, items, binding))
        }
        Some(RowKind::Feature { key }) => vec![(*key, Some(Value::Text(String::new())))],
        _ => Vec::new(),
    }
}

/// The changes that choose `command` for `binding`; an empty one clears the choice ([`clear`]).
/// Without a choice before, the binding takes
/// over the user's binding of its variable ([`taken_over`]) with its keys, else the default keys;
/// with one (its binding is in `listing`), only the command changes. `items` are those of
/// `shortcuts.bindings`.
pub fn choose(listing: &Listing, items: &[String], binding: Binding, command: &str) -> Changes {
    if command.trim().is_empty() {
        return clear(listing, items, binding);
    }
    let mut changes = vec![(binding.key, Some(Value::Text(command.to_owned())))];
    let chosen = RowKind::App { key: binding.key };
    if listing.rows().iter().any(|row| row.kind == chosen) {
        return changes;
    }
    let Some(row) = taken_over(listing, binding) else {
        changes.push((binding.keys_key, None));
        return changes;
    };
    changes.push((
        binding.keys_key,
        Some(Value::Text(stored_keys(&row.line, listing.modifier()))),
    ));
    // A change of the user's binding keeps only its unbind: the choice binds its keys now.
    if let RowKind::Changed { item, original } = &row.kind {
        let mut items = items.to_vec();
        if let Some(slot) = items.get_mut(*item) {
            *slot = item_text(&original.unbinding());
            changes.push((ours::BINDINGS, Some(Value::List(items))));
        }
    }
    changes
}

/// The changes that clear the choice of `binding`: its command and keys, and the removals of the
/// user's bindings of its variable, so that their config's binding is back on its own keys.
pub fn clear(listing: &Listing, items: &[String], binding: Binding) -> Changes {
    let mut changes = vec![(binding.key, None), (binding.keys_key, None)];
    let removals: Vec<usize> = listing
        .rows()
        .iter()
        .filter(|row| row.mode() == DEFAULT_MODE && runs(&row.source.text, binding.variable))
        .filter_map(|row| match row.kind {
            RowKind::Removed { item } => Some(item),
            _ => None,
        })
        .collect();
    if !removals.is_empty() {
        changes.push((ours::BINDINGS, Some(Value::List(without(items, &removals)))));
    }
    changes
}

/// The row of the binding whose keys are the setting `key`, to show its keys on the setting's
/// page and point to it: its own row; for the terminal or launcher without a choice, the user's
/// binding a choice takes over ([`taken_over`]).
pub fn row_of<'a>(listing: &'a Listing, key: &str) -> Option<&'a Row> {
    listing
        .rows()
        .iter()
        .find(|row| keys_setting(&row.kind) == Some(key))
        .or_else(|| {
            let binding = crate::apps::launchers::BINDINGS
                .into_iter()
                .find(|binding| binding.keys_key == key)?;
            taken_over(listing, binding)
        })
}

/// The binding of the user's that choosing `binding` takes over: of those in effect in the
/// default mode that run its variable as written, the one on the default keys, else the first.
pub fn taken_over(listing: &Listing, binding: Binding) -> Option<&Row> {
    let mut candidates = listing.rows().iter().filter(|row| {
        matches!(row.kind, RowKind::Hand | RowKind::Changed { .. })
            && row.in_effect
            && row.editable()
            && row.mode() == DEFAULT_MODE
            && runs(&row.source.text, binding.variable)
    });
    let default = ours::parse_item(&format!("bindsym {} nop", binding.default_keys))
        .ok()
        .map(|line| resolve(&line, listing.modifier()).identity(None));
    let first = candidates.next()?;
    if default.as_ref() == Some(&first.line.identity(None)) {
        return Some(first);
    }
    Some(
        candidates
            .find(|row| default.as_ref() == Some(&row.line.identity(None)))
            .unwrap_or(first),
    )
}

/// Whether the binding line `text`, as written, runs `variable`: `exec`, its options, then the
/// variable as the program (`bindsym $mod+d exec $menu`).
fn runs(text: &str, variable: &str) -> bool {
    let mut words = text.split_whitespace();
    if !words.any(|word| word.eq_ignore_ascii_case("exec")) {
        return false;
    }
    words
        .find(|word| !word.starts_with("--"))
        .is_some_and(|word| word == variable)
}

#[cfg(test)]
mod tests {
    use super::runs;

    #[test]
    fn a_line_runs_the_variable_it_execs() {
        assert!(runs("bindsym $mod+d exec $menu", "$menu"));
        assert!(runs(
            "bindsym --no-repeat $mod+d exec --no-startup-id $menu",
            "$menu"
        ));
        assert!(runs("bindsym $mod+Return exec $term -e tmux", "$term"));
        assert!(!runs("bindsym $mod+d exec wofi", "$menu"));
        assert!(!runs("bindsym $mod+d exec $menu_other", "$menu"));
        assert!(!runs("bindsym $mod+Return exec foot $term", "$term"));
        assert!(!runs("bindsym $mod+d kill", "$menu"));
    }
}
