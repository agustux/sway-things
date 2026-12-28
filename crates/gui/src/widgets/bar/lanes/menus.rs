// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The menus of the rows and the groups' cards, and the keys that do the same.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};
use sway_things_core::bar::groups::{Drawer, Place};

use super::edit::{group_with, move_to, remove, set_drawer, step, ungroup};
use super::{LANES, lane_toward};
use crate::i18n::{Msg, msg, msg_plural, ntrf, tr, trf};
use crate::widgets::bar::{Ctx, dialog};
use crate::widgets::note::Note;

/// The menu's move to another lane.
const MOVE_TO: Msg = msg!("Move to {lane}");

/// What an entry of a menu does, with the widget the menu belongs to.
type Action = Box<dyn Fn(&Rc<Ctx>, &gtk::Widget)>;

/// An entry of a menu: its text, whether it is on (a check mark) where it can be, whether it
/// can be picked, and what it does.
pub(super) struct Entry {
    label: String,
    checked: Option<bool>,
    sensitive: bool,
    action: Action,
}

impl Entry {
    #[expect(
        clippy::unnecessary_wraps,
        reason = "an entry of a menu's list, in which `None` is a separator"
    )]
    pub(super) fn new(label: &str, sensitive: bool, action: Action) -> Option<Self> {
        Some(Self {
            label: label.to_owned(),
            checked: None,
            sensitive,
            action,
        })
    }

    #[expect(
        clippy::unnecessary_wraps,
        reason = "an entry of a menu's list, in which `None` is a separator"
    )]
    fn check(label: &str, checked: bool, action: Action) -> Option<Self> {
        Some(Self {
            label: label.to_owned(),
            checked: Some(checked),
            sensitive: true,
            action,
        })
    }
}

/// A menu of `entries`; `None` separates them.
pub(super) fn popover(ctx: &Rc<Ctx>, entries: Vec<Option<Entry>>) -> gtk::Popover {
    let popover = gtk::Popover::new();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.add_css_class("st-bar-menu");
    for entry in entries {
        let Some(entry) = entry else {
            content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
            continue;
        };
        let button = gtk::Button::new();
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        if let Some(checked) = entry.checked {
            let mark = gtk::Image::from_icon_name("object-select-symbolic");
            mark.set_opacity(if checked { 1.0 } else { 0.0 });
            mark.set_accessible_role(gtk::AccessibleRole::Presentation);
            line.append(&mark);
            button.set_accessible_role(gtk::AccessibleRole::Checkbox);
            button.update_state(&[gtk::accessible::State::Checked(if checked {
                gtk::AccessibleTristate::True
            } else {
                gtk::AccessibleTristate::False
            })]);
        }
        let label = gtk::Label::new(Some(&entry.label));
        label.set_xalign(0.0);
        line.append(&label);
        button.set_child(Some(&line));
        button.update_property(&[gtk::accessible::Property::Label(&entry.label)]);
        crate::widgets::menu::style_item(&button);
        button.set_sensitive(entry.sensitive);
        let weak = Rc::downgrade(ctx);
        let weak_popover = popover.downgrade();
        let action = entry.action;
        button.connect_clicked(move |button| {
            let anchor = weak_popover
                .upgrade()
                .and_then(|popover| {
                    popover.popdown();
                    popover.parent()
                })
                .unwrap_or_else(|| button.clone().upcast());
            if let Some(ctx) = weak.upgrade() {
                action(&ctx, &anchor);
            }
        });
        content.append(&button);
    }
    popover.set_child(Some(&content));
    popover
}

/// Opens a menu of `entries` at `anchor`, gone again once closed.
pub(super) fn popup(ctx: &Rc<Ctx>, anchor: &gtk::Widget, entries: Vec<Option<Entry>>) {
    let menu = popover(ctx, entries);
    menu.set_parent(anchor);
    menu.connect_closed(|menu| {
        let menu = menu.clone();
        glib::idle_add_local_once(move || menu.unparent());
    });
    menu.popup();
}

