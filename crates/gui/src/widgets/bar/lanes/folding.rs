// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is folded: the lanes and groups by hand, and what a drag or _Find an Item_ opens for the
//! moment.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::bar::groups::Place;
use sway_things_core::registry::Page;
use sway_things_ui::Room;

use super::drag::Drop;
use super::focus::focus_of;
use super::menus::{Entry, popover};
use super::{Kind, Lane, set_class};
use crate::i18n::{msg, tr, trf};
use crate::widgets::bar::Ctx;
use crate::widgets::bar::preview::item_title;

/// The class of a row _Find an Item_ doesn't find.
const UNFOUND: &str = "st-bar-unfound";

/// The id lane `index` is folded by among the collapsed sections of the Bar page. A section's
/// id has no `/`, so it never meets one of these, nor a group's name (`group/<name>`), which is
/// the id a group is folded by.
pub(super) fn lane_fold(index: usize) -> &'static str {
    ["lane/start", "lane/center", "lane/end"][index.min(2)]
}

/// What opens folds for now, beyond what is stored: a drag that rests on them, and the text of
/// _Find an Item_.
#[derive(Debug, Default)]
pub(super) struct Folding {
    /// The folds a drag opened, until it leaves the lane.
    pub(super) opened: RefCell<BTreeSet<String>>,
    /// The fold a drag rests on, and its timer.
    pub(super) resting: RefCell<Option<(String, glib::SourceId)>>,
    /// What _Find an Item_ looks for, in lowercase.
    pub(super) query: RefCell<String>,
    /// The folds folded by hand while _Find an Item_ was filled: they stay folded although it
    /// finds something in them, until it changes.
    pub(super) shut: RefCell<BTreeSet<String>>,
    /// The room for the row that is dragged, in one of the lanes or groups.
    pub(super) room: Room,
    /// Where a drop into the room lands.
    pub(super) landed: Cell<Option<Drop>>,
}

impl Folding {
    /// Stops the timer of the fold a drag rests on.
    pub(super) fn stop_resting(&self) {
        if let Some((_, timer)) = self.resting.take() {
            timer.remove();
        }
    }
}

/// Whether the fold `id` (a lane's or a group's) is stored as folded.
pub(super) fn is_folded(ctx: &Ctx, id: &str) -> bool {
    ctx.model().is_collapsed(Page::Bar, id)
}

/// Whether _Find an Item_ finds an item or group titled `title` for `query`: by the title shown,
/// never by the name in the config (`group/…`, `custom/…`), which would find them all.
fn finds(query: &str, title: &str) -> bool {
    sway_things_ui::search::finds(query, title)
}

/// _Find an Item_ and the menu that folds every group or unfolds everything, above the lanes.
pub(super) fn finder(ctx: &Rc<Ctx>, lanes: &Rc<Vec<Rc<Lane>>>, folding: &Rc<Folding>) -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bar.add_css_class("st-bar-finder");
    let field = crate::widgets::fields::search(tr(msg!("Find an Item")));
    let entry = field.entry().clone();
    {
        let weak = Rc::downgrade(ctx);
        let lanes = Rc::downgrade(lanes);
        let folding = folding.clone();
        entry.connect_search_changed(move |entry| {
            folding.query.replace(entry.text().trim().to_lowercase());
            folding.shut.borrow_mut().clear();
            if let (Some(ctx), Some(lanes)) = (weak.upgrade(), lanes.upgrade()) {
                for lane in lanes.iter() {
                    lane.apply(&ctx);
                }
            }
        });
    }
    field.set_hexpand(true);
    bar.append(&field);
    let menu = gtk::MenuButton::new();
    menu.set_icon_name("view-more-symbolic");
    menu.set_has_frame(false);
    menu.set_valign(gtk::Align::Center);
    menu.set_tooltip_text(Some(tr(msg!("Menu of the lanes"))));
    menu.update_property(&[gtk::accessible::Property::Label(tr(msg!(
        "Menu of the lanes"
    )))]);
    let fold_all = Rc::downgrade(lanes);
    let unfold_all = Rc::downgrade(lanes);
    menu.set_popover(Some(&popover(
        ctx,
        vec![
            Entry::new(
                tr(msg!("Fold All Groups")),
                true,
                Box::new(move |ctx, _| {
                    if let Some(lanes) = fold_all.upgrade() {
                        fold_everything(ctx, &lanes, true);
                    }
                }),
            ),
            Entry::new(
                tr(msg!("Unfold All")),
                true,
                Box::new(move |ctx, _| {
                    if let Some(lanes) = unfold_all.upgrade() {
                        fold_everything(ctx, &lanes, false);
                    }
                }),
            ),
        ],
    )));
    bar.append(&menu);
    bar
}

