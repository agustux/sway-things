// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A text with links in it, such as the pages that use a program. It wraps like any other text, Tab
//! goes from link to link and Enter opens one.

use gtk::glib;
use gtk::prelude::*;

/// A part of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part<'a> {
    /// Plain text.
    Text(&'a str),
    /// A link: its text, and what is opened, for the caller.
    Link(&'a str, &'a str),
}

/// A label of `parts` that calls `open` with what a link opens when it is clicked. The texts are
/// shown as they are, never read as markup.
pub fn linked(parts: &[Part<'_>], open: impl Fn(&gtk::Label, &str) + 'static) -> gtk::Label {
    let label = gtk::Label::new(None);
    label.set_markup(&markup(parts));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    label.add_css_class("st-linked");
    label.connect_activate_link(move |label, target| {
        open(label, target);
        glib::Propagation::Stop
    });
    label
}

/// The markup of `parts`, with everything in them escaped.
fn markup(parts: &[Part<'_>]) -> String {
    let mut markup = String::new();
    for part in parts {
        match part {
            Part::Text(text) => markup.push_str(&glib::markup_escape_text(text)),
            Part::Link(text, target) => {
                markup.push_str("<a href=\"");
                markup.push_str(&glib::markup_escape_text(target));
                markup.push_str("\">");
                markup.push_str(&glib::markup_escape_text(text));
                markup.push_str("</a>");
            }
        }
    }
    markup
}

#[cfg(test)]
mod tests {
    use super::{Part, markup};

    #[test]
    fn nothing_in_a_part_is_read_as_markup() {
        assert_eq!(
            markup(&[
                Part::Text("<b>Locks</b> · "),
                Part::Link("Power & Battery", "power\" x=\"")
            ]),
            "&lt;b&gt;Locks&lt;/b&gt; · \
             <a href=\"power&quot; x=&quot;\">Power &amp; Battery</a>"
        );
    }
}
