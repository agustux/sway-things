// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tabs that pick which input devices the per-device rows below them are for: all devices of
//! one type, or one of them. Devices that aren't connected but have stored values are listed
//! with "(not connected)" after their name, so those values stay reachable.
//!
//! Device names are external strings: they are only shown as plain text.

use crate::i18n::{msg, tr, trf};
use gtk::glib;
use gtk::glib::closure_local;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use sway_things_core::command::input::InputType;
use sway_things_core::devices::Devices;
use sway_things_ui::{Pages, Segments};

mod imp {
    use std::cell::{OnceCell, RefCell};
    use std::sync::OnceLock;

    use gtk::glib;
    use gtk::glib::subclass::Signal;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use sway_things_core::command::input::InputType;
    use sway_things_ui::Segments;

    #[derive(Debug, Default)]
    pub struct DeviceSelector {
        pub(super) kind: OnceCell<InputType>,
        pub(super) tabs: OnceCell<Segments>,
        pub(super) labels: RefCell<Vec<String>>,
        /// The device of each tab after the first, which is all of them.
        pub(super) identifiers: RefCell<Vec<String>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for DeviceSelector {
        const NAME: &'static str = "StDeviceSelector";
        type Type = super::DeviceSelector;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-device-selector");
            klass.set_layout_manager_type::<gtk::BoxLayout>();
        }
    }

    impl ObjectImpl for DeviceSelector {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                // The device picked: its identifier, or "" for all devices of the type.
                vec![
                    Signal::builder("device-changed")
                        .param_types([String::static_type()])
                        .build(),
                ]
            })
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for DeviceSelector {}
}

glib::wrapper! {
    /// Picks all input devices of one type, or one of them.
    pub struct DeviceSelector(ObjectSubclass<imp::DeviceSelector>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl DeviceSelector {
    /// A selector for the devices of type `kind`, set to all of them.
    pub fn new(kind: InputType) -> Self {
        let selector: Self = glib::Object::new();
        let imp = selector.imp();
        crate::cell::init(&imp.kind, kind);
        let all = all_of_type_start(kind);
        let tabs = device_tabs(all);
        tabs.connect_picked(glib::clone!(
            #[weak]
            selector,
            move |_, _| selector.emit_changed()
        ));
        tabs.set_parent(&selector);
        imp.labels.replace(vec![all.to_owned()]);
        crate::cell::init(&imp.tabs, tabs);
        selector
    }

    /// The input type the selector is for.
    pub fn kind(&self) -> Option<InputType> {
        self.imp().kind.get().copied()
    }

    /// What the tabs say, in order: all devices first.
    pub fn labels(&self) -> Vec<String> {
        self.imp().labels.borrow().clone()
    }

    /// The index of the tab picked, 0 for all devices.
    pub(crate) fn index(&self) -> usize {
        let tabs = self.imp().tabs.get();
        tabs.and_then(Segments::picked).unwrap_or_default()
    }

    /// The device picked, or `None` for all devices of the type.
    pub fn selected_device(&self) -> Option<String> {
        let identifiers = self.imp().identifiers.borrow();
        identifiers.get(self.index().checked_sub(1)?).cloned()
    }

    /// Picks the device with this identifier, or with `None` all devices of the type. A device
    /// that isn't listed picks all of them.
    pub fn select_device(&self, device: Option<&str>) {
        let index = self.index_of(device);
        if let Some(tabs) = self.imp().tabs.get() {
            tabs.pick(index);
        }
    }

    fn index_of(&self, device: Option<&str>) -> usize {
        let identifiers = self.imp().identifiers.borrow();
        device
            .and_then(|device| identifiers.iter().position(|known| known == device))
            .map_or(0, |index| index + 1)
    }

    /// Lists the devices of the type in `devices`. The device picked stays picked; if it is no
    /// longer listed, all devices are picked again and that is reported.
    pub fn update(&self, devices: &Devices) {
        let imp = self.imp();
        let Some(kind) = self.kind() else { return };
        let listed: Vec<(String, String)> = devices
            .of_type(kind)
            .map(|device| {
                let label = if device.is_connected() {
                    device.name().to_owned()
                } else {
                    trf(
                        msg!("{device} (not connected)"),
                        &[("device", &device.name())],
                    )
                };
                (device.identifier().to_owned(), label)
            })
            .collect();
        let labels: Vec<String> = listed.iter().map(|(_, label)| label.clone()).collect();
        let same_devices = imp
            .identifiers
            .borrow()
            .iter()
            .eq(listed.iter().map(|(identifier, _)| identifier));
        if same_devices && self.labels().get(1..) == Some(&labels[..]) {
            return;
        }
        let selected = self.selected_device();
        imp.identifiers.replace(
            listed
                .into_iter()
                .map(|(identifier, _)| identifier)
                .collect(),
        );
        let labels: Vec<String> = std::iter::once(all_of_type_start(kind).to_owned())
            .chain(labels)
            .collect();
        if let Some(tabs) = imp.tabs.get() {
            let names: Vec<&str> = labels.iter().map(String::as_str).collect();
            tabs.set_names(&names, self.index_of(selected.as_deref()));
        }
        imp.labels.replace(labels);
        if self.selected_device() != selected {
            self.emit_changed();
        }
    }

    fn emit_changed(&self) {
        let device = self.selected_device().unwrap_or_default();
        self.emit_by_name::<()>("device-changed", &[&device]);
    }

    /// Calls `callback` with the device picked, or `None` for all devices of the type.
    pub fn connect_device_changed<F: Fn(&Self, Option<&str>) + 'static>(
        &self,
        callback: F,
    ) -> glib::SignalHandlerId {
        self.connect_closure(
            "device-changed",
            false,
            closure_local!(move |selector: &Self, device: String| {
                let device = (!device.is_empty()).then_some(device.as_str());
                callback(selector, device);
            }),
        )
    }
}

/// Tabs for devices, with `all` of them first. Those that have no room are in a menu.
pub(crate) fn device_tabs(all: &str) -> Segments {
    let tabs = Segments::tabs(&[all]);
    // TRANSLATORS: The button at the end of a row of tabs, for the devices that have no room.
    tabs.set_more(tr(msg!("More")));
    tabs.set_hexpand(true);
    tabs.add_css_class("st-device-tabs");
    tabs
}

/// Moves what is in `rows` into a page that can change from one device to another one, and puts
/// `tabs` above it.
pub(crate) fn below_tabs(rows: &gtk::Box, tabs: &impl IsA<gtk::Widget>) -> Pages {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    while let Some(child) = rows.first_child() {
        rows.remove(&child);
        page.append(&child);
    }
    let pages = Pages::new(&[page.upcast_ref()]);
    rows.append(tabs);
    rows.append(&pages);
    pages
}

/// "all mice", "all touchpads", …: every device of type `kind`, inside a sentence.
pub(crate) fn all_of_type(kind: InputType) -> &'static str {
    // TRANSLATORS: Inside a sentence such as "Use the value of all mice".
    tr(match kind {
        InputType::Pointer => msg!("all mice"),
        InputType::Touchpad => msg!("all touchpads"),
        InputType::Keyboard => msg!("all keyboards"),
        InputType::Touch => msg!("all touchscreens"),
        InputType::TabletTool => msg!("all tablet pens"),
        InputType::TabletPad => msg!("all tablet pads"),
        InputType::Switch => msg!("all switches"),
    })
}

