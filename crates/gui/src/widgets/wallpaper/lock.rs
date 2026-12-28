// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! While settings can't be changed, what would change one is gray and says why. Looking around
//! still works: the way into a folder or a collection and back, and the pictures that go on
//! sideways.

use std::cell::RefCell;

use gtk::glib;
use gtk::prelude::*;

use super::Ui;
use crate::i18n::{msg, tr};

/// The boxes around what changes something.
#[derive(Default)]
pub(super) struct Guards(RefCell<Vec<glib::WeakRef<gtk::Box>>>);

impl Guards {
    /// A box around `widgets`, which are beside each other and gray while they can't be used. It is
    /// separate from them, as they are off for reasons of their own too.
    pub(super) fn around(&self, widgets: &[&gtk::Widget]) -> gtk::Box {
        let guard = gtk::Box::new(gtk::Orientation::Vertical, 0);
        if let [widget] = widgets {
            guard.set_halign(widget.halign());
            guard.set_valign(widget.valign());
            guard.append(*widget);
            // Not a gap where nothing is.
            widget
                .bind_property("visible", &guard, "visible")
                .sync_create()
                .build();
        } else {
            guard.set_orientation(gtk::Orientation::Horizontal);
            guard.set_spacing(8);
            guard.set_valign(gtk::Align::Center);
            for widget in widgets {
                guard.append(*widget);
            }
        }
        self.0.borrow_mut().push(guard.downgrade());
        guard
    }
}

impl Ui {
    /// Why nothing can be changed now, if so.
    pub(super) fn why_locked(&self) -> Option<&'static str> {
        let status = self.model.status();
        let can_change = status.is_some_and(|status| status.is_active());
        (!can_change).then(|| tr(msg!("Add the include line to change settings")))
    }

    /// Grays what can't be used now, or lets it be used again.
    pub(super) fn lock(&self) {
        let why = self.why_locked();
        self.guards.0.borrow_mut().retain(|guard| {
            let Some(guard) = guard.upgrade() else {
                return false;
            };
            guard.set_sensitive(why.is_none());
            guard.set_tooltip_text(why);
            let mut child = guard.first_child();
            while let Some(widget) = child {
                // The pointer finds the box, not the widget with a tooltip of its own.
                widget.set_can_target(why.is_none());
                child = widget.next_sibling();
            }
            true
        });
        self.each_row(|row| row.lock(why));
    }
}
