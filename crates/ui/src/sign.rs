// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sign of a [`Kind`]: beside the text of a message, before a step, or alone as a status icon.

use gtk::glib;
use gtk::prelude::*;

/// What a message is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// A note without a sign.
    #[default]
    Plain,
    /// Worth knowing; nothing is wrong.
    Info,
    /// A suggestion.
    Tip,
    /// Something worked or is as it should be.
    Success,
    /// Something may not work as the user expects.
    Warning,
    /// Something failed.
    Error,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 6] = [
        Self::Plain,
        Self::Info,
        Self::Tip,
        Self::Success,
        Self::Warning,
        Self::Error,
    ];

    /// Its style class.
    pub fn class(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Info => "info",
            Self::Tip => "tip",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    /// The icon of its sign, if it has one.
    pub fn icon(self) -> Option<&'static str> {
        match self {
            Self::Plain => None,
            Self::Info => Some("help-about-symbolic"),
            Self::Tip => Some("dialog-information-symbolic"),
            Self::Success => Some("object-select-symbolic"),
            Self::Warning => Some("dialog-warning-symbolic"),
            Self::Error => Some("dialog-error-symbolic"),
        }
    }
}

/// What stands where it isn't known yet whether something is as it should be.
const UNKNOWN: &str = "dialog-question-symbolic";

/// The sign of `kind` in its color, hidden for a plain one. It is decoration: one that says
/// something no text says needs a tooltip and an accessible label.
///
/// In CSS it is `image.st-sign` with the class of its kind.
pub fn sign(kind: Kind) -> gtk::Image {
    let sign = gtk::Image::new();
    sign.set_accessible_role(gtk::AccessibleRole::Presentation);
    sign.add_css_class("st-sign");
    set_sign(&sign, kind);
    sign
}

/// The sign of what isn't known yet.
pub fn unknown() -> gtk::Image {
    let sign = sign(Kind::Plain);
    sign.set_icon_name(Some(UNKNOWN));
    sign.set_visible(true);
    sign
}

/// Gives `sign`, made by [`sign`], the look of `kind`.
pub fn set_sign(sign: &gtk::Image, kind: Kind) {
    for other in Kind::ALL {
        sign.remove_css_class(other.class());
    }
    sign.add_css_class(kind.class());
    sign.set_icon_name(kind.icon());
    sign.set_visible(kind.icon().is_some());
}

/// Keeps `sign`, at the start of its line, on the middle of the first line of `label`, whose font
/// may change.
pub(crate) fn align(sign: &gtk::Image, label: &gtk::Label) {
    sign.set_valign(gtk::Align::Start);
    label.connect_map(glib::clone!(
        #[weak]
        sign,
        move |label| {
            let metrics = label.pango_context().metrics(None, None);
            let units = metrics.height().max(metrics.ascent() + metrics.descent());
            let line = (units + gtk::pango::SCALE / 2) / gtk::pango::SCALE;
            sign.set_height_request(line);
        }
    ));
}

/// The first label in `widget`, itself included, depth first.
pub(crate) fn first_label(widget: &gtk::Widget) -> Option<gtk::Label> {
    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
        return Some(label.clone());
    }
    std::iter::successors(widget.first_child(), WidgetExt::next_sibling)
        .find_map(|child| first_label(&child))
}
