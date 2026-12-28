// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The items of the bar in three lanes, _Left_, _Center_ and _Right_, side by side as on the
//! bar. Each lane is a list of rows: the item's icon and name, what it shows, a warning where it
//! can't work here, and a menu. A group (several items in one pill, waybar's `group/<name>`) is a
//! card in its lane: a header with its name, which can be edited in place, a drawer's symbol and
//! the number of its items, and its members as rows inside it; in a drawer the first member is
//! marked _Always shown_ and the others _Shown on hover_.
//!
//! Every move has three ways, so none needs a mouse: drag a row within or between lanes, into a
//! group or out of it (a line shows where it lands); with the keyboard, Alt+↑/↓ move the focused
//! row one step, into a group it passes and out at its ends, and Alt+←/→ to the lane beside it;
//! or the row's menu. Dropping an item onto the middle of another makes the two a group, which
//! gets a name from its items, ready to be changed; the menu's _Group With…_ does the same. A
//! group's menu renames it, makes it a drawer or a plain pill, sets where the drawer opens, and
//! ungroups it. The focus follows the moved row, and a screen reader hears where it went
//! ("in group Audio, 2 of 3"). Delete or the menu's _Remove_ take an item out, with a note that
//! offers _Undo_ (Ctrl+Z works too). Enter or a double click opens an item's settings; _Add
//! Item…_ opens the picker for the lane. Pointing at a group marks its pill in the preview and
//! opens its drawer there.
//!
//! A long bar folds: a lane's heading folds it, and a group's chevron, or ←/→ (and −/+) on its
//! card, folds the group to its header line. What is folded is remembered per user with the
//! collapsed sections (`ui.toml`), never in the bar's settings. A drag that rests on a folded
//! group or lane opens it until the drag leaves the lane, and a drop onto a folded group puts the
//! item at its end. A drop leaves the group and the lane folded, with the focus on the group's card
//! or the lane's heading. A move with the keyboard or a menu unfolds them, so the moved item shows
//! and keeps the focus. _Find an Item_ above the lanes opens the lanes and groups of the
//! items it finds and dims the others, as long as it is filled. The menu beside it folds every
//! group or unfolds everything.
//!
//! This module has the lanes and one lane; `rows` draws what is in it, `folding` and `focus` are
//! what is folded and where the focus goes, `drag` and `menus` (with the keys) are the ways to
//! move something, and `edit` is what each of them changes.

mod drag;
mod edit;
mod focus;
mod folding;
mod menus;
mod rows;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use gtk::prelude::*;
use sway_things_core::bar::Modules;
use sway_things_core::bar::groups::{self, Place};
use sway_things_core::push;
use sway_things_core::registry::{Value, bar as keys};

use self::drag::drop_onto;
pub(crate) use self::edit::{add_item, free_name, taken};
use self::focus::Focus;
use self::folding::{Folding, GroupFold, finder, lane_fold};
use super::preview::{item_sample, item_title};
use super::{Ctx, dialog, follow_present, picker};
use crate::i18n::{Msg, msg, msg_plural, ntrf, tr, tr_rich, trf};
use crate::widgets::note::{Note, not_while_risky};
use sway_things_ui::Message;

/// Gives `widget` the class `class` if `on`, else takes it away.
fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

/// The lanes, from the start of the bar to its end, with their names. Waybar's `modules-left`
/// starts the bar: on the left, but on the right in a right-to-left language, where GTK mirrors
/// Waybar's boxes as it mirrors the page's; on a vertical bar, at the top.
pub(crate) const LANES: [(&str, Msg); 3] = [
    (keys::MODULES_LEFT, msg!("Start")),
    (keys::MODULES_CENTER, msg!("Center")),
    (keys::MODULES_RIGHT, msg!("End")),
];

/// The lane next to `lane` toward the right (`rightward`) or the left of the screen; the
/// lanes run from right to left when `rtl`.
pub(crate) fn lane_toward(lane: usize, rightward: bool, rtl: bool) -> Option<usize> {
    if rightward == rtl {
        lane.checked_sub(1)
    } else {
        Some(lane + 1).filter(|next| *next < LANES.len())
    }
}

thread_local! {
    /// The row that gets the focus next.
    static FOCUS: RefCell<Option<Focus>> = const { RefCell::new(None) };
    /// The group whose name is edited once it is shown, after it was made.
    static RENAME: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Whether the tip about groups was put away in this session.
    static TIP_DISMISSED: Cell<bool> = const { Cell::new(false) };
}

