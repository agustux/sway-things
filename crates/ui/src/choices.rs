// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! GTK's drop-down with a text that fades into the next one when that is chosen, while its width
//! goes along.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib, graphene, pango};

use crate::appear::appear_below;
use crate::still::Still;
use crate::swap::{Swap, Way};

/// How many characters of a choice the list shows in full.
const LONG: usize = 48;

/// The class of the row with the choice that is in effect.
pub(crate) const PICKED: &str = "st-picked";

/// Lets the text of `dropdown`, which has a list of strings, fade into the next one. A drop-down that
/// expands takes the room it gets, any other is as wide as its text.
///
/// In CSS it is `dropdown`, and the row in effect has `.st-choice.st-picked`.
pub fn choices(dropdown: &gtk::DropDown) {
    dropdown.set_factory(Some(&button(dropdown, None)));
    dropdown.set_list_factory(Some(&rows(dropdown, None)));
    appear_below(dropdown);
    open_at_choice(dropdown);
}

/// Has the list of `dropdown` open with the focus on the choice in effect, so the arrow keys go on
/// from there. GTK puts it on the first one.
fn open_at_choice(dropdown: &gtk::DropDown) {
    let popover = std::iter::successors(dropdown.first_child(), gtk::Widget::next_sibling)
        .find_map(|part| part.downcast::<gtk::Popover>().ok());
    let Some(popover) = popover else { return };
    popover.connect_map(glib::clone!(
        #[weak]
        dropdown,
        move |popover| {
            // Once the list has its rows and GTK gave it the focus. A search field keeps its own.
            glib::idle_add_local_once(glib::clone!(
                #[weak]
                dropdown,
                #[weak]
                popover,
                move || {
                    let at = dropdown.selected();
                    let list = list_in(popover.upcast_ref());
                    let is_there = at != gtk::INVALID_LIST_POSITION && popover.is_mapped();
                    if let Some(list) = list.filter(|_| is_there && !dropdown.enables_search()) {
                        list.scroll_to(at, gtk::ListScrollFlags::FOCUS, None);
                    }
                }
            ));
        }
    ));
}

/// The list anywhere in `whole`.
fn list_in(whole: &gtk::Widget) -> Option<gtk::ListView> {
    std::iter::successors(whole.first_child(), gtk::Widget::next_sibling)
        .find_map(|child| child.clone().downcast().ok().or_else(|| list_in(&child)))
}

/// Makes the picture of a choice from its text. It is asked again each time the choice is shown.
type Make = dyn Fn(&str) -> Option<gdk::Paintable>;

/// The pictures of the choices.
#[derive(Clone)]
struct Preview {
    make: Rc<Make>,
    wide: i32,
}

/// Shows a picture before the text of each choice of `dropdown`, on its button and in its list.
/// `preview` makes it from the text. It is called when the choice is about to be seen. The pictures
/// are `wide` pixels wide, and in the list a choice without one starts where the others do.
pub fn previews(
    dropdown: &gtk::DropDown,
    wide: i32,
    preview: impl Fn(&str) -> Option<gdk::Paintable> + 'static,
) {
    let make = Rc::new(preview);
    let preview = Preview { make, wide };
    dropdown.set_factory(Some(&button(dropdown, Some(&preview))));
    dropdown.set_list_factory(Some(&rows(dropdown, Some(&preview))));
}

/// How wide `count` pictures of `size` are [`side_by_side`].
pub fn width_of(count: usize, size: u16) -> i32 {
    let count = i32::try_from(count).unwrap_or_default();
    (count * (i32::from(size) + i32::from(GAP)) - i32::from(GAP)).max(0)
}

/// The space between two pictures.
const GAP: u8 = 4;

/// `pictures` side by side as one for [`previews`], each `size` pixels wide and high.
pub fn side_by_side(pictures: &[gdk::Paintable], size: u16) -> Option<gdk::Paintable> {
    let (edge, gap) = (f64::from(size), f64::from(GAP));
    let snapshot = gtk::Snapshot::new();
    let mut wide = 0.0;
    for picture in pictures {
        if wide > 0.0 {
            wide += gap;
        }
        #[expect(clippy::cast_possible_truncation, reason = "a few pixels")]
        let place = graphene::Point::new(wide as f32, 0.0);
        snapshot.save();
        snapshot.translate(&place);
        picture.snapshot(&snapshot, edge, edge);
        snapshot.restore();
        wide += edge;
    }
    #[expect(clippy::cast_possible_truncation, reason = "a few pixels")]
    let whole = graphene::Size::new(wide as f32, edge as f32);
    snapshot.to_paintable(Some(&whole))
}

/// The part of type `T` of `row`, or the row itself.
fn part<T: IsA<gtk::Widget>>(row: &gtk::Widget) -> Option<T> {
    if let Some(part) = row.downcast_ref::<T>() {
        return Some(part.clone());
    }
    let mut child = row.first_child();
    while let Some(widget) = child {
        if let Some(part) = widget.downcast_ref::<T>() {
            return Some(part.clone());
        }
        child = widget.next_sibling();
    }
    None
}

