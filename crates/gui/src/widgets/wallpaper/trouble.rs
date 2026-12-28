// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What went wrong, said where the user did it: there is one message, which moves there.

use gtk::glib;
use gtk::prelude::*;

use super::Ui;
use crate::widgets::message;
use sway_things_ui::Message;

pub(super) struct Trouble {
    text: gtk::Label,
    message: Message,
    /// The message comes after this one, in its box.
    place: glib::WeakRef<gtk::Widget>,
}

impl Trouble {
    pub(super) fn new() -> Self {
        let text = gtk::Label::new(None);
        text.set_visible(false);
        Self {
            message: message::wrap(message::Kind::Error, &text),
            text,
            place: glib::WeakRef::new(),
        }
    }

    /// Forgets what went wrong before, as the user does something new.
    pub(super) fn clear(&self) {
        self.text.set_visible(false);
    }

    /// The user does something at `place`: what goes wrong with it is said below that.
    pub(super) fn acts_at(&self, place: &impl IsA<gtk::Widget>) {
        self.clear();
        self.place.set(Some(place.upcast_ref()));
    }

    /// Says `text` where the user did something last, or below `otherwise` if that isn't seen.
    fn say(&self, text: &str, otherwise: &gtk::Widget) {
        let is_seen = |place: &gtk::Widget| place.parent().is_some_and(|around| around.is_mapped());
        let place = self.place.upgrade().filter(is_seen);
        let place = place.as_ref().unwrap_or(otherwise);
        if let Some(before) = self.message.parent().and_downcast::<gtk::Box>() {
            before.remove(&self.message);
        }
        if let Some(around) = place.parent().and_downcast::<gtk::Box>() {
            around.insert_child_after(&self.message, Some(place));
        }
        self.text.set_text(text);
        self.text.set_visible(true);
    }
}

impl Ui {
    /// The user changes the collection `name`: in the open one, else in its row.
    pub(super) fn acts_on(&self, name: &str) {
        if self.open.borrow().as_deref() == Some(name) {
            self.trouble.acts_at(&self.editor.hint);
        } else if let Some(shelf) = self.shelf_of(name) {
            self.trouble.acts_at(&shelf);
        }
    }

    /// Says what went wrong where the user did something last.
    pub(super) fn say_trouble(&self, text: &str) {
        self.trouble.say(text, self.controls.upcast_ref());
    }
}
