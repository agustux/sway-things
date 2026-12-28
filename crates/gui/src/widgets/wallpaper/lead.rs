// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The way from a search to a setting: the page has no rows for them, but each has its place.

use std::rc::Rc;

use gtk::prelude::*;
use sway_things_core::registry::wallpaper::{
    CHANGE, COLLECTION, COLOR, FILL, FOLDER, IMAGE, INTERVAL, LEFT_OUT, ORDER, PICTURES,
};

use super::{Look, Ui};

/// The tabs, in their order.
#[derive(Clone, Copy)]
enum Tab {
    Pictures,
    Collections,
}

impl Ui {
    /// Shows the part of the page that stands for the setting `key`, and returns it.
    pub(super) fn lead_to(self: &Rc<Self>, key: &str) -> Option<gtk::Widget> {
        match key {
            FILL => Some(self.fits.clone().upcast()),
            COLOR => Some(self.color.button.clone().upcast()),
            IMAGE | FOLDER => {
                self.pick_tab(Tab::Pictures);
                Some(self.folder_button.clone().upcast())
            }
            COLLECTION | PICTURES | LEFT_OUT | CHANGE | INTERVAL | ORDER => {
                self.pick_tab(Tab::Collections);
                if self.open.borrow().is_some() {
                    self.close_collection();
                }
                Some(self.part_of_collection(key))
            }
            _ => None,
        }
    }

    fn pick_tab(&self, tab: Tab) {
        if let Some(tabs) = &*self.tabs.borrow() {
            tabs.pick(tab as usize);
        }
    }

    /// What stands for `key` in the row of the collection in use, else in the first row. Without a
    /// collection, the button for a new one.
    fn part_of_collection(&self, key: &str) -> gtk::Widget {
        let in_use = match self.look(self.target().as_deref()) {
            Look::Collection(name, _) => Some(name),
            Look::Picture(_) | Look::Color => None,
        };
        let rows = self.rows.shown.borrow();
        let used = rows.iter().find(|row| in_use.as_ref() == Some(&row.name));
        match used.or_else(|| rows.first()) {
            Some(listed) => listed.part_for(key),
            None => self.rows.new.clone().upcast(),
        }
    }
}