/// The name of lane `key`.
pub(crate) fn lane_name(key: &str) -> &'static str {
    LANES
        .iter()
        .find(|(lane, _)| *lane == key)
        .map_or("", |(_, name)| tr(*name))
}

/// The index of lane `key`.
fn lane_index(key: &str) -> usize {
    LANES.iter().position(|(lane, _)| *lane == key).unwrap_or(0)
}

/// The three lists of the lanes.
fn lists(ctx: &Ctx) -> Vec<Vec<String>> {
    LANES.iter().map(|(key, _)| ctx.list(key)).collect()
}

/// The three lanes, the tip about groups and the note after a removal.
#[derive(Debug, Clone)]
pub struct Lanes {
    root: gtk::Box,
}

impl Lanes {
    /// The lanes, following the settings.
    pub fn new(ctx: &Rc<Ctx>) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
        root.add_css_class("st-bar-lanes");
        ctx.set_voice(&root);
        let hint = gtk::Label::new(None);
        crate::widgets::text::wrap(&hint);
        hint.add_css_class(crate::style::DIM);
        root.append(&hint);
        let tip = tip();
        root.append(&tip);
        let flow = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        flow.add_css_class("st-bar-lane-columns");
        root.append(&flow);
        not_while_risky(ctx.model(), &flow);
        let weak = Rc::downgrade(ctx);
        let note = Note::new(&root, move || {
            if let Some(ctx) = weak.upgrade() {
                ctx.undo();
            }
        });
        let folding = Rc::new(Folding::default());
        let lanes: Rc<Vec<Rc<Lane>>> = Rc::new(
            LANES
                .iter()
                .map(|(key, title)| Lane::new(ctx, key, tr(*title), &note, &folding))
                .collect(),
        );
        root.insert_child_after(&finder(ctx, &lanes, &folding), Some(&tip));
        let widths = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        for (index, lane) in lanes.iter().enumerate() {
            widths.add_widget(&lane.root);
            if index > 0 {
                flow.append(&gtk::Separator::new(gtk::Orientation::Vertical));
            }
            lane.root.set_hexpand(true);
            // Each lane gets the same width, whatever its items' names.
            lane.root.set_size_request(0, -1);
            flow.append(&lane.root);
        }
        let weak = Rc::downgrade(ctx);
        follow_present(ctx, &root, move || {
            let Some(ctx) = weak.upgrade() else { return };
            let modules = ctx.shown_modules();
            let locked = ctx.locked(keys::MODULES_LEFT);
            for lane in lanes.iter() {
                lane.refresh(&ctx, &modules);
            }
            let grouped = lists(&ctx)
                .iter()
                .flatten()
                .any(|name| groups::is_group(name));
            tip.set_visible(!grouped && !TIP_DISMISSED.with(Cell::get) && locked.is_none());
            flow.set_sensitive(locked.is_none() && ctx.writable());
            let swaybar =
                matches!(ctx.value(keys::BACKEND), Some(Value::Choice(id)) if id == "swaybar");
            match (&locked, swaybar) {
                (Some(_), true) => {
                    hint.set_text(tr(msg!(
                        "swaybar doesn't show these items. It shows only the workspaces, the \
                         binding mode and the text of a status command. The items stay saved for \
                         Waybar."
                    )));
                    hint.set_visible(true);
                }
                (Some(reason), false) => {
                    hint.set_text(reason);
                    hint.set_visible(true);
                }
                (None, _) => hint.set_visible(false),
            }
        });
        Self { root }
    }

    /// The widget to show.
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }
}

/// The tip that items combine into one pill, until there is a group or it is put away.
fn tip() -> Message {
    let label = crate::widgets::text::wrapped(tr_rich(msg!(
        "Tip: drag an item onto another to combine them into one pill. A group can also show \
         its other items only on hover."
    )));
    let tip = crate::widgets::message::framed(crate::widgets::message::Kind::Tip, &label, &[]);
    crate::widgets::message::closable(&tip, || {
        TIP_DISMISSED.with(|dismissed| dismissed.set(true));
    });
    tip
}

/// What a row of a lane stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// An item in the lane.
    Item,
    /// A group's card in the lane.
    Group,
    /// A member of a group.
    Member,
}

