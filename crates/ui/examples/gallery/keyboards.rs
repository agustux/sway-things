// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A keyboard with what is on its keys. The layouts are the real ones of the system, read from its
//! XKB files, as made-up ones would say little about how full a key gets.

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::xkb::picture::{Legend, Names, Picture};
use sway_things_ui::KeyPicture;
use sway_things_ui::key_picture::{KeyText, PictureKey, Sign, legend};

use super::item::{card, row};

/// Layouts with much, little and other things on their keys: the name, the layout, its variant.
const LAYOUTS: [(&str, &str, &str); 12] = [
    ("German", "de", ""),
    ("German (no dead keys)", "de", "nodeadkeys"),
    ("English (US)", "us", ""),
    ("English (intl., with AltGr dead keys)", "us", "altgr-intl"),
    ("French", "fr", ""),
    ("German (Neo 2)", "de", "neo"),
    ("Russian", "ru", ""),
    ("Arabic", "ara", ""),
    ("Japanese", "jp", ""),
    ("Portuguese (Brazil)", "br", ""),
    // Few systems have fonts for these: a key stays empty then.
    ("Dzongkha", "bt", ""),
    ("Khmer (Cambodia)", "kh", ""),
];

/// The keys of the layout at `index`, as the component takes them.
fn keys(index: usize) -> Vec<PictureKey> {
    let Some((_, layout, variant)) = LAYOUTS.get(index) else {
        return Vec::new();
    };
    let names = Names {
        layout: (*layout).to_owned(),
        variant: (*variant).to_owned(),
        ..Names::default()
    };
    let Some(picture) = Picture::read(&names) else {
        return Vec::new();
    };
    picture
        .keys
        .into_iter()
        .map(|key| PictureKey {
            row: key.row,
            x: key.x,
            width: key.width,
            below: key.below,
            texts: [key.plain, key.shift, key.alt_gr, key.shift_alt_gr]
                .map(|legend| legend.map(|legend| text(legend, key.width))),
        })
        .collect()
}

/// What `legend` is called on a key that is `width` quarters wide.
fn text(legend: Legend, width: u16) -> KeyText {
    match legend {
        Legend::Text(text) => KeyText::Types(text),
        Legend::Dead(accent) => KeyText::Accent(accent),
        Legend::Function(name) => KeyText::Name(
            match name.as_str() {
                "BackSpace" if width <= 4 => "⌫",
                "BackSpace" => "Backspace",
                "Return" => "Enter",
                "Caps_Lock" => "Caps Lock",
                "Shift_L" | "Shift_R" => "Shift",
                "Control_L" | "Control_R" => "Ctrl",
                "Alt_L" | "Alt_R" => "Alt",
                "Super_L" | "Super_R" => "Super",
                "ISO_Level3_Shift" => "AltGr",
                "ISO_Level5_Shift" => "Level 5",
                "Zenkaku_Hankaku" => "半/全",
                "Eisu_toggle" => "英数",
                "Muhenkan" => "無変換",
                "Henkan_Mode" => "変換",
                "Hiragana_Katakana" => "かな",
                other => other,
            }
            .to_owned(),
        ),
    }
}

/// A picture of the keyboard, for a layout to choose.
pub fn keyboards() -> gtk::Box {
    let first = LAYOUTS.first().map_or("", |(name, _, _)| *name);
    let picture = KeyPicture::new(first, keys(0));
    let layouts = gtk::DropDown::from_strings(&LAYOUTS.map(|(name, _, _)| name));
    sway_things_ui::choices(&layouts);
    layouts.connect_selected_notify(glib::clone!(
        #[weak]
        picture,
        move |layouts| {
            let index = layouts.selected() as usize;
            let name = LAYOUTS.get(index).map_or("", |(name, _, _)| *name);
            picture.show(name, keys(index));
        }
    ));
    let item = gtk::Box::new(gtk::Orientation::Vertical, 0);
    item.add_css_class("st-item");
    item.add_css_class("sample-keyboard");
    item.append(&picture);
    let signs = legend(&[
        (Sign::AltGr, "@", "with AltGr"),
        (Sign::Accent, "^", "waits for the next letter"),
    ]);
    signs.set_margin_top(10);
    item.append(&signs);
    card(&[
        row("Layout", "The real ones of this system", "", &layouts),
        item,
    ])
}
