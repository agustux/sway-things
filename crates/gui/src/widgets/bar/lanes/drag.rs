// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Dragging a row: what is dragged, where it lands, the room the others make for it, and the folds
//! that open while it rests on them.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib};
use sway_things_core::bar::groups::{self, Place};
use sway_things_ui::Room;
use sway_things_ui::reorder::drag_picture;

use super::edit::{combine, move_to};
use super::focus::stay_folded;
use super::folding::lane_fold;
use super::rows::hint_of;
use super::{Kind, LANES, Lane};
use crate::i18n::{Msg, msg};
use crate::widgets::Dragged;
use crate::widgets::bar::Ctx;

/// What a drop onto the middle of an item does.
pub(super) const DROP_TO_GROUP: Msg = msg!("Drop to group");
/// How long a drag rests on a folded group or lane before it opens.
const SPRING: Duration = Duration::from_millis(600);

/// The payload of a dragged row: where it is.
pub(super) fn payload(place: Place) -> String {
    match place {
        Place::Lane(lane, index) => format!("{lane}\n{index}"),
        Place::Member(lane, group, member) => format!("{lane}\n{group}\n{member}"),
    }
}

/// The place a payload names.
pub(super) fn place_of(payload: &str) -> Option<Place> {
    let numbers: Vec<usize> = payload
        .split('\n')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match numbers[..] {
        [lane, index] if lane < LANES.len() => Some(Place::Lane(lane, index)),
        [lane, group, member] if lane < LANES.len() => Some(Place::Member(lane, group, member)),
        _ => None,
    }
}

/// Lets `row` be dragged as the item at `place`. The pointer carries `content`.
pub(super) fn drag_source(
    row: &gtk::ListBoxRow,
    content: &impl IsA<gtk::Widget>,
    place: Place,
    room: &Room,
) {
    let source = gtk::DragSource::new();
    source.set_actions(gdk::DragAction::MOVE);
    source.set_content(Some(&gdk::ContentProvider::for_value(
        &Dragged(payload(place)).to_value(),
    )));
    drag_picture(&source, content);
    room.follow(&source, row);
    row.add_controller(source);
}

/// Where a drop at a point lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Drop {
    /// Before this place.
    At(Place),
    /// Onto the item at this place: both become a group.
    Combine(Place),
}

/// Whether a group is dragged from `dragged`, which may be in another lane than the one it is
/// dragged over.
fn drags_group(ctx: &Ctx, dragged: Option<Place>) -> bool {
    match dragged {
        Some(Place::Lane(lane, index)) => LANES
            .get(lane)
            .and_then(|(key, _)| ctx.list(key).get(index).map(|name| groups::is_group(name)))
            .unwrap_or(false),
        _ => false,
    }
}

