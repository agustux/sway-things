// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Buttons that do something again or take it back, rows that change their places, choices with a
//! picture, and options that come and go.

use gtk::gdk;
use gtk::prelude::*;
use sway_things_ui::choices;
use sway_things_ui::choices::{previews, side_by_side, width_of};

use super::item::{card, row, section};

/// Choices with one picture and with several.
fn pictures() -> gtk::Box {
    let draw = |names: &'static [(&str, &[&str])]| {
        let titles: Vec<&str> = names.iter().map(|(title, _)| *title).collect();
        let choice = gtk::DropDown::from_strings(&titles);
        choices(&choice);
        let most = names.iter().map(|(_, icons)| icons.len()).max();
        let wide = width_of(most.unwrap_or_default(), 20);
        previews(&choice, wide, move |title| {
            let icons = names.iter().find(|(name, _)| *name == title)?.1;
            let theme = gtk::IconTheme::for_display(&gdk::Display::default()?);
            let icons: Vec<gdk::Paintable> = icons
                .iter()
                .map(|icon| {
                    let direction = gtk::TextDirection::None;
                    let flags = gtk::IconLookupFlags::empty();
                    theme
                        .lookup_icon(icon, &[], 20, 1, direction, flags)
                        .upcast()
                })
                .collect();
            side_by_side(&icons, 20)
        });
        choice
    };
    let one = draw(&[
        ("Folder", &["folder"]),
        ("Text", &["text-x-generic"]),
        ("Without a picture", &[]),
    ]);
    let several = draw(&[
        ("Files", &["folder", "text-x-generic", "user-trash"]),
        ("Places", &["user-home", "user-desktop", "folder"]),
    ]);
    card(&[
        row("Cursor", "A picture before each choice", "", &one),
        row("Icons", "Several of them", "", &several),
    ])
}

/// The sections of the page of the controls.
pub fn sections() -> [gtk::Box; 1] {
    [section("Choices with pictures", &[pictures().upcast_ref()])]
}