/// Shows the picture of `text` in `row`, if it has a place for one.
fn show_preview(row: &gtk::Widget, preview: Option<&Preview>, text: &str) {
    if let (Some(preview), Some(picture)) = (preview, part::<Still>(row)) {
        let shown = (preview.make)(text);
        picture.set_visible(shown.is_some() || picture.width_request() > 0);
        picture.show_picture(shown);
    }
}

fn text_of(item: &gtk::ListItem) -> glib::GString {
    let text = item.item().and_downcast::<gtk::StringObject>();
    text.map_or_else(glib::GString::default, |text| text.string())
}

/// The text on the button, which is one item that shows another choice each time.
fn button(dropdown: &gtk::DropDown, preview: Option<&Preview>) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    let shown: Rc<glib::WeakRef<Swap>> = Rc::default();
    let fill = |text: &Swap, dropdown: &gtk::DropDown| {
        text.set_fills(dropdown.hexpands());
        text.set_hexpand(dropdown.hexpands());
        text.queue_resize();
    };
    dropdown.connect_hexpand_notify(glib::clone!(
        #[strong]
        shown,
        move |dropdown| {
            if let Some(text) = shown.upgrade() {
                fill(&text, dropdown);
            }
        }
    ));
    let has_preview = preview.is_some();
    let preview = preview.cloned();
    factory.connect_setup(glib::clone!(
        #[weak]
        dropdown,
        move |_, item| {
            if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
                let text = Swap::default();
                fill(&text, &dropdown);
                shown.set(Some(&text));
                if has_preview {
                    let whole = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                    whole.append(&Still::default());
                    whole.append(&text);
                    item.set_child(Some(&whole));
                } else {
                    item.set_child(Some(&text));
                }
            }
        }
    ));
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(row) = item.child() else {
            return;
        };
        let says = text_of(item);
        show_preview(&row, preview.as_ref(), &says);
        if let Some(text) = part::<Swap>(&row) {
            text.show_text(&says, None, Way::Fade);
        }
    });
    factory
}

/// `text` with a tick after it, which shows while the row has the class [`PICKED`].
pub(crate) fn row_with_tick(text: &gtk::Label) -> gtk::Box {
    let tick = gtk::Image::from_icon_name("object-select-symbolic");
    tick.set_accessible_role(gtk::AccessibleRole::Presentation);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    row.add_css_class("st-choice");
    row.append(text);
    row.append(&tick);
    row
}

/// The rows of the list, with a tick at the one in effect.
fn rows(dropdown: &gtk::DropDown, preview: Option<&Preview>) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    let wide = preview.map(|preview| preview.wide);
    let preview = preview.cloned();
    let all: Rc<RefCell<Vec<glib::WeakRef<gtk::ListItem>>>> = Rc::default();
    let mark = |item: &gtk::ListItem, dropdown: &gtk::DropDown| {
        let is_picked = item.item().is_some() && item.item() == dropdown.selected_item();
        if let Some(row) = item.child() {
            if is_picked {
                row.add_css_class(PICKED);
            } else {
                row.remove_css_class(PICKED);
            }
        }
    };
    factory.connect_setup(glib::clone!(
        #[strong]
        all,
        move |_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let text = gtk::Label::builder().xalign(0.0).hexpand(true).build();
            let row = row_with_tick(&text);
            if let Some(wide) = wide {
                let picture = Still::default();
                picture.set_width_request(wide);
                row.prepend(&picture);
            }
            item.set_child(Some(&row));
            all.borrow_mut().push(item.downgrade());
        }
    ));
    factory.connect_bind(glib::clone!(
        #[weak]
        dropdown,
        move |_, item| {
            let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
                return;
            };
            let Some(row) = item.child() else {
                return;
            };
            let says = text_of(item);
            show_preview(&row, preview.as_ref(), &says);
            if let Some(text) = part::<gtk::Label>(&row) {
                // The list is as wide as its longest text, however narrow the button is. Only what
                // is far too long is cut off.
                if says.chars().count() > LONG {
                    text.set_ellipsize(pango::EllipsizeMode::End);
                    text.set_width_chars(i32::try_from(LONG).unwrap_or(-1));
                } else {
                    text.set_ellipsize(pango::EllipsizeMode::None);
                    text.set_width_chars(-1);
                }
                text.set_label(&says);
            }
            mark(item, &dropdown);
        }
    ));
    dropdown.connect_selected_item_notify(move |dropdown| {
        let mut all = all.borrow_mut();
        all.retain(|item| item.upgrade().is_some());
        for item in all.iter().filter_map(glib::WeakRef::upgrade) {
            mark(&item, dropdown);
        }
    });
    factory
}
