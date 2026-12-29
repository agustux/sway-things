// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a screen reader says at once, such as that something was copied.

use gtk::prelude::*;

/// The accessibility context GTK falls back to when no accessibility service runs, as in a sway
/// session without at-spi2-core. It has no function that announces, and GTK (4.24) calls it anyway,
/// which ends the app.
const WITHOUT_A_SERVICE: &str = "GtkTestATContext";

/// Has a screen reader say `text` for `widget`. Without an accessibility service nobody listens,
/// and nothing happens.
pub fn announce(
    widget: &impl IsA<gtk::Accessible>,
    text: &str,
    priority: gtk::AccessibleAnnouncementPriority,
) {
    // A context of its own, only to see which kind GTK makes here: the one of the widget may be
    // missing, which its binding doesn't expect.
    let heard = gtk::gdk::Display::default()
        .and_then(|display| gtk::ATContext::create(gtk::AccessibleRole::Generic, widget, &display))
        .is_some_and(|context| context.type_().name() != WITHOUT_A_SERVICE);
    if heard {
        #[allow(
            clippy::disallowed_methods,
            reason = "the one place that knows somebody listens"
        )]
        widget.announce(text, priority);
    }
}