/// The moves of the item at `place` (one of `count` in its lane) to the other lanes.
fn lane_moves(place: Place, entries: &mut Vec<Option<Entry>>) {
    let Place::Lane(lane, _) = place else {
        return;
    };
    for (other, (_, title)) in LANES.iter().enumerate() {
        if other == lane {
            continue;
        }
        entries.push(Entry::new(
            &trf(MOVE_TO, &[("lane", &tr(*title))]),
            true,
            Box::new(move |ctx, _| {
                move_to(ctx, place, Place::Lane(other, usize::MAX));
            }),
        ));
    }
}

/// The menu of the item at `place` of a lane (one of `count`).
pub(super) fn item_menu(place: Place, count: usize, name: &str, note: &Note) -> Vec<Option<Entry>> {
    let Place::Lane(_, index) = place else {
        return Vec::new();
    };
    let item = name.to_owned();
    let mut entries = vec![
        Entry::new(
            tr(msg!("Settings…")),
            true,
            Box::new(move |ctx, anchor| dialog::open(ctx, anchor, &item)),
        ),
        Entry::new(
            tr(msg!("Group With…")),
            count > 1,
            Box::new(move |ctx, anchor| group_with(ctx, anchor, place)),
        ),
        None,
        Entry::new(
            tr(msg!("Move Up")),
            index > 0,
            Box::new(move |ctx, _| step(ctx, place, -1)),
        ),
        Entry::new(
            tr(msg!("Move Down")),
            index + 1 < count,
            Box::new(move |ctx, _| step(ctx, place, 1)),
        ),
    ];
    lane_moves(place, &mut entries);
    let note = note.clone();
    entries.push(None);
    entries.push(Entry::new(
        tr(msg!("Remove")),
        true,
        Box::new(move |ctx, _| remove(ctx, place, &note)),
    ));
    entries
}

/// The menu of the member at `place` of a group (one of `count`), a drawer or not.
pub(super) fn member_menu(
    place: Place,
    count: usize,
    name: &str,
    drawer: bool,
    note: &Note,
) -> Vec<Option<Entry>> {
    let Place::Member(lane, group, member) = place else {
        return Vec::new();
    };
    let item = name.to_owned();
    let mut entries = vec![
        Entry::new(
            tr(msg!("Settings…")),
            true,
            Box::new(move |ctx, anchor| dialog::open(ctx, anchor, &item)),
        ),
        None,
    ];
    if drawer {
        entries.push(Entry::new(
            tr(msg!("Make Always Shown")),
            member > 0,
            Box::new(move |ctx, _| {
                move_to(ctx, place, Place::Member(lane, group, 0));
            }),
        ));
    }
    entries.push(Entry::new(
        tr(msg!("Move Up")),
        member > 0,
        Box::new(move |ctx, _| step(ctx, place, -1)),
    ));
    entries.push(Entry::new(
        tr(msg!("Move Down")),
        member + 1 < count,
        Box::new(move |ctx, _| step(ctx, place, 1)),
    ));
    entries.push(Entry::new(
        tr(msg!("Move Out of the Group")),
        true,
        Box::new(move |ctx, _| {
            move_to(ctx, place, Place::Lane(lane, group + 1));
        }),
    ));
    let note = note.clone();
    entries.push(None);
    entries.push(Entry::new(
        tr(msg!("Remove")),
        true,
        Box::new(move |ctx, _| remove(ctx, place, &note)),
    ));
    entries
}

