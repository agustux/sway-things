// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pages as full as those of the app, to judge how one takes the place of another. Next to each
//! other in the sidebar they look different, as in the app.

use gtk::prelude::*;
use sway_things_ui::{Segments, Switch, WaitButton};

use super::item::{add_badge, badge, card, content, label, row, section};
use super::{controls, page, pickers};

/// What a page of the app says about itself.
const ABOUT: &str = "What this page changes, in one sentence that is as long as most of them are";

fn header(name: &str) -> gtk::Box {
    let texts = gtk::Box::new(gtk::Orientation::Vertical, 4);
    texts.set_hexpand(true);
    texts.append(&label(name, "st-title"));
    texts.append(&label(ABOUT, "st-dim"));
    let reset = gtk::Button::with_label("Reset Page");
    reset.set_valign(gtk::Align::Start);
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    header.append(&texts);
    header.append(&reset);
    header
}

/// Rows with a switch, some of them on and one with a badge.
fn switches(rows: &[(&str, &str)]) -> gtk::Box {
    let rows: Vec<gtk::Box> = rows
        .iter()
        .enumerate()
        .map(|(index, (name, hint))| {
            let switch = Switch::new();
            switch.set_active(index % 3 != 1);
            let item = row(name, hint, "", &switch);
            if index == 1 {
                add_badge(
                    &item,
                    &badge("dialog-warning-symbolic", "Your config wins", "attention"),
                );
            }
            item
        })
        .collect();
    card(&rows)
}

fn devices(names: &[(&str, &str)]) -> gtk::Box {
    let rows: Vec<gtk::Box> = names
        .iter()
        .map(|(name, state)| row(name, state, "", &WaitButton::new("Connect")))
        .collect();
    card(&rows)
}

fn shortcuts(names: &[&str]) -> gtk::Box {
    let rows: Vec<gtk::Box> = names
        .iter()
        .map(|name| row(name, "", "", &pickers::shortcut()))
        .collect();
    card(&rows)
}

/// The parts of the page `name`, below their headings.
fn parts(name: &str) -> Vec<(&'static str, gtk::Widget)> {
    match name {
        "Displays" | "Workspaces" | "Night Light" => vec![
            ("Arrangement", page::displays().upcast()),
            ("This display", controls::fields().upcast()),
        ],
        "Wallpaper" | "Windows" | "Apps Look & Feel" => vec![
            ("Collections", pickers::titled_tiles().upcast()),
            ("Pictures", pickers::tiles().upcast()),
            (
                "Shown as",
                card(&[row(
                    "Fit",
                    "How a picture fills a display",
                    "",
                    &Segments::new(&["Fill", "Fit", "Center"]),
                )])
                .upcast(),
            ),
        ],
        "Keyboard" | "Keyboard Shortcuts" | "Window Behavior" => vec![
            (
                "Windows",
                shortcuts(&[
                    "Close the window",
                    "Full screen",
                    "Float",
                    "Split",
                    "Resize",
                ])
                .upcast(),
            ),
            ("What is written", pickers::files().upcast()),
        ],
        "Network" | "Bluetooth" | "Printers & Scanners" => vec![
            (
                "In reach",
                devices(&[
                    ("Café Müller", "Secured, strong signal"),
                    ("Office", "Secured, saved"),
                    ("Library", "Open, weak signal"),
                    ("Neighbor", "Secured"),
                ])
                .upcast(),
            ),
            ("Nothing here yet", pickers::nothing_yet().upcast()),
        ],
        "Sound" | "Bar" | "Power & Battery" => vec![
            ("Levels", controls::bars().upcast()),
            ("Devices", controls::device_tabs().upcast()),
            ("Icons", controls::icons().upcast()),
        ],
        _ => vec![
            (
                "Mouse",
                switches(&[
                    ("Left-handed", "Swaps the left and the right button"),
                    (
                        "Natural scrolling",
                        "Content moves with your fingers, like on a phone",
                    ),
                    ("Scroll by lines", "Off scrolls by pages"),
                ])
                .upcast(),
            ),
            (
                "Touchpad",
                switches(&[
                    ("Tap to click", "One finger clicks, two click right"),
                    ("Tap and drag", "Tap, then hold and move"),
                    ("Off while typing", "So the palm moves nothing"),
                    ("Scroll with two fingers", ""),
                    ("Off with a mouse", "While one is plugged in"),
                ])
                .upcast(),
            ),
        ],
    }
}

/// The page called `name`, which scrolls.
pub fn page(name: &str) -> gtk::ScrolledWindow {
    let content = content();
    content.append(&header(name));
    for (heading, part) in parts(name) {
        content.append(&section(heading, &[&part]));
    }
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .hexpand(true)
        .vexpand(true)
        .child(&content)
        .build()
}