/// "All mice", "All touchpads", …: every device of type `kind`, as the first entry of a device
/// selector.
fn all_of_type_start(kind: InputType) -> &'static str {
    tr(match kind {
        InputType::Pointer => msg!("All mice"),
        InputType::Touchpad => msg!("All touchpads"),
        InputType::Keyboard => msg!("All keyboards"),
        InputType::Touch => msg!("All touchscreens"),
        InputType::TabletTool => msg!("All tablet pens"),
        InputType::TabletPad => msg!("All tablet pads"),
        InputType::Switch => msg!("All switches"),
    })
}

/// What a page says in place of the rows of type `kind` while none of its devices is connected
/// and nothing is stored for them.
pub(crate) fn none_connected(kind: InputType) -> &'static str {
    tr(match kind {
        InputType::Pointer => msg!("No mouse is connected. Its settings show up once one is."),
        InputType::Touchpad => {
            msg!("No touchpad is connected. Its settings show up once one is.")
        }
        InputType::Keyboard => {
            msg!("No keyboard is connected. Its settings show up once one is.")
        }
        InputType::Touch => {
            msg!("No touchscreen is connected. Its settings show up once one is.")
        }
        InputType::TabletTool => {
            msg!("No tablet pen is connected. Its settings show up once one is.")
        }
        InputType::TabletPad => {
            msg!("No tablet pad is connected. Its settings show up once one is.")
        }
        InputType::Switch => msg!("No switch is connected. Its settings show up once one is."),
    })
}

#[cfg(test)]
mod tests {
    use sway_things_core::command::input::InputType;

    use super::{all_of_type, all_of_type_start, none_connected};

    #[test]
    fn types_are_named_for_people() {
        assert_eq!(all_of_type_start(InputType::Pointer), "All mice");
        assert_eq!(all_of_type(InputType::Touchpad), "all touchpads");
        assert_eq!(
            none_connected(InputType::Touchpad),
            "No touchpad is connected. Its settings show up once one is."
        );
    }
}
