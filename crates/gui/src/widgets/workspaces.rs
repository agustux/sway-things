// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The map of the Workspaces page: which workspace goes on which display, for the displays
//! connected now.
//!
//! A screen per display that takes workspaces ([`Places`]), in the order of their numbers, holds the numbers
//! the placement rule gives it ([`DisplaysController::placement`]). A click on a number sends it to
//! the next display; dragging it onto another one puts it there. Either makes the placement
//! fixed for this combination of displays ([`DisplaysController::fix_placement`]), starting from
//! what the rule gave.
//! A named workspace shows its name under its number.
//! While sway places the workspaces itself, the map is hidden.
//!
//! [`DisplaysController::placement`]: crate::model::DisplaysController::placement
//! [`DisplaysController::fix_placement`]: crate::model::DisplaysController::fix_placement

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::outputs::names;
use sway_things_core::outputs::workspaces::{Chosen, Rule};
use sway_things_ui::Places;
use sway_things_ui::places::Thing;

use super::Place;
use super::displays::short_label;
use super::note::Note;
use crate::i18n::{msg, tr, trf};
use crate::model::Model;
use crate::style;

/// The map, applied through `model`.
#[derive(Debug, Clone)]
pub struct WorkspaceMap {
    root: gtk::Box,
    card: gtk::Box,
    places: Places,
    /// The displays of the places, by their names in the settings.
    displays: Rc<RefCell<Vec<String>>>,
    note: gtk::Label,
    /// What was chosen before a click on a number that makes the rule fixed, until it is.
    before: Rc<RefCell<Option<Chosen>>>,
    /// Whether the note offers to undo that.
    can_undo: Rc<Cell<bool>>,
}

impl WorkspaceMap {
    /// The map, following `model` until it is gone.
    pub fn new(model: &Model) -> Self {
        let places = Places::new();
        places.set_hint(tr(msg!("Click to send it to the next display, or drag it")));
        let displays: Rc<RefCell<Vec<String>>> = Rc::default();
        let before: Rc<RefCell<Option<Chosen>>> = Rc::default();
        places.connect_moved(glib::clone!(
            #[weak]
            model,
            #[strong]
            displays,
            #[strong]
            before,
            move |workspace, place| {
                let display = displays.borrow().get(place).cloned();
                if let Some(display) = display {
                    if !is_fixed(&model) && before.borrow().is_none() {
                        before.replace(model.displays().chosen_placement());
                    }
                    model.displays().fix_placement(workspace, &display);
                }
            }
        ));
        let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
        crate::widgets::list::card(&card, crate::widgets::list::Card::Regular);
        card.append(&places);
        let note = gtk::Label::new(None);
        crate::widgets::text::wrap(&note);
        note.add_css_class(style::DIM);
        let root = gtk::Box::new(gtk::Orientation::Vertical, 12);
        root.add_css_class("st-workspace-map");
        root.append(&card);
        root.append(&note);
        let map = Self {
            root,
            card,
            places,
            displays,
            note,
            before,
            can_undo: Rc::default(),
        };
        map.update(model);
        let weak = map.root.downgrade();
        let shown = map.clone();
        let handler = RefCell::new(Some(model.connect_changed(move |model| {
            // Until a number that was moved is stored, the model still has it where it was. It
            // says that it changed once more when it is done.
            if weak.upgrade().is_some() && !model.is_busy() {
                shown.update(model);
                shown.offer_undo(model);
            }
        })));
        map.root.connect_destroy(glib::clone!(
            #[weak]
            model,
            move |_| {
                if let Some(handler) = handler.take() {
                    model.disconnect(handler);
                }
            }
        ));
        map
    }

    /// The widget to show.
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Offers to undo what a click on a number changed besides its place: the rule, once it became
    /// fixed. The offer goes with that rule.
    fn offer_undo(&self, model: &Model) {
        let is_fixed = is_fixed(model);
        let before = self.before.take();
        if let Some(before) = before.filter(|_| is_fixed) {
            self.can_undo.set(true);
            let undo = glib::clone!(
                #[weak]
                model,
                move || model.displays().unfix_placement(before.clone())
            );
            Note::new(&self.root, undo).show(tr(msg!("The placement is fixed now")));
        } else if !is_fixed && self.can_undo.replace(false) {
            super::note::close(self.root.upcast_ref());
        }
    }