/// One lane: its heading, its rows and _Add Item…_.
struct Lane {
    /// The lane itself, for the handlers of its rows.
    me: Weak<Self>,
    key: &'static str,
    index: usize,
    root: gtk::Box,
    /// The heading, which folds the lane.
    heading: gtk::Button,
    chevron: gtk::Image,
    list: gtk::ListBox,
    add: gtk::Button,
    count: gtk::Label,
    note: Note,
    folding: Rc<Folding>,
    /// The groups' cards, to fold them.
    groups: RefCell<Vec<GroupFold>>,
    /// What the rows show, to rebuild them only when it changed.
    shown: RefCell<Vec<String>>,
    /// The rows with what they stand for, for drops and the focus.
    rows: RefCell<Vec<(gtk::ListBoxRow, Place, Kind)>>,
    /// The names of the groups' cards, to edit after a group was made.
    names: RefCell<Vec<(String, gtk::EditableLabel)>>,
}

impl Lane {
    fn new(
        ctx: &Rc<Ctx>,
        key: &'static str,
        title: &str,
        note: &Note,
        folding: &Rc<Folding>,
    ) -> Rc<Self> {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        root.add_css_class("st-bar-lane");
        let inside = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let name = gtk::Label::new(Some(title));
        name.set_xalign(0.0);
        name.set_hexpand(true);
        name.add_css_class("heading");
        let count = gtk::Label::new(None);
        // Every lane is as wide as the widest, so a narrow page shortens the count.
        count.set_ellipsize(gtk::pango::EllipsizeMode::End);
        count.add_css_class(crate::style::DIM);
        count.add_css_class("st-row-detail");
        let chevron = gtk::Image::from_icon_name("pan-down-symbolic");
        chevron.add_css_class(crate::style::DIM);
        chevron.set_accessible_role(gtk::AccessibleRole::Presentation);
        inside.append(&name);
        inside.append(&count);
        inside.append(&chevron);
        // The heading folds the lane, as a section's heading folds the section.
        let heading = gtk::Button::builder()
            .child(&inside)
            .css_classes(["flat", "st-bar-lane-heading"])
            .build();
        heading.update_property(&[gtk::accessible::Property::Label(title)]);
        // A heading for a screen reader, which folds the lane.
        let heading_box = gtk::Box::builder()
            .accessible_role(gtk::AccessibleRole::Heading)
            .build();
        heading.set_hexpand(true);
        heading_box.append(&heading);
        root.append(&heading_box);
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.set_activate_on_single_click(false);
        list.add_css_class("st-bar-lane-list");
        list.update_property(&[gtk::accessible::Property::Label(&trf(
            msg!("Items on the {lane}"),
            &[("lane", &title)],
        ))]);
        let empty = gtk::Label::new(Some(tr(msg!("Empty. Drag items here or add one."))));
        crate::widgets::text::wrap_centered(&empty);
        empty.add_css_class(crate::style::DIM);
        empty.add_css_class("st-bar-lane-empty");
        list.set_placeholder(Some(&empty));
        root.append(&list);
        let add = gtk::Button::new();
        let add_content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        add_content.append(&gtk::Image::from_icon_name("list-add-symbolic"));
        add_content.append(&gtk::Label::new(Some(tr(msg!("Add Item…")))));
        add.set_child(Some(&add_content));
        add.add_css_class("flat");
        add.add_css_class("st-bar-lane-add");
        add.update_property(&[gtk::accessible::Property::Label(&trf(
            msg!("Add an item to the {lane}"),
            &[("lane", &title)],
        ))]);
        let weak = Rc::downgrade(ctx);
        add.connect_clicked(move |button| {
            if let Some(ctx) = weak.upgrade() {
                picker::open(&ctx, button.upcast_ref(), key);
            }
        });
        root.append(&add);
        let weak = Rc::downgrade(ctx);
        list.connect_row_activated(move |_, row| {
            if let Some(ctx) = weak.upgrade() {
                dialog::open(&ctx, row.upcast_ref(), &row.widget_name());
            }
        });
        let lane = Rc::new_cyclic(|me| Self {
            me: me.clone(),
            key,
            index: lane_index(key),
            root,
            heading,
            chevron,
            list,
            add,
            count,
            note: note.clone(),
            folding: folding.clone(),
            groups: RefCell::new(Vec::new()),
            shown: RefCell::new(Vec::new()),
            rows: RefCell::new(Vec::new()),
            names: RefCell::new(Vec::new()),
        });
        let weak = Rc::downgrade(ctx);
        let me = Rc::downgrade(&lane);
        lane.heading.connect_clicked(move |_| {
            if let (Some(ctx), Some(lane)) = (weak.upgrade(), me.upgrade()) {
                lane.set_folded(&ctx, lane_fold(lane.index), lane.list.is_visible());
            }
        });
        drop_onto(ctx, &lane);
        lane
    }