/// The menu of the group `name` at `place` (one of `count` in its lane, with `members` items):
/// rename, drawer or not, where it opens, ungroup.
pub(super) fn group_menu(
    place: Place,
    count: usize,
    name: &str,
    drawer: Option<Drawer>,
    members: usize,
    note: &Note,
    editable: &gtk::EditableLabel,
) -> Vec<Option<Entry>> {
    let Place::Lane(_, index) = place else {
        return Vec::new();
    };
    let weak_editable = editable.downgrade();
    let group = name.to_owned();
    let mut entries = vec![Entry::new(
        tr(msg!("Rename")),
        true,
        Box::new(move |_, _| {
            if let Some(editable) = weak_editable.upgrade() {
                editable.grab_focus();
                editable.start_editing();
            }
        }),
    )];
    let toggled = group.clone();
    entries.push(Entry::check(
        tr(msg!("Show the Others Only on Hover")),
        drawer.is_some(),
        Box::new(move |ctx, _| {
            let wanted = match drawer {
                Some(_) => None,
                None => Some(Drawer::default()),
            };
            set_drawer(ctx, &toggled, wanted);
        }),
    ));
    if let Some(drawer) = drawer {
        for (to_left, label) in [
            (true, msg!("Open Toward the Left")),
            (false, msg!("Open Toward the Right")),
        ] {
            let group = group.clone();
            entries.push(Entry::check(
                tr(label),
                drawer.to_left == to_left,
                Box::new(move |ctx, _| {
                    set_drawer(ctx, &group, Some(Drawer { to_left, ..drawer }));
                }),
            ));
        }
        let group = group.clone();
        entries.push(Entry::check(
            tr(msg!("Open on Click Instead")),
            drawer.on_click,
            Box::new(move |ctx, _| {
                set_drawer(
                    ctx,
                    &group,
                    Some(Drawer {
                        on_click: !drawer.on_click,
                        ..drawer
                    }),
                );
            }),
        ));
    }
    entries.push(None);
    entries.push(Entry::new(
        tr(msg!("Settings…")),
        true,
        Box::new(move |ctx, anchor| dialog::open(ctx, anchor, &group)),
    ));
    entries.push(Entry::new(
        tr(msg!("Move Up")),
        index > 0,
        Box::new(move |ctx, _| step(ctx, place, -1)),
    ));
    entries.push(Entry::new(
        tr(msg!("Move Down")),
        index + 1 < count,
        Box::new(move |ctx, _| step(ctx, place, 1)),
    ));
    lane_moves(place, &mut entries);
    entries.push(None);
    entries.push(Entry::new(
        tr(msg!("Ungroup")),
        true,
        Box::new(move |ctx, _| ungroup(ctx, place)),
    ));
    let note = note.clone();
    entries.push(Entry::new(
        &ntrf(
            msg_plural!(
                "Remove the Group and Its Item",
                "Remove the Group and Its {count} Items"
            ),
            members,
            &[("count", &members)],
        ),
        true,
        Box::new(move |ctx, _| remove(ctx, place, &note)),
    ));
    entries
}

/// The keys of a row: Alt and the arrows move it, Delete removes it.
pub(super) fn add_keys(ctx: &Rc<Ctx>, row: &gtk::ListBoxRow, place: Place, note: &Note) {
    let keys = gtk::EventControllerKey::new();
    let weak = Rc::downgrade(ctx);
    let note = note.clone();
    keys.connect_key_pressed(move |controller, pressed, _, modifiers| {
        let Some(ctx) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        // A group's name being edited keeps its keys.
        let editing = controller
            .widget()
            .and_then(|row| row.root())
            .and_then(|root| root.focus())
            .is_some_and(|focus| focus.ancestor(gtk::EditableLabel::static_type()).is_some());
        if editing {
            return glib::Propagation::Proceed;
        }
        let alt = modifiers.contains(gdk::ModifierType::ALT_MASK);
        let lane = match place {
            Place::Lane(lane, _) | Place::Member(lane, _, _) => lane,
        };
        match pressed {
            gdk::Key::Up | gdk::Key::KP_Up if alt => {
                step(&ctx, place, -1);
                glib::Propagation::Stop
            }
            gdk::Key::Down | gdk::Key::KP_Down if alt => {
                step(&ctx, place, 1);
                glib::Propagation::Stop
            }
            // Toward the lane on that side of the screen, which mirrors in right-to-left.
            gdk::Key::Left | gdk::Key::KP_Left | gdk::Key::Right | gdk::Key::KP_Right if alt => {
                let rightward = matches!(pressed, gdk::Key::Right | gdk::Key::KP_Right);
                let rtl = controller
                    .widget()
                    .is_some_and(|row| row.direction() == gtk::TextDirection::Rtl);
                if let Some(to) = lane_toward(lane, rightward, rtl) {
                    move_to(&ctx, place, Place::Lane(to, usize::MAX));
                }
                glib::Propagation::Stop
            }
            gdk::Key::Delete | gdk::Key::KP_Delete | gdk::Key::BackSpace => {
                remove(&ctx, place, &note);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    });
    row.add_controller(keys);
}