    /// Shows the placement of `model` for the displays connected now.
    fn update(&self, model: &Model) {
        let placement = model.displays().placement().unwrap_or_default();
        let displays = displays(model);
        self.root
            .set_visible(!placement.is_empty() || model.outputs().is_none());
        let is_arranged = displays.len() > 1;
        self.card.set_visible(is_arranged);
        self.note.set_text(if displays.is_empty() {
            tr(msg!(
                "The displays show here while Sway Things runs in a sway session"
            ))
        } else if is_arranged {
            tr(msg!(
                "Click a number to send it to the next display, or drag it to another one. That fixes \
                 the placement for these displays, while other combinations start round robin."
            ))
        } else {
            tr(msg!(
                "With one display, every workspace is on it. Connect another one to arrange them."
            ))
        });
        let (ids, names): (Vec<String>, Vec<String>) = displays.into_iter().unzip();
        let things = things(model, &placement, &ids, &names);
        self.displays.replace(ids);
        self.show(&names, &things);
    }

    /// Shows `things` on the places `names`. If they are built anew, the number with the focus
    /// keeps it, and the page keeps its place ([`Place`]).
    fn show(&self, names: &[String], things: &[Thing]) {
        if self.places.holds(names, things) {
            self.places.show(names, things);
            return;
        }
        let place = Place::of(&self.root);
        let focused = place.as_ref().and_then(Place::focus).and_then(|focus| {
            let old = self.places.things().into_iter().enumerate();
            old.map(|(at, thing)| (self.places.button(at), thing.id))
                .find(|(button, _)| button.as_ref().is_some_and(|button| button == focus))
        });
        if let Some(place) = &place {
            place.release(&self.places);
        }
        self.places.show(names, things);
        if let Some(place) = place {
            let focus = focused.and_then(|(_, id)| {
                let at = things.iter().position(|thing| thing.id == id)?;
                self.places.button(at)
            });
            place.restore(focus.map(Cast::upcast));
        }
    }
}

/// Whether the workspaces stay where the user put them.
fn is_fixed(model: &Model) -> bool {
    let state = model.state();
    state.is_some_and(|state| Rule::of(&state) == Rule::Fixed)
}

/// The displays that take workspaces, by their numbers: the name in the settings, and the number and
/// name to show.
fn displays(model: &Model) -> Vec<(String, String)> {
    let mirrors = model.displays().mirrors().unwrap_or_default();
    let shown = model.displays().numbered().into_iter().zip(1..);
    shown
        .filter(|(output, _)| {
            output.is_connected()
                && output.is_enabled()
                && !mirrors.contains_key(output.identifier())
        })
        .map(|(output, number)| {
            let label = format!("{number}  {}", short_label(&output));
            (output.identifier().to_owned(), label)
        })
        .collect()
}

/// The workspaces of `placement` in the order of their numbers, each on its display of `ids`, which
/// are shown as `displays`.
fn things(
    model: &Model,
    placement: &BTreeMap<String, String>,
    ids: &[String],
    displays: &[String],
) -> Vec<Thing> {
    let named = model
        .state()
        .map(|state| names::names(&state))
        .unwrap_or_default();
    let mut workspaces: Vec<(&String, &String)> = placement.iter().collect();
    workspaces.sort_by_key(|(name, _)| name.parse::<u32>().unwrap_or(u32::MAX));
    workspaces
        .into_iter()
        .filter_map(|(name, display)| {
            let place = ids.iter().position(|id| id == display)?;
            let number = name.parse::<u32>().ok();
            let own = number.and_then(|number| Some((number, named.get(&number)?)));
            let full = own.map_or_else(
                || name.clone(),
                |(number, own)| names::full_name(number, own),
            );
            Some(Thing {
                id: name.clone(),
                text: name.clone(),
                detail: own.map(|(_, own)| own.clone()).unwrap_or_default(),
                label: trf(
                    msg!("Workspace {name}, on {display}"),
                    &[("name", &full), ("display", displays.get(place)?)],
                ),
                place,
            })
        })
        .collect()
}
