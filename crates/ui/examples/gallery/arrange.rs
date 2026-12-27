// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Buttons that do something again or take it back, rows that change their places, choices with a
//! picture, and options that come and go.

use std::cell::Cell;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib, graphene};
use sway_things_ui::choices::{previews, side_by_side, width_of};
use sway_things_ui::places::Thing;
use sway_things_ui::reorder::drag_picture;
use sway_things_ui::{
    Checklist, Pages, Places, Reorder, Room, Segments, Slider, Switch, TurnButton, choices,
    fades_in,
};

use super::item::{card, label, row, section};

/// How long the made-up search takes.
const SEARCH: Duration = Duration::from_secs(4);

fn named(button: TurnButton, name: &str) -> TurnButton {
    button.set_tooltip_text(Some(name));
    button.update_property(&[gtk::accessible::Property::Label(name)]);
    button
}

/// A value with its way back to the default beside the title, once it isn't the default.
fn way_back() -> gtk::Box {
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let title = label("Natural scrolling", "st-name");
    let reset = named(TurnButton::back(), "Reset to default");
    reset.add_css_class("flat");
    reset.set_visible(false);
    fades_in(&reset);
    let switch = Switch::new();
    switch.set_valign(gtk::Align::Center);
    switch.update_property(&[gtk::accessible::Property::Label("Natural scrolling")]);
    switch.connect_active_notify(glib::clone!(
        #[weak]
        reset,
        move |switch| reset.set_there(switch.active())
    ));
    reset.connect_clicked(glib::clone!(
        #[weak]
        switch,
        move |_| switch.set_active(false)
    ));
    line.append(&title);
    line.append(&reset);
    line.set_hexpand(true);
    let whole = gtk::Box::new(gtk::Orientation::Horizontal, 24);
    whole.add_css_class("st-row");
    whole.append(&line);
    whole.append(&switch);
    let item = gtk::Box::new(gtk::Orientation::Vertical, 0);
    item.add_css_class("st-item");
    item.append(&whole);
    item
}

/// A search that is started and stopped with the same button.
fn search() -> TurnButton {
    let button = TurnButton::again("Search");
    button.add_css_class("st-heading-button");
    let show = |button: &TurnButton, works: bool| {
        button.set_works(works);
        button.set_text(if works { "Stop" } else { "Search" });
    };
    button.connect_clicked(move |button| {
        let works = !button.works();
        show(button, works);
        if works {
            glib::timeout_add_local_once(
                SEARCH,
                glib::clone!(
                    #[weak]
                    button,
                    move || show(&button, false)
                ),
            );
        }
    });
    button
}

/// The button whose arrow turns, in all its forms.
pub fn turns() -> gtk::Box {
    card(&[
        way_back(),
        row(
            "Take back",
            "It turns back once",
            "",
            &named(TurnButton::back(), "Take Back"),
        ),
        row(
            "Again",
            "The same button without a text",
            "",
            &named(TurnButton::default(), "Search Again"),
        ),
        row(
            "Again, with a text",
            "It turns once with each click",
            "",
            &TurnButton::again("Search Again"),
        ),
        row(
            "Search",
            "It turns as long as the search goes on",
            "",
            &search(),
        ),
    ])
}

fn handle() -> gtk::Image {
    let handle = gtk::Image::from_icon_name("list-drag-handle-symbolic");
    handle.add_css_class("st-dim");
    handle
}

/// Rows that are dragged to another place, one of them higher than the others.
pub fn layouts() -> gtk::Box {
    let list = Reorder::default();
    list.update_property(&[gtk::accessible::Property::Label("Layouts")]);
    for (name, hint) in [
        ("German", ""),
        ("English (US)", ""),
        ("French", "A row with a second line is higher"),
        ("Greek", ""),
    ] {
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        line.set_focusable(true);
        let texts = gtk::Box::new(gtk::Orientation::Vertical, 2);
        texts.set_hexpand(true);
        texts.set_valign(gtk::Align::Center);
        let title = label(name, "st-name");
        title.set_xalign(0.0);
        texts.append(&title);
        if !hint.is_empty() {
            let hint = label(hint, "st-dim");
            hint.set_xalign(0.0);
            texts.append(&hint);
        }
        let variants = gtk::DropDown::from_strings(&["Standard", "No dead keys"]);
        choices(&variants);
        let handle = handle();
        line.append(&handle);
        line.append(&texts);
        line.append(&variants);
        list.append(&line, &handle);
    }
    let card = card(&[]);
    card.add_css_class("sample-movables");
    card.append(&list);
    card
}

