// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pieces the pages of the gallery are put together from: labels, cards, and rows with a
//! message below them.

use gtk::prelude::*;
use gtk::{glib, pango};
use sway_things_ui::message::{Kind, Placement};
use sway_things_ui::{Folding, Message, Row};

pub fn label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .build();
    label.add_css_class(class);
    label
}

/// A badge with an icon and a short text.
pub fn badge(icon: &str, text: &str, class: &str) -> gtk::Box {
    let badge = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    badge.add_css_class("st-badge");
    if !class.is_empty() {
        badge.add_css_class(class);
    }
    badge.set_halign(gtk::Align::Start);
    badge.set_valign(gtk::Align::Center);
    if !icon.is_empty() {
        badge.append(&gtk::Image::from_icon_name(icon));
    }
    badge.append(&gtk::Label::new(Some(text)));
    badge
}

/// A row with its texts at the start and its control at the end.
pub fn row(title: &str, hint: &str, directive: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = Row::new(title);
    Row::say(row.hint(), hint);
    Row::say(row.directive(), directive);
    let widget: &gtk::Widget = control.upcast_ref();
    widget.set_valign(gtk::Align::Center);
    let name = row.title().upcast_ref();
    widget.update_relation(&[gtk::accessible::Relation::LabelledBy(&[name])]);
    row.controls().append(widget);
    let item = gtk::Box::new(gtk::Orientation::Vertical, 0);
    item.add_css_class("st-item");
    item.append(&row);
    item
}

/// Adds `badge` below the texts of `item`, made by [`row`].
pub fn add_badge(item: &gtk::Box, badge: &gtk::Box) {
    if let Some(row) = item.first_child().and_downcast::<Row>() {
        row.set_badges(&[badge.clone().upcast()]);
    }
}

/// Puts `message` below the row of `item`, which has the class of its kind while it shows.
pub fn add_message(item: &gtk::Box, message: &Message) {
    item.append(message);
    let follow = |item: &gtk::Box, message: &Message| {
        for kind in Kind::ALL {
            item.remove_css_class(&format!("has-{}", kind.class()));
        }
        if message.open() {
            item.add_css_class(&format!("has-{}", message.kind().class()));
        }
    };
    follow(item, message);
    message.connect_open_notify(glib::clone!(
        #[weak]
        item,
        move |message| follow(&item, message)
    ));
}

/// The message of a row that explains `control` and can be closed.
pub fn problem(control: &impl IsA<gtk::Widget>) -> Message {
    let message = Message::new(Kind::Error, Placement::Row, "");
    message.set_about(control);
    message.set_closable("Dismiss");
    message
}

pub fn card(items: &[gtk::Box]) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.add_css_class("st-card");
    card.set_overflow(gtk::Overflow::Hidden);
    for item in items {
        card.append(item);
    }
    card
}

/// A page of the gallery with its margins.
pub fn content() -> gtk::Box {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 20);
    content.set_hexpand(true);
    content.set_margin_top(24);
    content.set_margin_bottom(32);
    content.set_margin_start(28);
    content.set_margin_end(28);
    content
}

/// `parts` below a heading.
pub fn section(heading: &str, parts: &[&gtk::Widget]) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 10);
    section.append(&label(heading, "st-heading"));
    for part in parts {
        section.append(*part);
    }
    section
}

/// Like [`section`], but a click on the heading folds the parts away.
pub fn folding(heading: &str, parts: &[&gtk::Widget]) -> Folding {
    let inside = gtk::Box::new(gtk::Orientation::Vertical, 10);
    for part in parts {
        inside.append(*part);
    }
    Folding::section(heading, &inside)
}