/// Where a drop at `x`, `y` of `lane` lands for the item at `dragged`, with the row to mark and
/// its class if it goes into a group or onto an item: before or after the row under the pointer, into a group or onto the middle of an
/// item; else at the end of the lane. A group goes into no group and onto no item.
fn landing(
    ctx: &Ctx,
    lane: &Lane,
    x: f64,
    y: f64,
    dragged: Option<Place>,
) -> (Drop, Option<(gtk::Widget, &'static str)>) {
    let rows = lane.rows.borrow();
    let end = (
        Drop::At(Place::Lane(lane.index, usize::MAX)),
        None::<(gtk::Widget, &'static str)>,
    );
    // The innermost row under the pointer: a member before its group's card.
    #[expect(clippy::cast_possible_truncation, reason = "pixels of a widget")]
    let point = gtk::graphene::Point::new(x as f32, y as f32);
    let under = |wanted: &dyn Fn(Kind) -> bool| {
        rows.iter()
            // A member of a folded group, or a row of a folded lane, is hidden with its list:
            // the drop goes to the group's card, or the lane's end.
            .filter(|(row, _, kind)| {
                wanted(*kind)
                    && row.is_visible()
                    && row.parent().is_some_and(|list| list.is_visible())
            })
            .find(|(row, _, _)| {
                row.compute_bounds(&lane.root)
                    .is_some_and(|bounds| bounds.contains_point(&point))
            })
            .cloned()
    };
    let found = under(&|kind| kind != Kind::Group).or_else(|| under(&|kind| kind == Kind::Group));
    let Some((row, at, kind)) = found else {
        return end;
    };
    let Some(point) = lane.root.compute_point(&row, &point) else {
        return end;
    };
    let fraction = f64::from(point.y()) / f64::from(row.height().max(1));
    let dragging_group = drags_group(ctx, dragged);
    let widget: gtk::Widget = row.upcast();
    match (kind, at) {
        (Kind::Member, Place::Member(lane_index, group, member)) => {
            if dragging_group {
                (Drop::At(Place::Lane(lane_index, group + 1)), None)
            } else if fraction < 0.5 {
                (Drop::At(at), None)
            } else {
                let after = Place::Member(lane_index, group, member + 1);
                (Drop::At(after), None)
            }
        }
        (Kind::Group, Place::Lane(lane_index, index)) => {
            if fraction < 0.2 || (dragging_group && fraction < 0.5) {
                (Drop::At(at), None)
            } else if dragging_group {
                (Drop::At(Place::Lane(lane_index, index + 1)), None)
            } else {
                // Into the group, at its end.
                let members = rows
                    .iter()
                    .filter(|(_, place, kind)| {
                        *kind == Kind::Member
                            && matches!(place, Place::Member(l, g, _) if *l == lane_index && *g == index)
                    })
                    .count();
                (
                    Drop::At(Place::Member(lane_index, index, members)),
                    Some((widget.clone(), "st-drop-into")),
                )
            }
        }
        (_, Place::Lane(lane_index, index)) => {
            let plain = dragged == Some(at) || dragging_group;
            if fraction < 0.3 || (plain && fraction < 0.5) {
                (Drop::At(at), None)
            } else if fraction > 0.7 || plain {
                (Drop::At(Place::Lane(lane_index, index + 1)), None)
            } else {
                (Drop::Combine(at), Some((widget.clone(), "st-drop-combine")))
            }
        }
        _ => end,
    }
}

/// Makes room in `lane` for a drop at `drop`. A drop onto an item needs none, and what is open stays.
fn make_room(lane: &Lane, drop: Drop) {
    let Drop::At(place) = drop else {
        return;
    };
    let rows = lane.rows.borrow();
    let row = rows.iter().find(|(_, at, _)| *at == place);
    let list = match place {
        Place::Lane(..) => Some(lane.list.clone()),
        Place::Member(_, group, _) => rows
            .iter()
            .find(|(_, at, _)| matches!(at, Place::Member(_, of, _) if *of == group))
            .and_then(|(row, _, _)| row.parent().and_downcast::<gtk::ListBox>()),
    };
    let room = &lane.folding.room;
    match list.filter(WidgetExt::is_mapped) {
        Some(list) => room.open(&list, row.map(|(row, _, _)| row.index())),
        // Folded away.
        None => room.close(),
    }
}

/// Whether the pointer at `x`, `y` of `lane` is where the last landing still counts: in the room, or
/// between two rows.
fn keeps_landing(lane: &Lane, x: f64, y: f64) -> bool {
    let room = &lane.folding.room;
    if room.is_at(&lane.root, x, y) {
        return true;
    }
    #[expect(clippy::cast_possible_truncation, reason = "pixels of a widget")]
    let point = gtk::graphene::Point::new(x as f32, y as f32);
    let has_room = room
        .place()
        .is_some_and(|(list, _)| list.is_ancestor(&lane.root));
    let at = lane.root.compute_point(&lane.list, &point);
    has_room
        && at.is_some_and(|at| {
            let rows = lane.rows.borrow();
            let shown = rows.iter().filter(|(row, _, _)| row.is_mapped());
            let (mut above, mut below) = (false, false);
            for area in shown.filter_map(|(row, _, _)| row.compute_bounds(&lane.list)) {
                if area.y() <= at.y() && at.y() <= area.y() + area.height() {
                    return false;
                }
                above |= area.y() + area.height() < at.y();
                below |= area.y() > at.y();
            }
            above && below
        })
}

/// Rows dropped onto lane `lane` land where [`landing`] says. While they are dragged, the others
/// make room there, or the group's frame or the hint "Drop to group" shows.
pub(super) fn drop_onto(ctx: &Rc<Ctx>, lane: &Rc<Lane>) {
    let target = gtk::DropTarget::new(Dragged::static_type(), gdk::DragAction::MOVE);
    target.set_preload(true);
    let marked: Rc<RefCell<Vec<gtk::Widget>>> = Rc::new(RefCell::new(Vec::new()));
    let unmark = {
        let marked = marked.clone();
        move || {
            for widget in marked.take() {
                for class in ["st-drop-combine", "st-drop-into"] {
                    widget.remove_css_class(class);
                }
                if let Some(hint) = widget.downcast_ref::<gtk::ListBoxRow>().and_then(hint_of) {
                    hint.set_visible(false);
                }
            }
        }
    };
    let dragged = |target: &gtk::DropTarget| -> Option<Place> {
        target
            .value()
            .and_then(|value| value.get::<Dragged>().ok())
            .and_then(|dragged| place_of(&dragged.0))
    };
    let motion_lane = Rc::downgrade(lane);
    let motion_ctx = Rc::downgrade(ctx);
    let motion_unmark = unmark.clone();
    target.connect_motion(move |target, x, y| {
        motion_unmark();
        let (Some(lane), Some(ctx)) = (motion_lane.upgrade(), motion_ctx.upgrade()) else {
            return gdk::DragAction::empty();
        };
        if keeps_landing(&lane, x, y) {
            lane.folding.stop_resting();
            return gdk::DragAction::MOVE;
        }
        let landed = landing(&ctx, &lane, x, y, dragged(target));
        if let (drop @ Drop::At(_), _) = landed {
            lane.folding.landed.set(Some(drop));
        }
        make_room(&lane, landed.0);
        // Resting on a folded group, or anywhere on a folded lane, opens it after a moment.
        let resting = match &landed {
            (_, Some((widget, "st-drop-into"))) => Some(widget.widget_name().to_string()),
            _ if !lane.list.is_visible() => Some(lane_fold(lane.index).to_owned()),
            _ => None,
        };
        lane.rest_on(&ctx, resting.as_deref());
        if let (_, Some((widget, class))) = landed {
            widget.add_css_class(class);
            if class == "st-drop-combine" {
                if let Some(hint) = widget.downcast_ref::<gtk::ListBoxRow>().and_then(hint_of) {
                    hint.set_visible(true);
                }
            }
            marked.borrow_mut().push(widget);
        }
        gdk::DragAction::MOVE
    });
    let leave_unmark = unmark.clone();
    let leave_lane = Rc::downgrade(lane);
    let leave_ctx = Rc::downgrade(ctx);
    target.connect_leave(move |_| {
        leave_unmark();
        if let (Some(lane), Some(ctx)) = (leave_lane.upgrade(), leave_ctx.upgrade()) {
            lane.folding.room.close();
            lane.close_opened(&ctx);
        }
    });
    let weak = Rc::downgrade(ctx);
    let drop_lane = Rc::downgrade(lane);
    target.connect_drop(move |_, value, x, y| {
        unmark();
        let (Some(ctx), Some(lane)) = (weak.upgrade(), drop_lane.upgrade()) else {
            return false;
        };
        lane.folding.stop_resting();
        let Some(from) = value
            .get::<Dragged>()
            .ok()
            .and_then(|dragged| place_of(&dragged.0))
        else {
            return false;
        };
        let kept = lane.folding.landed.take();
        let kept = kept.filter(|_| keeps_landing(&lane, x, y));
        let drop = kept.unwrap_or_else(|| landing(&ctx, &lane, x, y, Some(from)).0);
        lane.close_opened(&ctx);
        let changes = match drop {
            Drop::Combine(onto) => combine(&ctx, from, onto),
            Drop::At(to) => move_to(&ctx, from, to),
        };
        if changes {
            // The lanes are filled again once the change is stored.
            lane.folding.room.hold();
        }
        stay_folded();
        true
    });
    lane.root.add_controller(target);
}

impl Lane {
    /// Opens the fold `id` once a drag rested on it for [`SPRING`], if it shows folded; `None`
    /// when the drag rests on no fold.
    fn rest_on(&self, ctx: &Rc<Ctx>, id: Option<&str>) {
        let resting = self
            .folding
            .resting
            .borrow()
            .as_ref()
            .map(|(at, _)| at.clone());
        if resting.as_deref() == id {
            return;
        }
        self.folding.stop_resting();
        let Some(id) = id.filter(|id| self.shows_folded(ctx, id, false)) else {
            return;
        };
        let weak = Rc::downgrade(ctx);
        let me = self.me.clone();
        let opened = id.to_owned();
        let timer = glib::timeout_add_local_once(SPRING, move || {
            let (Some(ctx), Some(lane)) = (weak.upgrade(), me.upgrade()) else {
                return;
            };
            lane.folding.resting.replace(None);
            lane.folding.opened.borrow_mut().insert(opened);
            lane.apply(&ctx);
        });
        self.folding.resting.replace(Some((id.to_owned(), timer)));
    }

    /// Folds again what a drag opened, once it left or dropped.
    fn close_opened(&self, ctx: &Ctx) {
        self.folding.stop_resting();
        if !self.folding.opened.borrow().is_empty() {
            self.folding.opened.borrow_mut().clear();
            self.apply(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dragged_row_says_where_it_is() {
        assert_eq!(
            place_of(&payload(Place::Member(2, 3, 4))),
            Some(Place::Member(2, 3, 4))
        );
        assert_eq!(place_of("9\n1"), None);
    }
}
