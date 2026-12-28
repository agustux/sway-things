// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The ink and toner levels of a printer: on its line, a small upright bar per supply in its
//! colors, with the levels as the tooltip; in its details, a bar per supply with its name and
//! level as text, which screen readers read too.

use gtk::prelude::*;
use sway_things_core::command::Color;
use sway_things_core::printers::{Level, Marker};
use sway_things_ui::Ink;

use crate::i18n::{msg, tr, trf};
use crate::style;

/// Fills `container` with a line per supply in `markers`, replacing what was there.
pub fn fill(container: &gtk::Box, markers: &[Marker]) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    container.set_visible(!markers.is_empty());
    for marker in markers {
        container.append(&line(marker));
    }
}

/// Fills `container` with a small upright bar per supply in `markers`, replacing what was there;
/// the names and levels are its tooltip.
pub fn fill_compact(container: &gtk::Box, markers: &[Marker]) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    container.set_visible(!markers.is_empty());
    for marker in markers {
        let (colors, level) = ink(marker);
        container.append(&Ink::upright(&colors, level));
    }
    let said: Vec<String> = markers
        .iter()
        .map(|marker| format!("{}: {}", name_of(marker), level_text(marker)))
        .collect();
    container.set_tooltip_text((!said.is_empty()).then(|| said.join("\n")).as_deref());
}

/// The name of a supply, or _Supply_ if it has none.
pub fn name_of(marker: &Marker) -> String {
    if marker.name.is_empty() {
        tr(msg!("Supply")).to_owned()
    } else {
        marker.name.clone()
    }
}

/// The level of `marker` in words: `55 %`, `Some left`, `Unknown`, with `low` or `full` when it
/// needs attention.
pub fn level_text(marker: &Marker) -> String {
    let level = match marker.level {
        Level::Percent(percent) => trf(msg!("{percent} %"), &[("percent", &percent)]),
        // TRANSLATORS: A supply of a printer whose exact level isn't known, but isn't empty.
        Level::SomeLeft => tr(msg!("Some left")).to_owned(),
        // TRANSLATORS: The level of a supply of a printer that isn't known.
        Level::Unknown => tr(msg!("Level unknown")).to_owned(),
    };
    if !marker.needs_attention() {
        return level;
    }
    let attention = if marker.is_waste() {
        // TRANSLATORS: A waste container of a printer that is (almost) full.
        tr(msg!("full"))
    } else {
        // TRANSLATORS: A supply of a printer that is low.
        tr(msg!("low"))
    };
    format!("{level}, {attention}")
}

/// A supply: the bar, its name and its level.
fn line(marker: &Marker) -> gtk::Box {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let (colors, level) = ink(marker);
    line.append(&Ink::lying(&colors, level));
    let text = gtk::Label::new(Some(&format!(
        "{}: {}",
        name_of(marker),
        level_text(marker)
    )));
    text.set_xalign(0.0);
    text.set_ellipsize(gtk::pango::EllipsizeMode::End);
    text.add_css_class(style::DIM);
    line.append(&text);
    line
}

/// The colors of `marker` and how much is left of it, from 0 to 1. Nothing if that isn't known.
fn ink(marker: &Marker) -> (Vec<Color>, Option<f32>) {
    let colors = marker.colors.iter();
    let colors = colors.map(|(red, green, blue)| Color::rgb(*red, *green, *blue));
    let level = match marker.level {
        Level::Percent(percent) => Some(f32::from(percent) / 100.0),
        Level::SomeLeft => Some(0.5),
        Level::Unknown => None,
    };
    (colors.collect(), level)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker(kind: &str, level: Level) -> Marker {
        Marker {
            name: "Black".to_owned(),
            kind: kind.to_owned(),
            colors: Vec::new(),
            level,
            low: 10,
            high: 90,
        }
    }

    #[test]
    fn levels_are_said_in_words() {
        assert_eq!(level_text(&marker("toner", Level::Percent(55))), "55 %");
        assert_eq!(level_text(&marker("toner", Level::Percent(5))), "5 %, low");
        assert_eq!(
            level_text(&marker("waste-toner", Level::Percent(95))),
            "95 %, full"
        );
        assert_eq!(level_text(&marker("ink", Level::SomeLeft)), "Some left");
        assert_eq!(level_text(&marker("ink", Level::Unknown)), "Level unknown");
    }
}
