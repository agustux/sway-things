// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the Notifications page shows of swaync's panel: a small desktop on which it opens and
//! closes as it is set up, and the one list of its buttons in two parts, those that always show
//! and those that fold out below them.

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::notifications::Stored;
use sway_things_core::notifications::look::{self, Look};
use sway_things_core::notifications::swaync;
use sway_things_core::registry::notifications::{self as keys, swaync as swaync_keys};
use sway_things_core::registry::{Registry, Value};
use sway_things_ui::small_desktop::{
    PanelButton, PanelColors, PanelLook, PanelPart, PanelTexts, Side,
};
use sway_things_ui::{Checklist, SmallDesktop};

use super::SettingRow;
use super::rows::plain_row;
use crate::i18n::{msg, tr};
use crate::model::Model;
use crate::style;

/// The id of the line in the list of buttons: what is below it folds out.
const DIVIDER: &str = "more";

/// Pixels of the picture for pixels of the panel: swaync's own width of 500 is 280 there.
const SCALE: (i32, i32) = (14, 25);

/// The small desktop with the panel, and below it the row that opens and closes it.
pub fn preview(model: &Model) -> Vec<gtk::Widget> {
    let Some(look) = look_of(model) else {
        return Vec::new();
    };
    let time = glib::DateTime::now_local()
        .and_then(|now| now.format("%a %e %b, %H:%M"))
        .map(|time| time.to_string())
        .unwrap_or_default();
    let texts = PanelTexts {
        bell: tr(msg!("Open or close the notification panel")).to_owned(),
        more: swaync::MORE_LABEL.to_owned(),
        title: tr(msg!("Notifications")).to_owned(),
        clear: tr(msg!("Clear All")).to_owned(),
        quiet: tr(msg!("Do Not Disturb")).to_owned(),
        song: (
            tr(msg!("Moonlight Sonata")).to_owned(),
            tr(msg!("Ludwig van Beethoven")).to_owned(),
        ),
        notifications: vec![
            (
                tr(msg!("Backup finished")).to_owned(),
                tr(msg!("All files are saved")).to_owned(),
            ),
            (
                tr(msg!("Lunch with Alex")).to_owned(),
                tr(msg!("In 10 minutes")).to_owned(),
            ),
        ],
    };
    let desktop = SmallDesktop::new(&time, texts, &look);
    let button = gtk::Button::new();
    let say = |button: &gtk::Button, is_open: bool| {
        button.set_label(if is_open {
            tr(msg!("Close Panel"))
        } else {
            tr(msg!("Open Panel"))
        });
    };
    desktop.set_open(true);
    say(&button, true);
    desktop.connect_asked(glib::clone!(
        #[weak]
        button,
        move |is_open| say(&button, is_open)
    ));
    button.connect_clicked(glib::clone!(
        #[weak]
        desktop,
        move |button| {
            let open = !desktop.is_open();
            desktop.set_open(open);
            say(button, open);
        }
    ));
    let weak = desktop.downgrade();
    model.connect_changed(move |model| {
        if let (Some(desktop), Some(look)) = (weak.upgrade(), look_of(model)) {
            desktop.show_look(&look);
        }
    });
    let row = plain_row(
        tr(msg!("This is how the panel looks and moves")),
        None,
        &button,
    );
    vec![desktop.upcast(), row.upcast()]
}

/// The part of the picture for a widget of swaync. The line that names the apps that hold
/// notifications back has none: the panel shows it only while there is one.
fn part(widget: &str) -> Option<PanelPart> {
    Some(match widget {
        look::GRID => PanelPart::Buttons,
        "title" => PanelPart::Title,
        "dnd" => PanelPart::Quiet,
        "mpris" => PanelPart::Player,
        "volume" => PanelPart::Volume,
        "backlight" => PanelPart::Brightness,
        "notifications" => PanelPart::Notifications,
        _ => return None,
    })
}

