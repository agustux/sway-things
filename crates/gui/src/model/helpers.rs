// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Which helper programs are installed, as the model last looked: what a setting lacks locks its
//! row. The model looks when it loads, when the user turns to the window or opens a page, since a
//! program may have been installed in a terminal meanwhile, and says `changed` if that is so.

use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use sway_things_core::helpers::{Lack, Look};
use sway_things_core::registry::{Registry, Setting};

use super::Model;

impl Model {
    /// Which programs are installed, or `None` before the first look. A model made for tests looks
    /// only once it has a [path](Model::set_search_path), so they don't depend on the machine they
    /// run on.
    pub fn helpers(&self) -> Option<Look> {
        self.imp().helpers.borrow().clone()
    }

    /// Whether the program `name` of the catalog is installed. It counts as installed until the
    /// model has looked.
    pub fn has_helper(&self, name: &str) -> bool {
        let look = self.imp().helpers.borrow();
        let Some(look) = look.as_ref() else {
            return true;
        };
        sway_things_core::helpers::of_program(name).is_none_or(|helper| look.has(helper))
    }

    /// What `setting` lacks: nothing until the model has looked.
    pub fn lack(&self, setting: &Setting) -> Lack {
        let look = self.imp().helpers.borrow();
        let core = self.imp().core.borrow();
        match (look.as_ref(), core.as_ref()) {
            (Some(look), Some(core)) => Lack::of(&core.state, setting, look),
            _ => Lack::default(),
        }
    }

    /// What the setting with `key` lacks.
    pub fn lack_of(&self, key: &str) -> Lack {
        Registry::builtin()
            .get(key)
            .map(|setting| self.lack(setting))
            .unwrap_or_default()
    }

    /// Looks again which programs are installed, off the main context.
    pub fn look_for_helpers(&self) {
        let imp = self.imp();
        if !imp.looks_for_helpers.get() {
            return;
        }
        let asked = imp.helpers_asked.get().wrapping_add(1);
        imp.helpers_asked.set(asked);
        let path = self.search_path();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = model)]
            self,
            async move {
                let look = gio::spawn_blocking(move || Look::read(path.as_deref())).await;
                // A look asked for later knows better.
                if let Ok(look) = look
                    && model.imp().helpers_asked.get() == asked
                {
                    model.set_helpers(look);
                }
            }
        ));
    }

    /// Takes `look` as what is installed.
    pub(super) fn set_helpers(&self, look: Look) {
        let imp = self.imp();
        if imp.helpers.borrow().as_ref() == Some(&look) {
            return;
        }
        imp.helpers.replace(Some(look));
        self.emit_changed();
    }
}
