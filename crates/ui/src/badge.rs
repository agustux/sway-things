// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A badge: a word or two about the thing it is next to, such as _Default_ or _In use_, in a pill.

use gtk::prelude::*;

/// How a badge is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Outlined: a fact about the thing it is next to.
    Outline,
    /// Outlined on the warning color, with the warning icon unless it has one of its own: a fact
    /// that needs attention.
    Attention,
    /// Filled with the accent: a hint for the moment, such as what a drop does.
    Accent,
    /// On a picture, whose colors can be anything.
    Picture,
}

impl Look {
    /// Every look.
    pub const ALL: [Self; 4] = [Self::Outline, Self::Attention, Self::Accent, Self::Picture];

    /// Its style class, if it has one.
    fn class(self) -> Option<&'static str> {
        match self {
            Self::Outline => None,
            Self::Attention => Some("attention"),
            Self::Accent => Some("accent"),
            Self::Picture => Some("on-picture"),
        }
    }
}

/// A badge that says `text`, drawn as `look`, with `icon` in front, if any. In CSS it is
/// `.st-badge` with `attention`, `accent` or `on-picture`. On a
/// picture, a long text is cut off at its edge.
pub fn badge(text: &str, icon: Option<&str>, look: Look) -> gtk::Box {
    let badge = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    badge.add_css_class("st-badge");
    if let Some(class) = look.class() {
        badge.add_css_class(class);
    }
    badge.set_valign(gtk::Align::Center);
    badge.set_halign(gtk::Align::Start);
    let warning = (look == Look::Attention).then_some("dialog-warning-symbolic");
    if let Some(icon) = icon.or(warning) {
        let image = gtk::Image::from_icon_name(icon);
        image.set_valign(gtk::Align::Center);
        // Decoration: the text says it.
        image.set_accessible_role(gtk::AccessibleRole::Presentation);
        badge.append(&image);
    }
    let label = gtk::Label::new(Some(text));
    if look == Look::Picture {
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    }
    badge.append(&label);
    badge
}
