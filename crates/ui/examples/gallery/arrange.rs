// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Buttons that do something again or take it back, rows that change their places, choices with a
//! picture, and options that come and go.

use std::cell::Cell;

use gtk::prelude::*;
use gtk::{gdk, glib};
use sway_things_ui::choices::{previews, side_by_side, width_of};
use sway_things_ui::{Pages, Segments, Slider, Switch, choices};

use super::item::{card, label, row, section};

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

/// Values that are longer and shorter than the handle of a slider.
fn numbers() -> gtk::Box {
    let slider = |high: f64, value: f64, unit: &'static str| {
        let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, high, 1.0);
        scale.set_width_request(260);
        scale.set_value(value);
        Slider::new(&scale, move |value| format!("{value:.0}{unit}"))
    };
    card(&[
        row("Opacity", "", "", &slider(100.0, 100.0, " %")),
        row("Delay", "", "", &slider(2000.0, 600.0, " ms")),
        row("Gap", "", "", &slider(20.0, 4.0, "")),
    ])
}

/// Tabs for things that come and go, more than there is room for: the others are in the menu at the
/// end. The page stays the same, only what it says changes.
pub fn many_tabs() -> gtk::Box {
    let names = [
        "All",
        "Laptop keyboard",
        "Extra buttons",
        "Logitech K380",
        "Keyboard with quite a long name",
        "Keypad",
        "Remote control",
        "Sleep button",
        "Video bus",
    ];
    let tabs = Segments::tabs(&names[..1]);
    tabs.set_more("More");
    tabs.set_names(&names, 0);
    let text = label("All", "st-dim");
    text.set_xalign(0.0);
    text.set_margin_top(12);
    let pages = Pages::new(&[text.upcast_ref()]);
    let before = Cell::new(0);
    tabs.connect_picked(glib::clone!(
        #[weak]
        pages,
        move |_, index| {
            let forward = index > before.replace(index);
            pages.renew(forward, || text.set_text(names[index as usize]));
        }
    ));
    let whole = gtk::Box::new(gtk::Orientation::Vertical, 0);
    whole.set_halign(gtk::Align::Start);
    whole.set_size_request(480, -1);
    whole.append(&tabs);
    whole.append(&pages);
    whole
}

/// An option that comes and goes, such as a mode that only the device can choose.
fn comes_and_goes() -> gtk::Box {
    let steps = Segments::new(&["Off", "Auto", "1", "2"]);
    steps.offer(1, false);
    let switch = Switch::new();
    switch.connect_active_notify(glib::clone!(
        #[weak]
        steps,
        move |switch| {
            steps.offer(1, switch.active());
            steps.show(Some(usize::from(switch.active())));
        }
    ));
    card(&[
        row("Keyboard light", "", "", &steps),
        row("Auto", "As if it was chosen on the keyboard", "", &switch),
    ])
}

/// The sections of the page of the controls.
pub fn sections() -> [gtk::Box; 3] {
    [
        section(
            "An option that comes and goes",
            &[comes_and_goes().upcast_ref()],
        ),
        section("Choices with pictures", &[pictures().upcast_ref()]),
        section("Long and short values", &[numbers().upcast_ref()]),
    ]
}
