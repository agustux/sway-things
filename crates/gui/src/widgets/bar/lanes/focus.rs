// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The focus: it follows a moved row, and goes to what folded the row it was on.

use gtk::prelude::*;
use sway_things_core::bar::Modules;
use sway_things_core::bar::groups::{self, Place};
use sway_things_core::registry::Page;

use super::folding::lane_fold;
use super::{FOCUS, Lane};
use crate::widgets::bar::Ctx;

/// The widget that has the focus in the window of `widget`.
pub(super) fn focus_of(widget: &impl IsA<gtk::Widget>) -> Option<gtk::Widget> {
    widget.root().and_then(|root| root.focus())
}

/// The row that gets the focus once its lane is shown again, after a move.
#[derive(Debug, Clone)]
pub(super) struct Focus {
    pub(super) place: Place,
    /// The name of the item there. The lists and the definitions are stored one after the other,
    /// and until all are, another item may be at that place.
    pub(super) name: String,
    /// Whether the folds that hide the row unfold. After a drop they don't, and the focus goes to
    /// the group's card or the lane's heading.
    pub(super) unfold: bool,
}

/// Gives the focus to the item at `place` of `lists` and `modules`, as they are after a change,
/// once its lane shows it there.
pub(super) fn focus_next(lists: &[Vec<String>], modules: &Modules, place: Place) {
    let name = groups::at(lists, modules, place);
    FOCUS.with(|focus| {
        focus.replace(name.map(|name| Focus {
            place,
            name,
            unfold: true,
        }))
    });
}

/// Leaves what hides the row that gets the focus next folded: it was dropped there.
pub(super) fn stay_folded() {
    FOCUS.with(|focus| {
        if let Some(focus) = focus.borrow_mut().as_mut() {
            focus.unfold = false;
        }
    });
}

impl Lane {
    /// Gives the focus that was in what is folded now (`focus`, taken before) to what folded it.
    pub(super) fn keep_focus(&self, focus: Option<&gtk::Widget>) {
        let Some(focus) = focus else { return };
        if !self.list.is_visible() && focus.is_ancestor(&self.list) {
            self.heading.grab_focus();
            return;
        }
        for group in self.groups.borrow().iter() {
            if !group.inner.is_visible() && focus.is_ancestor(&group.inner) {
                group.row.grab_focus();
            }
        }
    }

    /// Opens what hides `place` (its lane, and its group), and stores that: an item was moved
    /// there with the keyboard or a menu. What _Find an Item_ opened hides nothing, and stays
    /// stored as folded.
    fn reveal(&self, ctx: &Ctx, place: Place) {
        if !self.list.get_visible() {
            ctx.model()
                .set_collapsed(Page::Bar, lane_fold(self.index), false);
        }
        if let Place::Member(_, group, _) = place {
            let id = self
                .groups
                .borrow()
                .iter()
                .find(|fold| fold.index == group && !fold.inner.get_visible())
                .map(|fold| fold.id.clone());
            if let Some(id) = id {
                ctx.model().set_collapsed(Page::Bar, &id, false);
            }
        }
        self.apply(ctx);
    }

    /// Gives the focus to the moved row, `wanted`, or else to the row at `focused`, which had it
    /// before the rows were built again. The lists and the definitions are stored one after the
    /// other: a moved row may show only once both are, so the focus waits for it.
    pub(super) fn focus_row(&self, ctx: &Ctx, wanted: Option<&Focus>, focused: Option<Place>) {
        let target = wanted.map_or(focused, |wanted| Some(wanted.place));
        let found = self
            .rows
            .borrow()
            .iter()
            .find(|(row, place, _)| {
                Some(*place) == target
                    && wanted.is_none_or(|wanted| row.widget_name() == wanted.name.as_str())
            })
            .map(|(row, place, _)| (row.clone(), *place));
        let Some((row, place)) = found else { return };
        if let Some(wanted) = wanted {
            if wanted.unfold {
                // A row moved into a folded group or lane opens it, to be seen.
                self.reveal(ctx, place);
            }
            FOCUS.with(|focus| focus.replace(None));
        }
        row.grab_focus();
        self.keep_focus(Some(row.upcast_ref()));
    }
}
