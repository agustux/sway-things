// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The "Number" row among the settings of the picked display: which number it has among the
//! displays connected now, remembered for their combination.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::sway_outputs::Output;
use sway_things_ui::{Row, Segments, TurnButton};

use crate::i18n::{msg, tr};
use crate::model::Model;
use crate::widgets::list::list_row;

/// The row, for the display picked above the settings.
#[derive(Debug, Clone)]
pub struct NumberRow {
    item: gtk::ListBoxRow,
    numbers: Segments,
    /// Goes back to the numbers from left to right, while others were chosen.
    reset: TurnButton,
    /// How many numbers there are.
    count: Rc<Cell<usize>>,
    /// The display the row is for.
    target: Rc<RefCell<Option<String>>>,
}

impl NumberRow {
    /// The row, applied through `model`.
    pub fn new(model: &Model) -> Self {
        let row = Row::new(tr(
            // TRANSLATORS: The title of the row that picks which number a display has: 1, 2, 3.
            msg!("Number"),
        ));
        Row::say(
            row.hint(),
            tr(msg!(
                "The display that had the number gets this one\u{2019}s. Workspaces can go by the \
                 numbers too."
            )),
        );
        let numbers = Segments::new(&[]);
        numbers.set_valign(gtk::Align::Center);
        numbers.update_property(&[gtk::accessible::Property::Label(tr(msg!(
            "Number of the display"
        )))]);
        let reset = TurnButton::back();
        reset.add_css_class("flat");
        reset.set_valign(gtk::Align::Center);
        reset.set_there(false);
        let title = tr(msg!("Number the displays from left to right"));
        reset.set_tooltip_text(Some(title));
        reset.update_property(&[gtk::accessible::Property::Label(title)]);
        row.controls().append(&reset);
        row.controls().append(&numbers);
        reset.connect_clicked(glib::clone!(
            #[weak]
            model,
            #[weak]
            numbers,
            move |_| {
                // The button goes with the numbers chosen.
                numbers.child_focus(gtk::DirectionType::TabForward);
                model.displays().reset_numbers();
            }
        ));
        let item = list_row(&row);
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
            reset,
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
        self.reset.set_there(model.displays().has_own_numbers());
        if self.count.replace(displays.len()) == displays.len() {
            self.numbers.show(Some(place));
        } else {
            let names: Vec<String> = (1..=displays.len()).map(|n| n.to_string()).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            self.numbers.set_names(&names, place);
        }
    }
}