/// Two lists with rows that go from one to the other. The others make room while one is dragged.
pub fn between() -> gtk::Box {
    let whole = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    whole.set_homogeneous(true);
    let room = Room::default();
    for (title, names) in [
        ("Left", &["Workspaces", "Window", "Keyboard layout"][..]),
        ("Right", &["Clock", "Battery"]),
    ] {
        let lane = gtk::Box::new(gtk::Orientation::Vertical, 6);
        lane.add_css_class("st-card");
        lane.add_css_class("sample-lane");
        let heading = label(title, "st-dim");
        heading.set_xalign(0.0);
        lane.append(&heading);
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.update_property(&[gtk::accessible::Property::Label(title)]);
        for name in names {
            list.append(&movable(name, &room));
        }
        lane.append(&list);
        takes_rows(&lane, &list, &room);
        whole.append(&lane);
    }
    whole
}

/// A row that can be dragged to another list.
fn movable(name: &str, room: &Room) -> gtk::ListBoxRow {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    content.append(&handle());
    let title = label(name, "st-name");
    title.set_hexpand(true);
    title.set_xalign(0.0);
    content.append(&title);
    let row = gtk::ListBoxRow::builder().child(&content).build();
    row.add_css_class("st-movable");
    let source = gtk::DragSource::new();
    source.set_actions(gdk::DragAction::MOVE);
    source.connect_prepare(glib::clone!(
        #[weak]
        row,
        #[upgrade_or]
        None,
        move |_, _, _| Some(gdk::ContentProvider::for_value(&row.to_value()))
    ));
    drag_picture(&source, &row);
    room.follow(&source, &row);
    row.add_controller(source);
    row
}

/// Lets rows be dropped onto `lane`, into its `list`.
fn takes_rows(lane: &gtk::Box, list: &gtk::ListBox, room: &Room) {
    let target = gtk::DropTarget::new(gtk::ListBoxRow::static_type(), gdk::DragAction::MOVE);
    target.connect_motion(glib::clone!(
        #[weak]
        lane,
        #[weak]
        list,
        #[strong]
        room,
        #[upgrade_or]
        gdk::DragAction::empty(),
        move |_, x, y| {
            if !room.is_at(&lane, x, y) {
                #[expect(clippy::cast_possible_truncation, reason = "a place in pixels")]
                let point = graphene::Point::new(x as f32, y as f32);
                let middle = lane.compute_point(&list, &point).map(|point| point.y());
                let row = middle.and_then(|y| {
                    #[expect(clippy::cast_possible_truncation, reason = "a place in pixels")]
                    let row = list.row_at_y(y as i32)?;
                    let area = row.compute_bounds(&list)?;
                    Some(row.index() + i32::from(y > area.center().y()))
                });
                room.open(&list, row);
            }
            gdk::DragAction::MOVE
        }
    ));
    target.connect_leave(glib::clone!(
        #[strong]
        room,
        move |_| room.close()
    ));
    target.connect_drop(glib::clone!(
        #[strong]
        room,
        move |_, value, _, _| {
            let Ok(row) = value.get::<gtk::ListBoxRow>() else {
                return false;
            };
            let Some((list, next)) = room.place() else {
                return false;
            };
            if let Some(before) = row.parent().and_downcast::<gtk::ListBox>() {
                before.remove(&row);
            }
            list.insert(&row, next.map_or(-1, |next| next.index()));
            true
        }
    ));
    lane.add_controller(target);
}

/// Choices with one picture and with several.
fn pictures() -> gtk::Box {
    let draw = |names: &'static [(&str, &[&str])]| {
        let titles: Vec<&str> = names.iter().map(|(title, _)| *title).collect();
        let choice = gtk::DropDown::from_strings(&titles);
        choices(&choice);
        let most = names.iter().map(|(_, icons)| icons.len()).max();
        let wide = width_of(most.unwrap_or_default(), 20);
        previews(&choice, wide, move |title| {
            let icons = names.iter().find(|(name, _)| *name == title)?.1;
            let theme = gtk::IconTheme::for_display(&gdk::Display::default()?);
            let icons: Vec<gdk::Paintable> = icons
                .iter()
                .map(|icon| {
                    let direction = gtk::TextDirection::None;
                    let flags = gtk::IconLookupFlags::empty();
                    theme
                        .lookup_icon(icon, &[], 20, 1, direction, flags)
                        .upcast()
                })
                .collect();
            side_by_side(&icons, 20)
        });
        choice
    };
    let one = draw(&[
        ("Folder", &["folder"]),
        ("Text", &["text-x-generic"]),
        ("Without a picture", &[]),
    ]);
    let several = draw(&[
        ("Files", &["folder", "text-x-generic", "user-trash"]),
        ("Places", &["user-home", "user-desktop", "folder"]),
    ]);
    card(&[
        row("Cursor", "A picture before each choice", "", &one),
        row("Icons", "Several of them", "", &several),
    ])
}

