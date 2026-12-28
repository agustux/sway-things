// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The picker of the output the rows are for: tabs for the outputs by number, with every output at
//! once first.
use std::cell::RefCell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::sway_outputs::Output;
use sway_things_ui::Segments;

use super::ALL_DISPLAYS;
use super::canvas::short_label;
use crate::i18n::{msg, tr, trf};
use crate::widgets::device_selector::device_tabs;

/// What the tab of an output says: its number and short name as on its tile, and that it is off
/// or not connected.
fn short_entry(number: usize, output: &Output) -> String {
    let label = short_label(output);
    if !output.is_connected() {
        trf(
            // TRANSLATORS: A display in the tabs of displays: its number and name.
            msg!("{number}  {label} (not connected)"),
            &[("number", &number), ("label", &label)],
        )
    } else if output.is_enabled() {
        format!("{number}  {label}")
    } else {
        trf(
            // TRANSLATORS: A display in the tabs of displays: its number and short name.
            msg!("{number}  {label} (off)"),
            &[("number", &number), ("label", &label)],
        )
    }
}

/// The tooltip of a tab: the number of the output, make and model, and its name or that it is off
/// (for the closed lid, `lid_off`) or not connected.
fn entry(number: usize, output: &Output, lid_off: bool) -> String {
    let label = output.label();
    if !output.is_connected() {
        trf(
            // TRANSLATORS: A display in the tabs of displays: its number and name.
            msg!("{number}  {label} (not connected)"),
            &[("number", &number), ("label", &label)],
        )
    } else if !output.is_enabled() && lid_off {
        trf(
            // TRANSLATORS: A display in the tooltip of its tab: its number, name and connector;
            // the laptop's own panel, which Sway Things turned off as the lid is closed.
            msg!("{number}  {label} \u{b7} {name} (off while the lid is closed)"),
            &[
                ("number", &number),
                ("label", &label),
                ("name", &output.name()),
            ],
        )
    } else if !output.is_enabled() {
        trf(
            // TRANSLATORS: A display in the tooltip of its tab: its number, name and connector.
            msg!("{number}  {label} \u{b7} {name} (off)"),
            &[
                ("number", &number),
                ("label", &label),
                ("name", &output.name()),
            ],
        )
    } else if label == output.name() {
        format!("{number}  {label}")
    } else {
        format!("{number}  {label} \u{b7} {}", output.name())
    }
}

/// Picks the output the rows are for: every output at once, or one of them.
#[derive(Debug, Clone)]
pub struct OutputPicker {
    tabs: Segments,
    labels: Rc<RefCell<Vec<String>>>,
    /// The whole names, as the tooltips say them.
    details: Rc<RefCell<Vec<String>>>,
    /// The output of each tab after the first, which is every output.
    identifiers: Rc<RefCell<Vec<String>>>,
}

impl Default for OutputPicker {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputPicker {
    /// A picker with only "All displays".
    pub fn new() -> Self {
        Self {
            tabs: device_tabs(tr(ALL_DISPLAYS)),
            labels: Rc::new(RefCell::new(vec![tr(ALL_DISPLAYS).to_owned()])),
            details: Rc::default(),
            identifiers: Rc::default(),
        }
    }

    /// The tabs.
    pub fn tabs(&self) -> &Segments {
        &self.tabs
    }

    /// What the tabs say, in order: every output first.
    pub fn labels(&self) -> Vec<String> {
        self.labels.borrow().clone()
    }

    /// The output picked, or `None` for every output.
    pub fn selected(&self) -> Option<String> {
        let index = self.tabs.picked()?;
        self.identifiers
            .borrow()
            .get(index.checked_sub(1)?)
            .cloned()
    }

    /// Picks the output `identifier`, or with `None` every output, without telling.
    pub fn select(&self, identifier: Option<&str>) {
        self.tabs.show(Some(self.index_of(identifier)));
    }

    /// The index of the tab of the output `identifier`, the first one for every output.
    pub(super) fn index_of(&self, identifier: Option<&str>) -> usize {
        identifier
            .and_then(|identifier| self.number(identifier))
            .unwrap_or_default()
    }

    /// The number of the output `identifier`, as the canvas and the picker show it: its place
    /// in the order of the numbers, counting from 1.
    pub fn number(&self, identifier: &str) -> Option<usize> {
        self.identifiers
            .borrow()
            .iter()
            .position(|known| known == identifier)
            .map(|index| index + 1)
    }

    /// Lists `outputs`, which are in the order of their numbers; the output picked stays picked while it is listed.
    pub(super) fn update(&self, outputs: &[Output]) {
        let picked = self.selected();
        let lid_off = sway_things_core::outputs::lid::noted_in_session();
        let identifiers: Vec<String> = outputs
            .iter()
            .map(|output| output.identifier().to_owned())
            .collect();
        let numbered = || (1..).zip(outputs);
        let shown: Vec<String> = std::iter::once(tr(ALL_DISPLAYS).to_owned())
            .chain(numbered().map(|(number, output)| short_entry(number, output)))
            .collect();
        let details: Vec<String> = numbered()
            .map(|(number, output)| {
                let noted = lid_off.iter().any(|name| name == output.name());
                entry(number, output, noted)
            })
            .collect();
        if *self.identifiers.borrow() != identifiers || shown != self.labels() {
            self.identifiers.replace(identifiers);
            let names: Vec<&str> = shown.iter().map(String::as_str).collect();
            self.tabs
                .set_names(&names, self.index_of(picked.as_deref()));
            self.labels.replace(shown);
        } else if *self.details.borrow() == details {
            return;
        }
        for (index, detail) in (1..).zip(&details) {
            if let Some(tab) = self.tabs.option(index) {
                tab.set_tooltip_text(Some(detail));
            }
        }
        self.details.replace(details);
    }

    /// Calls `callback` with the output the user picked, or `None` for every output.
    pub(super) fn connect_picked<F: Fn(Option<&str>) + 'static>(&self, callback: F) {
        // Not the picker itself: the tabs would keep themselves alive.
        let identifiers = Rc::clone(&self.identifiers);
        self.tabs.connect_picked(move |_, index| {
            let picked = usize::try_from(index)
                .ok()
                .and_then(|index| index.checked_sub(1))
                .and_then(|index| identifiers.borrow().get(index).cloned());
            callback(picked.as_deref());
        });
    }

    /// The picker without keeping its widgets alive, for handlers of other objects.
    pub(super) fn downgrade(&self) -> WeakPicker {
        WeakPicker {
            tabs: self.tabs.downgrade(),
            labels: Rc::clone(&self.labels),
            details: Rc::clone(&self.details),
            identifiers: Rc::clone(&self.identifiers),
        }
    }
}

/// An [`OutputPicker`] whose widgets may be gone.
#[derive(Debug)]
pub(super) struct WeakPicker {
    tabs: glib::WeakRef<Segments>,
    labels: Rc<RefCell<Vec<String>>>,
    details: Rc<RefCell<Vec<String>>>,
    identifiers: Rc<RefCell<Vec<String>>>,
}

impl WeakPicker {
    pub(super) fn upgrade(&self) -> Option<OutputPicker> {
        Some(OutputPicker {
            tabs: self.tabs.upgrade()?,
            labels: Rc::clone(&self.labels),
            details: Rc::clone(&self.details),
            identifiers: Rc::clone(&self.identifiers),
        })
    }
}
