// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The _Search_ button of the Bluetooth and Network pages: a flat button with an arrow and a text
//! at the right of the heading of the other devices or networks. While a search runs, the arrow
//! turns and the text is _Stop_.

use crate::i18n::{msg, tr};
use gtk::prelude::*;
use sway_things_ui::TurnButton;

/// The room for the ring of the focus around the button.
const RING: i32 = 4;

/// Makes `button` a _Search_ button.
pub fn setup(button: &TurnButton) {
    button.set_text(tr(msg!("Search")));
    button.add_css_class("st-heading-button");
}

/// `line`, the heading line with the margins of every heading line, and `button` over it: centered
/// on `heading`, at the right end. The button may reach up into the empty space above the heading
/// but never below the line, so it doesn't make the line taller and never covers the list below,
/// however tall the button is.
pub fn over(line: &gtk::Box, heading: &gtk::Label, button: &impl IsA<gtk::Widget>) -> gtk::Overlay {
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(line));
    overlay.add_overlay(button);
    let heading = heading.clone();
    let below = line.margin_bottom();
    overlay.connect_get_child_position(move |overlay, child| {
        let (_, natural) = child.preferred_size();
        let (width, height) = (natural.width(), natural.height());
        let bottom = overlay.height();
        // The heading fills the line between its margins, its text centered.
        let center = bottom - below - heading.height() / 2;
        let y = (center - height / 2).min(bottom - height - RING);
        Some(gtk::gdk::Rectangle::new(
            overlay.width() - width - RING,
            y,
            width,
            height,
        ))
    });
    overlay
}

/// Lets the arrow turn beside _Stop_ while a search runs, and rest beside _Search_ otherwise;
/// `tooltip` says what the button does.
pub fn set_running(button: &TurnButton, running: bool, tooltip: &str) {
    button.set_text(tr(if running {
        msg!("Stop")
    } else {
        msg!("Search")
    }));
    button.set_works(running);
    button.set_tooltip_text((!tooltip.is_empty()).then_some(tooltip));
}
