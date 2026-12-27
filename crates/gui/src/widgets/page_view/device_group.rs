// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A run of sections of per-device settings of one input type, with the selector for the device
//! their rows are for, and the hint in their place while no device of the type is there.
use std::cell::Cell;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::command::input::InputType;
use sway_things_core::view::Source;
use sway_things_ui::Pages;

use crate::model::Model;
use crate::style;
use crate::widgets::device_selector::{below_tabs, none_connected};
use crate::widgets::{DeviceSelector, GroupRow, SettingRow};

/// A run of sections of per-device settings of one input type, with the selector for the device
/// their rows are for.
pub(super) struct DeviceGroup {
    pub(super) kind: InputType,
    pub(super) selector: DeviceSelector,
    /// Shown in place of the rows while there is nothing to set.
    pub(super) hint: gtk::Label,
    /// The whole and the list of each section.
    pub(super) sections: Vec<(gtk::Widget, gtk::ListBox)>,
    pub(super) rows: Vec<SettingRow>,
    /// The groups of settings among the rows, whose summary follows the device too.
    pub(super) group_rows: Vec<GroupRow>,
    /// Whether the sections being built still belong to the group.
    pub(super) open: bool,
}

impl DeviceGroup {
    /// A group of type `kind` that starts with the section `whole` with `list`.
    pub(super) fn new(kind: InputType, whole: gtk::Widget, list: &gtk::ListBox) -> Self {
        let selector = DeviceSelector::new(kind);
        let hint = gtk::Label::new(Some(none_connected(kind)));
        crate::widgets::text::wrap(&hint);
        hint.add_css_class("st-section-hint");
        hint.add_css_class(style::DIM);
        hint.set_visible(false);
        Self {
            kind,
            selector,
            hint,
            sections: vec![(whole, list.clone())],
            rows: Vec::new(),
            group_rows: Vec::new(),
            open: true,
        }
    }

    /// Puts the selector above what it is for: in the section below its title, or above all sections
    /// if there are several. `body` is the page.
    fn place(&self, body: &gtk::Box) -> Option<Pages> {
        let (first, list) = self.sections.first()?;
        if self.sections.len() == 1 {
            let inside = list.parent().and_downcast::<gtk::Box>()?;
            return Some(below_tabs(&inside, &self.selector));
        }
        let before = first.prev_sibling();
        let whole = gtk::Box::new(gtk::Orientation::Vertical, 0);
        for (section, _) in &self.sections {
            body.remove(section);
            whole.append(section);
        }
        body.insert_child_after(&whole, before.as_ref());
        Some(below_tabs(&whole, &self.selector))
    }

    /// Points the rows at the device picked, and keeps the device list and what is shown current
    /// with `model`.
    pub(super) fn follow(self, model: &Model, body: &gtk::Box) {
        let pages = self.place(body);
        let pages = pages.map(|pages| pages.downgrade()).unwrap_or_default();
        let before = Cell::new(self.selector.index());
        let rows: Vec<glib::WeakRef<SettingRow>> =
            self.rows.iter().map(ObjectExt::downgrade).collect();
        let group_rows: Vec<glib::WeakRef<GroupRow>> =
            self.group_rows.iter().map(ObjectExt::downgrade).collect();
        self.selector.connect_device_changed(glib::clone!(
            #[strong]
            rows,
            move |selector, device| {
                let change = || {
                    for row in rows.iter().filter_map(glib::WeakRef::upgrade) {
                        row.set_device(device);
                    }
                    for group in group_rows.iter().filter_map(glib::WeakRef::upgrade) {
                        group.refresh();
                    }
                };
                let index = selector.index();
                let forward = index > before.replace(index);
                match pages.upgrade() {
                    Some(pages) => pages.renew(forward, change),
                    None => change(),
                }
            }
        ));
        let sections: Vec<(glib::WeakRef<gtk::Widget>, glib::WeakRef<gtk::ListBox>)> = self
            .sections
            .iter()
            .map(|(whole, list)| (whole.downgrade(), list.downgrade()))
            .collect();
        let kind = self.kind;
        let update = glib::clone!(
            #[weak(rename_to = selector)]
            self.selector,
            #[weak(rename_to = hint)]
            self.hint,
            move |model: &Model| {
                let Some(devices) = model.devices() else {
                    return;
                };
                selector.update(&devices);
                let connected = devices.of_type(kind).next().is_some();
                let stored = rows
                    .iter()
                    .filter_map(glib::WeakRef::upgrade)
                    .filter_map(|row| row.setting())
                    .filter_map(|setting| model.view(setting, None))
                    .any(|view| matches!(view.source, Source::Stored { .. }));
                let shown = !model.devices_known() || connected || stored;
                for (index, (whole, list)) in sections.iter().enumerate() {
                    if let Some(whole) = whole.upgrade() {
                        whole.set_visible(shown || index == 0);
                    }
                    if let Some(list) = list.upgrade() {
                        list.set_visible(shown);
                    }
                }
                // Nothing to pick from without a device.
                selector.set_visible(shown && selector.labels().len() > 1);
                hint.set_visible(!shown);
            }
        );
        update(model);
        model.connect_changed(update);
    }
}