/// Values that are longer and shorter than the handle of a slider.
fn numbers() -> gtk::Box {
    let slider = |high: f64, value: f64, unit: &'static str| {
        let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, high, 1.0);
        scale.set_width_request(260);
        scale.set_value(value);
        Slider::new(&scale, move |value| format!("{value:.0}{unit}"))
    };
    card(&[
        row("Opacity", "", "", &slider(100.0, 100.0, " %")),
        row("Delay", "", "", &slider(2000.0, 600.0, " ms")),
        row("Gap", "", "", &slider(20.0, 4.0, "")),
    ])
}

/// Tabs for things that come and go, more than there is room for: the others are in the menu at the
/// end. The page stays the same, only what it says changes.
pub fn many_tabs() -> gtk::Box {
    let names = [
        "All",
        "Laptop keyboard",
        "Extra buttons",
        "Logitech K380",
        "Keyboard with quite a long name",
        "Keypad",
        "Remote control",
        "Sleep button",
        "Video bus",
    ];
    let tabs = Segments::tabs(&names[..1]);
    tabs.set_more("More");
    tabs.set_names(&names, 0);
    let text = label("All", "st-dim");
    text.set_xalign(0.0);
    text.set_margin_top(12);
    let pages = Pages::new(&[text.upcast_ref()]);
    let before = Cell::new(0);
    tabs.connect_picked(glib::clone!(
        #[weak]
        pages,
        move |_, index| {
            let forward = index > before.replace(index);
            pages.renew(forward, || text.set_text(names[index as usize]));
        }
    ));
    let whole = gtk::Box::new(gtk::Orientation::Vertical, 0);
    whole.set_halign(gtk::Align::Start);
    whole.set_size_request(480, -1);
    whole.append(&tabs);
    whole.append(&pages);
    whole
}

/// What a panel shows, in an order of one's own.
fn picked_in_order() -> gtk::Box {
    let offered = [
        ("title", "Title"),
        ("dnd", "Do Not Disturb"),
        ("notifications", "Notifications"),
        ("player", "Media player"),
        ("volume", "Volume"),
        ("brightness", "Brightness"),
    ]
    .map(|(id, name)| (id.to_owned(), name.to_owned()));
    let list = Checklist::new(&offered);
    list.show(&offered[..3]);
    let whole = card(&[]);
    whole.add_css_class("sample-movables");
    whole.append(&list);
    whole
}

/// An option that comes and goes, such as a mode that only the device can choose.
fn comes_and_goes() -> gtk::Box {
    let steps = Segments::new(&["Off", "Auto", "1", "2"]);
    steps.offer(1, false);
    let switch = Switch::new();
    switch.connect_active_notify(glib::clone!(
        #[weak]
        steps,
        move |switch| {
            steps.offer(1, switch.active());
            steps.show(Some(usize::from(switch.active())));
        }
    ));
    card(&[
        row("Keyboard light", "", "", &steps),
        row("Auto", "As if it was chosen on the keyboard", "", &switch),
    ])
}

/// Which workspace is on which display.
fn workspaces(displays: &[&str]) -> gtk::Box {
    let things: Vec<Thing> = (1..=10)
        .map(|number| Thing {
            id: number.to_string(),
            text: number.to_string(),
            detail: match number {
                1 if displays.len() > 2 => "web".to_owned(),
                5 if displays.len() > 2 => "mail".to_owned(),
                _ => String::new(),
            },
            label: format!("Workspace {number}"),
            place: (number - 1) % displays.len(),
        })
        .collect();
    let places = Places::new();
    places.set_hint("Click to send it to the next display, or drag it");
    let names: Vec<String> = displays.iter().map(|&name| name.to_owned()).collect();
    places.show(&names, &things);
    let whole = card(&[]);
    whole.add_css_class("sample-places");
    whole.append(&places);
    whole
}

/// The sections of the page of the controls.
pub fn sections() -> [gtk::Box; 8] {
    [
        section("Again, and back", &[turns().upcast_ref()]),
        section(
            "Workspaces on displays",
            &[
                workspaces(&["Samsung", "Built-in"]).upcast_ref(),
                workspaces(&["Samsung", "Dell", "Built-in"]).upcast_ref(),
            ],
        ),
        section("Rows in an order", &[layouts().upcast_ref()]),
        section("From one list to another", &[between().upcast_ref()]),
        section(
            "Some of several, in an order",
            &[picked_in_order().upcast_ref()],
        ),
        section(
            "An option that comes and goes",
            &[comes_and_goes().upcast_ref()],
        ),
        section("Choices with pictures", &[pictures().upcast_ref()]),
        section("Long and short values", &[numbers().upcast_ref()]),
    ]
}