    /// Shows the items of the lane now, rebuilt only if they changed; the focus stays on its row
    /// or follows a moved one.
    fn refresh(&self, ctx: &Rc<Ctx>, modules: &Modules) {
        let names = ctx.list(self.key);
        let count = ntrf(
            msg_plural!("{count} item", "{count} items"),
            names.len(),
            &[("count", &names.len())],
        );
        self.count.set_text(&count);
        // The heading's name is the lane's alone, so the count is its description.
        self.heading
            .update_property(&[gtk::accessible::Property::Description(&count)]);
        // Each row's name and what it shows, each group's members and drawer, and whether
        // what the items need was checked: a change shows at once.
        let mut signature: Vec<String> = names
            .iter()
            .map(|name| {
                let mut line = format!(
                    "{name}\u{1f}{}\u{1f}{}",
                    item_title(modules, name),
                    item_sample(modules, name).unwrap_or_default()
                );
                if groups::is_group(name) {
                    let definition = modules.definition(name).unwrap_or_default();
                    push!(line, "\u{1f}{:?}", groups::drawer(&definition));
                    for member in groups::members_of(modules, name) {
                        push!(
                            line,
                            "\u{1f}{member}\u{1f}{}\u{1f}{}",
                            item_title(modules, &member),
                            item_sample(modules, &member).unwrap_or_default()
                        );
                    }
                }
                line
            })
            .collect();
        signature.push(ctx.present().checked().to_string());
        let unchanged = *self.shown.borrow() == signature;
        let wanted = FOCUS.with(|focus| {
            focus.borrow().clone().filter(|focus| match focus.place {
                Place::Lane(lane, _) | Place::Member(lane, _, _) => lane == self.index,
            })
        });
        let rename = RENAME.with(|rename| rename.borrow().clone());
        let renaming = rename.as_ref().is_some_and(|name| names.contains(name));
        if unchanged && wanted.is_none() && !renaming {
            self.apply(ctx);
            return;
        }
        self.shown.replace(signature);
        let focused = self
            .rows
            .borrow()
            .iter()
            .find(|(row, _, _)| row.is_focus())
            .map(|(_, place, _)| *place);
        self.list.remove_all();
        self.rows.borrow_mut().clear();
        self.names.borrow_mut().clear();
        self.groups.borrow_mut().clear();
        for (index, name) in names.iter().enumerate() {
            let place = Place::Lane(self.index, index);
            if groups::is_group(name) {
                let row = self.group_card(ctx, index, names.len(), name, modules);
                self.list.append(&row);
            } else {
                let row = self.item_row(ctx, place, names.len(), name, modules, None);
                self.list.append(&row);
                self.rows.borrow_mut().push((row, place, Kind::Item));
            }
        }
        self.apply(ctx);
        self.focus_row(ctx, wanted.as_ref(), focused);
        if let Some(name) = rename.filter(|_| renaming) {
            RENAME.with(|rename| rename.replace(None));
            let editable = self
                .names
                .borrow()
                .iter()
                .find(|(group, _)| *group == name)
                .map(|(_, editable)| editable.clone());
            // In a lane that folded again after a drop, the name can't be edited.
            if let Some(editable) = editable.filter(|_| self.list.get_visible()) {
                editable.grab_focus();
                editable.start_editing();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alt_and_an_arrow_go_to_the_lane_on_that_side_of_the_screen() {
        // Left to right: Start, Center, End.
        assert_eq!(lane_toward(0, true, false), Some(1));
        assert_eq!(lane_toward(2, true, false), None);
        assert_eq!(lane_toward(1, false, false), Some(0));
        assert_eq!(lane_toward(0, false, false), None);
        // Right to left: End, Center, Start.
        assert_eq!(lane_toward(0, true, true), None);
        assert_eq!(lane_toward(0, false, true), Some(1));
        assert_eq!(lane_toward(1, true, true), Some(0));
        assert_eq!(lane_toward(2, false, true), None);
    }
}
