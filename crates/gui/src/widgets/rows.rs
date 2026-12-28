// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers for the rows a page builds itself: one that looks like a setting row, and following
//! the model and a setting row's device.

use gtk::glib;
use gtk::prelude::*;

use sway_things_ui::Row;

use super::SettingRow;
use crate::model::Model;

/// A row of the page's own, as that of a setting: a title, a subtitle and `control` at the end.
pub fn plain_row(title: &str, subtitle: Option<&str>, control: &impl IsA<gtk::Widget>) -> Row {
    let row = Row::new(title);
    Row::say(row.hint(), subtitle.unwrap_or_default());
    control.as_ref().set_valign(gtk::Align::Center);
    row.controls().append(control);
    row
}

/// Calls `refresh` now, whenever the model changes and when `row` is pointed at another device.
#[track_caller]
pub fn follow(model: &Model, row: &SettingRow, refresh: impl Fn() + 'static) {
    let refresh = std::rc::Rc::new(refresh);
    refresh();
    model.connect_changed(glib::clone!(
        #[strong]
        refresh,
        move |_| refresh()
    ));
    row.connect_device_changed(move |_| refresh());
}