/// What the panel looks like with the settings of `model`.
fn look_of(model: &Model) -> Option<PanelLook> {
    let look = Look::of(&Stored::new(&model.state()?));
    let buttons = |names: Vec<String>| {
        let known = names.iter().filter_map(|name| {
            Some(PanelButton {
                icon: swaync::icon(name),
                name: swaync::label(name)?.to_owned(),
                // Switches that are usually on; the picture doesn't ask.
                on: ["wifi", "bluetooth", "sound", "microphone"].contains(&name.as_str()),
            })
        });
        known.collect()
    };
    Some(PanelLook {
        side: match look.side {
            look::Side::Left => Side::Left,
            look::Side::Top => Side::Top,
            look::Side::Bottom => Side::Bottom,
            look::Side::Right => Side::Right,
        },
        slides: look.slides,
        width: i32::try_from(look.width).unwrap_or(i32::MAX / SCALE.0) * SCALE.0 / SCALE.1,
        parts: look
            .widgets
            .iter()
            .filter_map(|widget| part(widget))
            .collect(),
        first: buttons(look.first),
        more: buttons(look.more),
        colors: PanelColors {
            background: look.background.into(),
            text: look.text.into(),
            highlight: look.highlight.into(),
        },
        corners: look.corners,
    })
}

/// The list of the panel's buttons below `row`, the row of those that always show. Those that fold
/// out are a setting of their own, whose row isn't shown: the list stores both, and resetting `row`
/// resets both.
pub fn buttons(model: &Model, row: &SettingRow) -> gtk::Widget {
    row.store_with(|model, value| match value {
        Some(value) => model.set(swaync_keys::BUTTONS, None, value.clone()),
        None => {
            for key in [swaync_keys::BUTTONS, swaync_keys::MORE_BUTTONS] {
                model.reset(key, None);
            }
        }
    });
    let named = |button: &str| (button.to_owned(), button_name(button).to_owned());
    let offered: Vec<_> = keys::BUTTONS.iter().map(|item| named(item)).collect();
    let list = Checklist::divided(&offered, DIVIDER);
    list.connect_changed(glib::clone!(
        #[weak]
        model,
        #[weak]
        row,
        move |picked| {
            let at = picked.iter().position(|id| id == DIVIDER);
            let (first, more) = picked.split_at(at.unwrap_or(picked.len()));
            let more: Vec<String> = more.iter().skip(1).cloned().collect();
            row.change(Value::List(first.to_vec()));
            if names(&model, swaync_keys::MORE_BUTTONS) != more {
                model.set(swaync_keys::MORE_BUTTONS, None, Value::List(more));
            }
        }
    ));
    let hint = crate::widgets::text::wrapped(tr(msg!(
        "The panel shows them once “Buttons” is picked in its widgets"
    )));
    hint.add_css_class(style::DIM);
    let show = glib::clone!(
        #[weak]
        model,
        #[weak]
        row,
        #[weak]
        list,
        #[weak]
        hint,
        move || {
            let first = names(&model, swaync_keys::BUTTONS);
            let mut more = names(&model, swaync_keys::MORE_BUTTONS);
            more.retain(|name| !first.contains(name));
            let line = (DIVIDER.to_owned(), tr(msg!("More controls")).to_owned());
            let mut picked: Vec<_> = first.iter().map(|item| named(item)).collect();
            picked.push(line);
            picked.extend(more.iter().map(|item| named(item)));
            list.show(&picked);
            list.set_sensitive(row.locked().is_none());
            let widgets = names(&model, swaync_keys::WIDGETS);
            hint.set_visible(!widgets.iter().any(|widget| widget == look::GRID));
        }
    );
    show();
    model.connect_changed(move |_| show());
    let whole = gtk::Box::new(gtk::Orientation::Vertical, 8);
    whole.append(&list);
    whole.append(&hint);
    whole.upcast()
}

/// The name of a button in the list. One the page doesn't know keeps its own.
fn button_name(button: &str) -> &str {
    match button {
        "dnd" => tr(msg!("Do Not Disturb")),
        "wifi" => tr(msg!("Wi-Fi")),
        "bluetooth" => tr(msg!("Bluetooth")),
        "sound" => tr(msg!("Sound")),
        "microphone" => tr(msg!("Microphone")),
        "keep-awake" => tr(msg!("Keep awake")),
        "screenshot-region" => tr(msg!("Screenshot of an area")),
        "screenshot-display" => tr(msg!("Screenshot of the display")),
        "settings" => tr(msg!("Sway Things")),
        other => other,
    }
}

/// The names in the list `key`, as in effect.
fn names(model: &Model, key: &str) -> Vec<String> {
    let setting = Registry::builtin().get(key);
    match setting.and_then(|setting| model.view(setting, None)) {
        Some(view) => match view.value {
            Value::List(names) => names,
            _ => Vec::new(),
        },
        None => Vec::new(),
    }
}
