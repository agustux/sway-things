// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The row of a setting in each of its states, rows that belong together, and ink bars.

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::command::Color;
use sway_things_ui::badge::{Look, badge};
use sway_things_ui::code::Language;
use sway_things_ui::copy_button::Names;
use sway_things_ui::glyph::Shape;
use sway_things_ui::icon_tile::{icon_tile, tile_with};
use sway_things_ui::linked::{Part, linked};
use sway_things_ui::{Busy, Code, Glyph, Group, Ink, Row, Switch, Toggle, TurnButton};

use super::item::{add_badge, card, in_card, label, row};

/// The buttons beside the title come and go with the switch, and the control stays where it is.
fn changed() -> gtk::Box {
    let switch = Switch::new();
    let item = row(
        "Natural scrolling",
        "Turn it on: the buttons beside the name come without moving anything",
        "",
        &switch,
    );
    let reset = TurnButton::default();
    reset.set_takes_back();
    reset.set_tooltip_text(Some("Reset to default"));
    let machine = Toggle::new(
        "This machine only",
        &gtk::Image::from_icon_name("computer-symbolic"),
    );
    machine.set_tooltip_text(Some("This machine only"));
    if let Some(row) = item.first_child().and_downcast::<Row>() {
        row.add_action(&reset);
        row.add_action(&machine);
    }
    for button in [reset.upcast_ref::<gtk::Widget>(), machine.upcast_ref()] {
        switch
            .bind_property("active", button, "visible")
            .sync_create()
            .build();
    }
    reset.connect_clicked(glib::clone!(
        #[weak]
        switch,
        move |_| switch.set_active(false)
    ));
    item
}

/// A click on the control goes wrong.
fn failing() -> gtk::Box {
    let button = gtk::Button::with_label("Try It");
    let item = row(
        "Night light",
        "What went wrong unfolds below the row",
        "",
        &button,
    );
    if let Some(row) = item.first_child().and_downcast::<Row>() {
        row.problem().set_closable("Dismiss");
        row.problem().set_about(&button);
        button.connect_clicked(glib::clone!(
            #[weak]
            row,
            move |_| row.set_problem(Some("wlsunset can't be started"))
        ));
    }
    item
}

/// A row with everything that can stand below its name, whose control can't be used.
fn locked() -> gtk::Box {
    let switch = Switch::new();
    switch.set_sensitive(false);
    let item = row(
        "Tearing",
        "Shows pictures as soon as they are ready",
        "allow_tearing no",
        &switch,
    );
    if let Some(row) = item.first_child().and_downcast::<Row>() {
        Row::say(row.note(), "The same as for all displays");
    }
    add_badge(
        &item,
        &badge(
            "Needs sway 1.11",
            Some("changes-prevent-symbolic"),
            Look::Outline,
        ),
    );
    item
}

/// A row whose program isn't installed: the badge with a link beside it, and what installs it.
fn without_program() -> gtk::Box {
    let switch = Switch::new();
    switch.set_sensitive(false);
    let item = row(
        "Volume keys",
        "Volume up and down, mute and microphone mute with wpctl",
        "",
        &switch,
    );
    if let Some(row) = item.first_child().and_downcast::<Row>() {
        let badge = badge(
            "Requires wpctl",
            Some("changes-prevent-symbolic"),
            Look::Outline,
        );
        let link = linked(&[Part::Link("Helper Programs", "wpctl")], |_, _| {});
        link.add_css_class("st-dim");
        row.set_badges(&[badge.upcast(), link.upcast()]);
        let names = Names {
            copy: "Copy Command".to_owned(),
            copied: "Copied".to_owned(),
        };
        let text = "sudo zypper install wireplumber";
        let command = Code::new("Command", text, Language::Command, names);
        row.set_below(&[command.upcast()]);
    }
    item
}

/// The row of a setting.
pub fn settings() -> gtk::Box {
    card(&[changed(), failing(), locked(), without_program()])
}

/// The things in a list: devices with their icon in front, a name that is cut off, a badge beside
/// the name, a state of more than a text, and a name alone.
pub fn things() -> gtk::Box {
    let printer = Row::item("Brother HL-L2350DW in the hallway on the second floor");
    printer.add_lead(&icon_tile(&gtk::Image::from_icon_name("printer-symbolic")));
    printer.set_badges(&[badge("Default", None, Look::Outline).upcast()]);
    let state = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    state.append(&Busy::default());
    state.append(&label("Printing", "st-dim"));
    printer.add_line(&state);
    printer.controls().append(&gtk::Button::with_label("Pause"));
    let headphones = Row::item("Headphones");
    headphones.add_lead(&icon_tile(&gtk::Image::from_icon_name(
        "audio-headphones-symbolic",
    )));
    Row::say(headphones.hint(), "Connected, battery 80 %");
    headphones
        .controls()
        .append(&gtk::Button::with_label("Disconnect"));
    let nameless = Row::item("A name without anything to say about it");
    nameless.add_lead(&icon_tile(&gtk::Image::from_icon_name(
        "input-mouse-symbolic",
    )));
    nameless
        .controls()
        .append(&gtk::Button::with_label("Connect"));
    let network = Row::item("Library");
    network.add_lead(&tile_with(&Glyph::new(Shape::Signal, 0.75)));
    Row::say(network.hint(), "Saved, WPA2");
    network
        .controls()
        .append(&gtk::Button::with_label("Connect"));
    card(&[printer, headphones, network, nameless].map(|row| in_card(&row)))
}

/// Rows that unfold others.
pub fn groups() -> gtk::Box {
    let member = |name: &str| -> gtk::Widget {
        let row = Row::new(name);
        row.controls().append(&Switch::new());
        row.upcast()
    };
    let colors = Group::new(
        "Focused window",
        &["Border", "Background", "Text"].map(member),
    );
    colors.set_directive(Some("client.focused #4c7899 #285577 #ffffff"));
    let samples = [
        Color::rgb(0x4c, 0x78, 0x99),
        Color::rgb(0x28, 0x55, 0x77),
        Color::rgb(0xff, 0xff, 0xff),
    ];
    colors.set_colors(&samples.map(|color| (color, color.to_string())));
    let theme = Group::new("Cursor theme", &["Theme", "Size"].map(member));
    theme.set_values("Default · 24 px");
    // Values in the same unit have their names, and wrap where there is no room.
    let margins = Group::new("Margins", &["Top", "Sides", "Bottom"].map(member));
    margins.set_values("Top: 0 px · Sides: 8 px · Bottom: 0 px");
    let card = card(&[]);
    card.append(&colors);
    card.append(&theme);
    card.append(&margins);
    card
}

/// How much ink is left, as a line of its own and small beside each other.
pub fn inks() -> gtk::Box {
    let (cyan, magenta, yellow) = (
        Color::rgb(0x00, 0xa0, 0xd0),
        Color::rgb(0xd0, 0x20, 0x80),
        Color::rgb(0xe8, 0xc8, 0x20),
    );
    let small = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    for (color, level) in [(cyan, 0.9), (magenta, 0.4), (yellow, 0.1)] {
        small.append(&Ink::upright(&[color], Some(level)));
    }
    small.append(&Ink::upright(&[], None));
    card(&[
        row(
            "Ink",
            "The last one doesn't say how much is left",
            "",
            &small,
        ),
        row(
            "Three colors in one cartridge",
            "",
            "",
            &Ink::lying(&[cyan, magenta, yellow], Some(0.6)),
        ),
        row(
            "Black",
            "",
            "",
            &Ink::lying(&[Color::rgb(0, 0, 0)], Some(0.25)),
        ),
    ])
}
