// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The messages of the library with the app's texts: a [`Rich`] text shows its verbatim parts in
//! monospace, and a label that some code already has can be the text of one. How they look is in
//! `crates/ui/src/message.rs`; the banners above the page are in `banners.rs`.

use gtk::prelude::*;
use sway_things_ui::Message;
use sway_things_ui::message::Placement;

pub use sway_things_ui::blocks::{Marker, blocks, lines, step, steps};
pub use sway_things_ui::message::Kind;
pub use sway_things_ui::sign::{set_sign as set_icon, sign as icon};

use sway_things_core::packages::{Install, Installer, Package};

use crate::i18n::{Rich, msg, tr};
use crate::widgets::CopyBlock;
use crate::widgets::text::{wrap as wrap_text, wrapped};

/// An inline message of `kind` with `text`.
pub fn new(kind: Kind, text: impl Into<Rich>) -> Message {
    wrap(kind, &wrapped(text))
}

/// `label` as the text of an inline message of `kind`. The message shows only while `label`
/// does, so code that sets the label's text and visibility keeps working.
pub fn wrap(kind: Kind, label: &gtk::Label) -> Message {
    wrap_text(label);
    let message = inline(kind, label);
    message.set_margin_top(label.margin_top());
    message.set_margin_bottom(label.margin_bottom());
    label.set_margin_top(0);
    label.set_margin_bottom(0);
    label
        .bind_property("visible", &message, "visible")
        .sync_create()
        .build();
    message
}

/// An inline message of `kind` with `text` and `buttons` at its end, centered on it.
pub fn line(kind: Kind, text: impl Into<Rich>, buttons: &[&gtk::Button]) -> Message {
    with_buttons(inline(kind, &wrapped(text)), buttons)
}

/// An inline message of `kind` that shows `content`, such as [`blocks`].
pub fn inline(kind: Kind, content: &impl IsA<gtk::Widget>) -> Message {
    Message::holding(kind, Placement::Inline, content)
}

/// A message of `kind` between the cards of a page that shows `content` (text or [`blocks`]) and
/// `buttons`.
pub fn framed(kind: Kind, content: &impl IsA<gtk::Widget>, buttons: &[&gtk::Button]) -> Message {
    with_buttons(Message::holding(kind, Placement::Page, content), buttons)
}

fn with_buttons(message: Message, buttons: &[&gtk::Button]) -> Message {
    for button in buttons {
        message.add_button(*button);
    }
    message
}

/// A message of `kind` between the cards of a page: `text`, then `command` to copy.
pub fn command(kind: Kind, text: impl Into<Rich>, command: &str) -> Message {
    let content = blocks(&[
        wrapped(text).upcast_ref(),
        CopyBlock::command(command).widget().upcast_ref(),
    ]);
    framed(kind, &content, &[])
}

/// A message of `kind` between the cards of a page: `text`, then how to install `packages`.
pub fn install(kind: Kind, text: impl Into<Rich>, packages: &[&Package]) -> Message {
    let text = wrapped(text);
    let mut parts: Vec<&gtk::Widget> = vec![text.upcast_ref()];
    let how = install_parts(packages);
    parts.extend(&how);
    let more = super::install::more_about(packages);
    parts.extend(more.as_ref().map(Cast::upcast_ref::<gtk::Widget>));
    framed(kind, &blocks(&parts), &[])
}

/// How to install `packages` on this system, below a text that says so.
pub fn install_parts(packages: &[&Package]) -> Vec<gtk::Widget> {
    how_to(&Installer::detect().install(packages))
}

/// What `install` says: where to get what no package has, then the command, or on NixOS the
/// lines, to copy.
pub fn how_to(install: &Install) -> Vec<gtk::Widget> {
    let mut parts: Vec<gtk::Widget> = install
        .elsewhere()
        .iter()
        .chain(install.note())
        .map(|text| wrapped(text.rich()).upcast())
        .collect();
    if let Some(snippet) = install.snippet() {
        parts.push(CopyBlock::of(snippet).widget().clone().upcast());
    }
    parts
}

/// Gives `message` a button that puts it away and calls `closed`, for a tip.
pub fn closable(message: &Message, closed: impl Fn() + 'static) {
    message.set_closable(tr(msg!("Dismiss the tip")));
    message.connect_dismissed(move |message| {
        closed();
        // Folded away it would still have the space between two parts around it.
        message.set_visible(false);
    });
}

/// Shows the inline message whose text is `label`, made by [`wrap`], as one of `kind`.
pub fn show_as(label: &gtk::Label, kind: Kind) {
    let message = label.ancestor(Message::static_type());
    if let Some(message) = message.and_downcast::<Message>() {
        message.set_kind(kind);
    }
}

/// A box for the notes under a row of a section list, in a row of its own: messages, plain or of
/// a kind, one below the other in the row's text column. The row shows only while the box does.
pub fn notes() -> gtk::Box {
    let notes = gtk::Box::new(gtk::Orientation::Vertical, 6);
    notes.add_css_class("st-notes");
    let sync = |notes: &gtk::Box| {
        if let Some(parent) = notes.parent() {
            parent.add_css_class("st-note-row");
            parent.set_visible(notes.is_visible());
        }
    };
    notes.connect_parent_notify(sync);
    notes.connect_visible_notify(sync);
    notes
}