/// Folds every group (`fold`), or unfolds every group and lane.
fn fold_everything(ctx: &Rc<Ctx>, lanes: &[Rc<Lane>], fold: bool) {
    let focus = lanes.first().and_then(|lane| focus_of(&lane.root));
    for lane in lanes {
        if !fold {
            ctx.model()
                .set_collapsed(Page::Bar, lane_fold(lane.index), false);
        }
        let ids: Vec<String> = lane
            .groups
            .borrow()
            .iter()
            .map(|group| group.id.clone())
            .collect();
        for id in ids {
            ctx.model().set_collapsed(Page::Bar, &id, fold);
            lane.folding.opened.borrow_mut().remove(&id);
            if fold {
                lane.folding.shut.borrow_mut().insert(id);
            }
        }
        lane.apply(ctx);
        lane.keep_focus(focus.as_ref());
    }
    ctx.announce(tr(if fold {
        msg!("Every group folded")
    } else {
        msg!("Everything unfolded")
    }));
}

/// The parts of a group's card that fold.
#[derive(Debug, Clone)]
pub(super) struct GroupFold {
    /// The group's name, the id it is folded by.
    pub(super) id: String,
    /// Its title, for _Find an Item_.
    pub(super) title: String,
    /// Its index in the lane.
    pub(super) index: usize,
    /// The card's row, which says whether it is folded.
    pub(super) row: gtk::ListBoxRow,
    /// The members' list, hidden while folded.
    pub(super) inner: gtk::ListBox,
    /// The chevron that folds it.
    pub(super) chevron: gtk::Button,
}

impl Lane {
    /// Whether the fold `id` shows folded now: stored so, not opened by a drag, and not opened by
    /// _Find an Item_ (`found`) unless it was folded by hand while it was filled.
    pub(super) fn shows_folded(&self, ctx: &Ctx, id: &str, found: bool) -> bool {
        is_folded(ctx, id)
            && !self.folding.opened.borrow().contains(id)
            && (!found || self.folding.shut.borrow().contains(id))
    }

    /// Folds or unfolds `id` (the lane's or a group's) by hand and stores it; it shows so at
    /// once, also while _Find an Item_ finds something in it.
    pub(super) fn set_folded(&self, ctx: &Ctx, id: &str, folded: bool) {
        let focus = focus_of(&self.root);
        ctx.model().set_collapsed(Page::Bar, id, folded);
        self.folding.opened.borrow_mut().remove(id);
        if folded {
            self.folding.shut.borrow_mut().insert(id.to_owned());
        } else {
            self.folding.shut.borrow_mut().remove(id);
        }
        self.apply(ctx);
        self.keep_focus(focus.as_ref());
    }

    /// Whether group `id` shows its items now.
    pub(super) fn shows_open(&self, id: &str) -> bool {
        self.groups
            .borrow()
            .iter()
            .find(|group| group.id == id)
            .is_some_and(|group| group.inner.is_visible())
    }

    /// Shows the folds as they are now, and what _Find an Item_ finds: the lanes and groups of
    /// the items it finds open, the other items dimmed.
    pub(super) fn apply(&self, ctx: &Ctx) {
        let query = self.folding.query.borrow().clone();
        let finding = !query.is_empty();
        let modules = ctx.modules();
        let mut found_groups = BTreeSet::new();
        let mut found_any = false;
        for (row, place, kind) in self.rows.borrow().iter() {
            if *kind == Kind::Group {
                continue;
            }
            let found = finding && finds(&query, &item_title(&modules, &row.widget_name()));
            set_class(row, UNFOUND, finding && !found);
            if found {
                found_any = true;
                if let Place::Member(_, group, _) = place {
                    found_groups.insert(*group);
                }
            }
        }
        for group in self.groups.borrow().iter() {
            let found =
                finding && (found_groups.contains(&group.index) || finds(&query, &group.title));
            found_any |= found;
            set_class(&group.row, UNFOUND, finding && !found);
            let folded = self.shows_folded(ctx, &group.id, found);
            group.inner.set_visible(!folded);
            group.chevron.set_icon_name(if folded {
                "pan-end-symbolic"
            } else {
                "pan-down-symbolic"
            });
            group.chevron.set_tooltip_text(Some(tr(if folded {
                msg!("Unfold the group")
            } else {
                msg!("Fold the group")
            })));
            group
                .chevron
                .update_property(&[gtk::accessible::Property::Label(&trf(
                    if folded {
                        msg!("Unfold group {group}")
                    } else {
                        msg!("Fold group {group}")
                    },
                    &[("group", &group.title)],
                ))]);
            group
                .row
                .update_state(&[gtk::accessible::State::Expanded(Some(!folded))]);
        }
        let folded = self.shows_folded(ctx, lane_fold(self.index), finding && found_any);
        self.list.set_visible(!folded);
        self.add.set_visible(!folded);
        self.chevron.set_icon_name(Some(if folded {
            "pan-end-symbolic"
        } else {
            "pan-down-symbolic"
        }));
        self.heading
            .update_state(&[gtk::accessible::State::Expanded(Some(!folded))]);
        self.heading.set_tooltip_text(Some(tr(if folded {
            msg!("Unfold the lane")
        } else {
            msg!("Fold the lane")
        })));
    }
}
