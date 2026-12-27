// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tooltips with our look, which can say the shortcut too, and keys as they look on a keyboard.

use gtk::pango;
use gtk::prelude::*;

use crate::appear;

/// How wide a text gets before it wraps, in characters.
const WIDE: i32 = 44;

/// Has `widget` say `text` when the pointer rests on it, and which `keys` do the same, if any. Call
/// it once per widget. Screen readers hear both.
///
/// A tooltip set with GTK's own `set_tooltip_text` looks the same, without keys. Returns what is in
/// the tooltip, in CSS `.st-tip`.
pub fn tip(widget: &impl IsA<gtk::Widget>, text: &str, keys: &[&str]) -> gtk::Box {
    let label = gtk::Label::builder()
        .label(text)
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .max_width_chars(WIDE)
        .xalign(0.0)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    content.add_css_class("st-tip");
    content.append(&label);
    if !keys.is_empty() {
        content.append(&self::keys(keys));
    }
    appear(&content);
    let widget = widget.as_ref();
    widget.update_property(&[gtk::accessible::Property::Description(text)]);
    if !keys.is_empty() {
        let keys = keys.join("+");
        widget.update_property(&[gtk::accessible::Property::KeyShortcuts(&keys)]);
    }
    widget.set_has_tooltip(true);
    let shown = content.clone();
    widget.connect_query_tooltip(move |_, _, _, _, tooltip| {
        tooltip.set_custom(Some(&shown));
        true
    });
    content
}

/// The `names` of keys that are pressed together, each as a key. In CSS they are `.st-keys` with
/// `.st-key`.
pub fn keys(names: &[&str]) -> gtk::Box {
    let keys = gtk::Box::builder().valign(gtk::Align::Center).build();
    keys.add_css_class("st-keys");
    for name in names {
        // The minus of the keyboard is too short to be read as a key.
        let key = gtk::Label::new(Some(if *name == "-" { "\u{2212}" } else { name }));
        key.add_css_class("st-key");
        keys.append(&key);
    }
    keys
}
