// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The row other pages have for the shortcut of something they set up (lock the screen, open the
//! notification panel): what it does, its keys as keycaps or that it has none, and a button that
//! opens the shortcut dialog, for the binding there is or for a new one that does it.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::bindings::Listing;
use sway_things_core::sway_config::bindings::{Action, Keymap};
use sway_things_ui::Row;

use super::{Editor, GdkKeymap, keycaps, parts};
use crate::i18n::{Msg, msg, tr, trf};
use crate::model::Model;
use crate::widgets::rows::plain_row;

/// The row, following the model while it is there.
#[derive(Debug, Clone)]
pub struct ActionRow {
    root: Row,
    keys: gtk::Box,
    button: gtk::Button,
    title: &'static str,
    action: Action,
    keymap: Rc<Option<GdkKeymap>>,
    /// The keys shown, so they are only built again when they change.
    shown: Rc<RefCell<Option<Vec<String>>>>,
}

impl ActionRow {
    /// The row titled `title` for the bindings of `model` that do `action`.
    pub fn new(model: &Model, title: Msg, action: Action) -> Self {
        let title = tr(title);
        let keys = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        keys.set_valign(gtk::Align::Center);
        let button = gtk::Button::new();
        button.set_valign(gtk::Align::Center);
        let controls = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        controls.append(&keys);
        controls.append(&button);
        let row = Self {
            root: plain_row(title, None, &controls),
            keys,
            button,
            title,
            action,
            keymap: Rc::new(GdkKeymap::of_default()),
            shown: Rc::default(),
        };
        // Weak where the button or the model would hold what holds them.
        let (action, keymap) = (row.action.clone(), Rc::clone(&row.keymap));
        row.button.connect_clicked(glib::clone!(
            #[weak]
            model,
            move |button| {
                let found = bindings(&model, &keymap).and_then(|listing| listing.doing(&action));
                match found {
                    Some(index) => {
                        Editor::open(button, &model, Some(index), Rc::clone(&keymap));
                    }
                    None => {
                        Editor::open_with(button, &model, &action, Rc::clone(&keymap));
                    }
                }
            }
        ));
        row.update(model);
        let (root, keys, button) = (&row.root, &row.keys, &row.button);
        let (title, action) = (row.title, row.action.clone());
        let (keymap, shown) = (Rc::clone(&row.keymap), Rc::clone(&row.shown));
        let handler = RefCell::new(Some(model.connect_changed(glib::clone!(
            #[weak]
            root,
            #[weak]
            keys,
            #[weak]
            button,
            move |model| {
                let row = Self {
                    root,
                    keys,
                    button,
                    title,
                    action: action.clone(),
                    keymap: Rc::clone(&keymap),
                    shown: Rc::clone(&shown),
                };
                row.update(model);
            }
        ))));
        row.root.connect_destroy(glib::clone!(
            #[weak]
            model,
            move |_| {
                if let Some(handler) = handler.take() {
                    model.disconnect(handler);
                }
            }
        ));
        row
    }

    /// The row, to put in a list.
    pub fn widget(&self) -> &Row {
        &self.root
    }

    /// The button that opens the dialog.
    pub fn button(&self) -> &gtk::Button {
        &self.button
    }

    /// Shows the keys of the first binding in effect that does the action.
    fn update(&self, model: &Model) {
        let found = bindings(model, &self.keymap).and_then(|listing| {
            let row = listing.rows().get(listing.doing(&self.action)?)?;
            let keymap = (*self.keymap).as_ref().map(|keymap| keymap as &dyn Keymap);
            Some((
                row.editable(),
                row.line
                    .labels(parts::main_modifier(model), keymap)
                    .iter()
                    .map(sway_things_core::i18n::Text::translated)
                    .collect::<Vec<_>>(),
            ))
        });
        // One that can't be changed here opens read only.
        let button = match &found {
            None => msg!("Set Shortcut…"),
            Some((true, _)) => msg!("Change…"),
            Some((false, _)) => msg!("Show…"),
        };
        let labels = found.map(|(_, labels)| labels);
        self.button
            .set_sensitive(model.status().is_some_and(|status| status.is_active()));
        self.button.set_label(tr(button));
        let described = labels.as_ref().map_or_else(
            || self.title.to_owned(),
            |labels| {
                trf(
                    msg!("{title}: {keys}"),
                    &[("title", &self.title), ("keys", &labels.join(" + "))],
                )
            },
        );
        self.button
            .update_property(&[gtk::accessible::Property::Description(&described)]);
        if *self.shown.borrow() == labels {
            return;
        }
        while let Some(child) = self.keys.first_child() {
            self.keys.remove(&child);
        }
        if let Some(labels) = &labels {
            self.keys.append(&keycaps(labels));
        }
        self.shown.replace(labels);
    }

    /// The keys shown, for tests.
    pub fn keys(&self) -> Option<Vec<String>> {
        self.shown.borrow().clone()
    }
}

/// The bindings of `model` with `keymap`.
fn bindings(model: &Model, keymap: &Rc<Option<GdkKeymap>>) -> Option<Listing> {
    model.bindings((**keymap).as_ref().map(|keymap| keymap as &dyn Keymap))
}
