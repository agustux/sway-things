// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The "Number" row among the settings of the picked display: which number it has among the
//! displays connected now, remembered for their combination.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::sway_outputs::Output;
use sway_things_ui::Segments;

use crate::i18n::{msg, tr};
use crate::model::Model;

/// The row, for the display picked above the settings.
#[derive(Debug, Clone)]
pub struct NumberRow {
    item: gtk::ListBoxRow,
    numbers: Segments,
    /// How many numbers there are.
    count: Rc<Cell<usize>>,
    /// The display the row is for.
    target: Rc<RefCell<Option<String>>>,
}

impl NumberRow {
    /// The row, applied through `model`.
    pub fn new(model: &Model) -> Self {
        let title = gtk::Label::new(Some(tr(
            // TRANSLATORS: The title of the row that picks which number a display has: 1, 2, 3.
            msg!("Number"),
        )));
        title.set_xalign(0.0);
        title.add_css_class("st-row-title");
        let subtitle = gtk::Label::new(Some(tr(msg!(
            "Workspaces go to the displays in this order. The display that had the number gets \
             this one\u{2019}s."
        ))));
        crate::widgets::text::wrap(&subtitle);
        subtitle.add_css_class(crate::style::DIM);
        let texts = gtk::Box::new(gtk::Orientation::Vertical, 3);
        texts.set_hexpand(true);
        texts.set_valign(gtk::Align::Center);
        texts.append(&title);
        texts.append(&subtitle);
        let numbers = Segments::new(&[]);
        numbers.set_valign(gtk::Align::Center);
        numbers.update_property(&[gtk::accessible::Property::Label(tr(msg!(
            "Number of the display"
        )))]);
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 24);
        content.add_css_class("st-mirror-row");
        content.append(&texts);
        content.append(&numbers);
        let item = gtk::ListBoxRow::new();
        item.set_activatable(false);
        item.set_focusable(false);
        item.set_child(Some(&content));
        let target: Rc<RefCell<Option<String>>> = Rc::default();
        numbers.connect_picked(glib::clone!(
            #[weak]
            model,
            #[strong]
            target,
            move |_, index| {
                let display = target.borrow().clone();
                if let (Some(display), Ok(index)) = (display, usize::try_from(index)) {
                    model.displays().set_number(&display, index + 1);
                }
            }
        ));
        Self {
            item,
            numbers,
            count: Rc::default(),
            target,
        }
    }

    /// The row to put among the settings of the displays.
    pub fn item(&self) -> &gtk::ListBoxRow {
        &self.item
    }

    /// Shows the number of the display `target`; hidden for every display at once, for one that
    /// isn't connected, and with a single display.
    pub fn update(&self, model: &Model, target: Option<&str>) {
        // Until a new number is stored, the model still has the old one.
        let same = self.target.borrow().as_deref() == target;
        if same && model.is_busy() {
            return;
        }
        let mut displays = model.displays().numbered();
        displays.retain(Output::is_connected);
        let place = displays
            .iter()
            .position(|output| Some(output.identifier()) == target);
        self.item.set_visible(place.is_some() && displays.len() > 1);
        self.target.replace(target.map(str::to_owned));
        let Some(place) = place else {
            return;
        };
        if self.count.replace(displays.len()) == displays.len() {
            self.numbers.show(Some(place));
        } else {
            let names: Vec<String> = (1..=displays.len()).map(|n| n.to_string()).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            self.numbers.set_names(&names, place);
        }
    }
}
