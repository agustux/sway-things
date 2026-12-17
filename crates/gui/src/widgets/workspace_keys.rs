// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What goes below the switches of the Workspaces page's keys
//! ([`sway_things_core::outputs::keys`]): what their bindings take the place of and what takes
//! theirs, as on Screenshots & Clipboard, and a note while an XKB option switches the layout
//! with Ctrl and Shift, which these keys hold down too.

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::bindings::RowKind;
use sway_things_core::command::input::InputType;
use sway_things_core::outputs::keys::{self, DISPLAY_KEYS};
use sway_things_core::registry::input::XKB_OPTIONS;
use sway_things_core::registry::{ConfigFile, Page, Registry, Setting, Value};

use super::SettingRow;
use crate::i18n::{msg, trf};
use crate::model::Model;

/// The generated files the page writes to besides those of its directives: the bindings.
pub fn files(page: Page) -> Vec<ConfigFile> {
    if page == Page::Workspaces {
        vec![ConfigFile::Bindings]
    } else {
        Vec::new()
    }
}

/// What goes below `row`, if it is one of the switches.
pub fn below(model: &Model, row: &SettingRow) -> Vec<gtk::Widget> {
    let Some(key) = row.setting().map(Setting::key) else {
        return Vec::new();
    };
    let Some(key) = keys::KEYS.into_iter().find(|switch| *switch == key) else {
        return Vec::new();
    };
    vec![
        super::capture::clashes(model, RowKind::Fixed { key }),
        layout_switch_note(model, key),
    ]
}

/// The note that the XKB option that switches the layout with Ctrl and Shift takes the keys of
/// the switch `key` too, while it is on; following the model.
fn layout_switch_note(model: &Model, key: &'static str) -> gtk::Widget {
    // Outside the closure, where `xgettext` finds them.
    let text = if key == DISPLAY_KEYS {
        msg!(
            "{option} on the Keyboard page switches the layout with Ctrl+Shift. These keys may \
             switch it too."
        )
    } else {
        msg!(
            "{option} on the Keyboard page switches the layout with Ctrl+Shift. The keys with \
             Shift may switch it too."
        )
    };
    let note = crate::widgets::message::notes();
    let follow = glib::clone!(
        #[weak]
        note,
        move |model: &Model| {
            while let Some(child) = note.first_child() {
                note.remove(&child);
            }
            let on = model.state().is_some_and(|state| keys::is_on(&state, key));
            let options = if on { options(model) } else { Vec::new() };
            if let Some(option) = keys::ctrl_shift_switch(options.iter().map(String::as_str)) {
                note.append(&crate::widgets::text::dim(trf(
                    text,
                    &[("option", &option)],
                )));
            }
            note.set_visible(note.first_child().is_some());
        }
    );
    follow(model);
    model.connect_changed(follow);
    note.upcast()
}

/// The XKB options in effect for every keyboard and for each one connected.
fn options(model: &Model) -> Vec<String> {
    let Some(setting) = Registry::builtin().get(XKB_OPTIONS) else {
        return Vec::new();
    };
    let mut devices = vec![None];
    let keyboards: Vec<String> = model
        .devices()
        .map(|devices| {
            devices
                .of_type(InputType::Keyboard)
                .map(|device| device.identifier().to_owned())
                .collect()
        })
        .unwrap_or_default();
    devices.extend(keyboards.iter().map(|id| Some(id.as_str())));
    devices
        .into_iter()
        .filter_map(|device| model.view(setting, device))
        .flat_map(|view| match view.value {
            Value::List(options) => options,
            _ => Vec::new(),
        })
        .collect()
}
