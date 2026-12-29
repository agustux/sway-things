// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is on the keys of a keyboard layout, below the layouts of the Keyboard page: a
//! [`KeyPicture`](sway_things_ui::KeyPicture) of the layout with its variant, the model and the XKB options in effect.
//!
//! With several layouts, [`Segments`](sway_things_ui::Segments) above it pick which one it shows. A layout that was just
//! added, or got another variant, is shown without a click. The keymap is compiled off the main
//! loop.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use sway_things_core::packages::fonts_with;
use sway_things_core::registry::{Registry, Value};
use sway_things_core::xkb::MAX_LAYOUTS;
use sway_things_core::xkb::picture::{Key, Legend, Names, Picture};
use sway_things_ui::key_picture::{KeyText, PictureKey, Sign, legend};

use super::SettingRow;
use super::layout_list::{LAYOUTS, VARIANTS};
use super::message::{self, Kind};
use super::rows::follow;
use crate::i18n::{Msg, msg, tr, trf};
use crate::model::Model;
use crate::xkb;

/// The key of the keyboard model.
const MODEL: &str = sway_things_core::registry::input::XKB_MODEL;
/// The key of the XKB options.
const OPTIONS: &str = sway_things_core::registry::input::XKB_OPTIONS;

/// What the colors in the picture mean, each after a character in its color.
const ALT_GR: Msg = msg!("with AltGr");
const DEAD: Msg = msg!("waits for the next letter");
/// Said below the picture if keys are empty for want of a font.
const NO_FONT: Msg = msg!("Some keys are empty because no installed font has their characters");
/// Said instead of the picture for a layout that isn't installed.
const NO_PICTURE: Msg = msg!("There is no picture of this layout");

/// A layout with its variant.
type Pair = (String, String);

mod imp {
    use std::cell::{Cell, RefCell};

    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use sway_things_core::xkb::picture::Names;
    use sway_things_ui::{KeyPicture, Segments};

    use super::Pair;

    pub struct LayoutPicture {
        pub layouts: Segments,
        pub picture: KeyPicture,
        /// What is said about the picture.
        pub below: gtk::Box,
        /// The layouts to pick from.
        pub pairs: RefCell<Vec<Pair>>,
        /// The model and the options in effect.
        pub around: RefCell<(String, Vec<String>)>,
        pub picked: Cell<usize>,
        /// What the picture was asked to show last: an answer for anything else comes too late.
        pub asked: RefCell<Option<Names>>,
    }

    impl Default for LayoutPicture {
        fn default() -> Self {
            Self {
                layouts: Segments::new(&[]),
                picture: KeyPicture::default(),
                below: gtk::Box::new(gtk::Orientation::Vertical, 10),
                pairs: RefCell::default(),
                around: RefCell::default(),
                picked: Cell::default(),
                asked: RefCell::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for LayoutPicture {
        const NAME: &'static str = "StLayoutPicture";
        type Type = super::LayoutPicture;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-layout-picture");
            klass.set_layout_manager_type::<gtk::BoxLayout>();
        }
    }

    impl ObjectImpl for LayoutPicture {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for LayoutPicture {}
}

glib::wrapper! {
    /// The picture, with the layouts to pick from above it and a note below it.
    pub struct LayoutPicture(ObjectSubclass<imp::LayoutPicture>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl LayoutPicture {
    /// The picture for the row of the layouts setting, `row`.
    pub fn new(model: &Model, row: &SettingRow) -> Self {
        let whole: Self = glib::Object::new();
        let imp = whole.imp();
        if let Some(layout) = whole.layout_manager().and_downcast::<gtk::BoxLayout>() {
            layout.set_orientation(gtk::Orientation::Vertical);
            layout.set_spacing(10);
        }
        imp.layouts.set_halign(gtk::Align::Center);
        imp.layouts.set_visible(false);
        imp.layouts.set_more(tr(msg!("More")));
        imp.layouts
            .update_property(&[gtk::accessible::Property::Label(tr(msg!(
                "Layout in the picture"
            )))]);
        imp.layouts.set_parent(&whole);
        imp.picture.set_parent(&whole);
        imp.below.set_parent(&whole);
        imp.layouts.connect_picked(glib::clone!(
            #[weak]
            whole,
            move |_, at| {
                whole.imp().picked.set(at as usize);
                whole.draw_picked();
            }
        ));
        follow(
            model,
            row,
            glib::clone!(
                #[weak]
                whole,
                #[weak]
                model,
                #[weak]
                row,
                move || whole.refresh(&model, &row)
            ),
        );
        whole
    }

    /// Brings the layouts to pick from up to date, and the picture with them.
    fn refresh(&self, model: &Model, row: &SettingRow) {
        let parts = self.imp();
        let device = row.device();
        let value = |key: &str| {
            let setting = Registry::builtin().get(key)?;
            Some(model.view(setting, device.as_deref())?.value)
        };
        let list = |key: &str| match value(key) {
            Some(Value::List(items)) => items,
            _ => Vec::new(),
        };
        let variants = list(VARIANTS);
        let pairs: Vec<Pair> = list(LAYOUTS)
            .into_iter()
            // The others do nothing.
            .take(MAX_LAYOUTS)
            .enumerate()
            .map(|(index, layout)| (layout, variants.get(index).cloned().unwrap_or_default()))
            .collect();
        let keyboard = match value(MODEL) {
            Some(Value::Text(model)) => model,
            _ => String::new(),
        };
        parts.around.replace((keyboard, list(OPTIONS)));
        let before = parts.pairs.replace(pairs.clone());
        if before != pairs {
            let picked = picked_after(&before, parts.picked.get(), &pairs);
            parts.picked.set(picked);
            let labels: Vec<String> = pairs.iter().map(label).collect();
            let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
            parts.layouts.set_names(&labels, picked);
            parts.layouts.set_visible(pairs.len() > 1);
        }
        self.set_visible(!pairs.is_empty());
        self.draw_picked();
    }

    /// Reads and shows the picture of the layout that is picked, unless it is shown.
    fn draw_picked(&self) {
        let parts = self.imp();
        let Some(pair) = parts.pairs.borrow().get(parts.picked.get()).cloned() else {
            return;
        };
        let (model, options) = parts.around.borrow().clone();
        let names = Names {
            model,
            layout: pair.0.clone(),
            variant: pair.1.clone(),
            options,
        };
        if parts.asked.borrow().as_ref() == Some(&names) {
            return;
        }
        parts.asked.replace(Some(names.clone()));
        let wanted = names.clone();
        let reading = gio::spawn_blocking(move || Picture::read(&names));
        let whole = self.downgrade();
        glib::spawn_future_local(async move {
            let picture = reading.await.ok().flatten();
            let Some(whole) = whole.upgrade() else {
                return;
            };
            let parts = whole.imp();
            if parts.asked.borrow().as_ref() != Some(&wanted) {
                return;
            }
            parts.picture.set_visible(picture.is_some());
            if let Some(picture) = picture {
                let name = trf(
                    msg!("Picture of the keyboard with {layout}"),
                    &[("layout", &label(&pair))],
                );
                parts
                    .picture
                    .show(&name, picture.keys.into_iter().map(key).collect());
                whole.say_below();
            } else {
                whole.fill_below(&[crate::widgets::text::dim(tr(NO_PICTURE)).upcast()]);
            }
        });
    }
}

impl LayoutPicture {
    /// Says below the picture what its colors mean and how to get a font for the empty keys.
    fn say_below(&self) {
        let picture = &self.imp().picture;
        let missing = picture.missing();
        let mut parts: Vec<gtk::Widget> = Vec::new();
        let signs = signs(&picture.keys(), &missing);
        let signs: Vec<(Sign, &str, &str)> = signs
            .iter()
            .map(|(sign, sample)| {
                let said = match sign {
                    Sign::AltGr => ALT_GR,
                    Sign::Accent => DEAD,
                };
                (*sign, sample.as_str(), tr(said))
            })
            .collect();
        if !signs.is_empty() {
            parts.push(legend(&signs).upcast());
        }
        let fonts = fonts_with(&missing.concat());
        if !fonts.is_empty() {
            parts.push(message::install(Kind::Info, tr(NO_FONT), &fonts).upcast());
        }
        self.fill_below(&parts);
    }

    fn fill_below(&self, parts: &[gtk::Widget]) {
        let below = &self.imp().below;
        while let Some(child) = below.first_child() {
            below.remove(&child);
        }
        for part in parts {
            below.append(part);
        }
        below.set_visible(!parts.is_empty());
    }
}

/// Which of the layouts `now` the picture shows, if it showed the one at `picked` of those
/// `before`: one that is new, else the same one, wherever it is now.
fn picked_after(before: &[Pair], picked: usize, now: &[Pair]) -> usize {
    let new = now.iter().position(|pair| !before.contains(pair));
    let same = before
        .get(picked)
        .and_then(|shown| now.iter().position(|pair| pair == shown));
    // At first, all are new.
    new.filter(|_| !before.is_empty())
        .or(same)
        .unwrap_or_else(|| picked.min(now.len().saturating_sub(1)))
}

/// The name of a layout with its variant.
fn label((layout, variant): &Pair) -> String {
    if variant.is_empty() {
        xkb::layout_label(layout)
    } else {
        xkb::variant_label(layout, variant)
    }
}

/// The colors on `keys`, each with a character in it to show what it means: one that isn't `missing`.
fn signs(keys: &[PictureKey], missing: &[String]) -> Vec<(Sign, String)> {
    let of = |sign: Sign| {
        let texts = keys.iter().flat_map(|key| key.texts.iter().enumerate());
        texts.filter_map(move |(level, text)| match (sign, text.as_ref()?) {
            (Sign::AltGr, KeyText::Types(text)) if level > 1 => Some(text),
            (Sign::Accent, KeyText::Accent(text)) => Some(text),
            _ => None,
        })
    };
    // One that many know from there, and that is easy to see, if it is on a key.
    let known = [(Sign::AltGr, ["@", "€"]), (Sign::Accent, ["^", "~"])];
    let signs = known.into_iter().filter_map(|(sign, known)| {
        let there: Vec<&String> = of(sign).filter(|text| !missing.contains(text)).collect();
        let best = known
            .into_iter()
            .find_map(|known| there.iter().find(|text| **text == known));
        Some((sign, (*best.or(there.first())?).clone()))
    });
    signs.collect()
}

/// `key` as the component takes it.
fn key(key: Key) -> PictureKey {
    let width = key.width;
    let text = |legend: Legend| match legend {
        Legend::Text(text) => KeyText::Types(text),
        Legend::Dead(accent) => KeyText::Accent(accent),
        Legend::Function(name) => KeyText::Name(name_of(&name, width)),
    };
    PictureKey {
        row: key.row,
        x: key.x,
        width,
        below: key.below,
        texts: [key.plain, key.shift, key.alt_gr, key.shift_alt_gr].map(|legend| legend.map(text)),
    }
}

/// What a key that does `keysym` is called, if it is `width` quarters of a normal key wide.
fn name_of(keysym: &str, width: u16) -> String {
    // The signs on the keys of a Japanese and a Korean keyboard, the same in every language.
    let sign = match keysym {
        "BackSpace" if width <= 4 => "⌫",
        "Zenkaku_Hankaku" => "半/全",
        "Eisu_toggle" => "英数",
        "Muhenkan" => "無変換",
        "Henkan_Mode" => "変換",
        "Hiragana_Katakana" => "かな",
        "Hangul" => "한/영",
        "Hangul_Hanja" => "한자",
        _ => "",
    };
    if !sign.is_empty() {
        return sign.to_owned();
    }
    let name = match keysym {
        "BackSpace" => msg!("Backspace"),
        "Tab" => msg!("Tab"),
        "Return" => msg!("Enter"),
        "Escape" => msg!("Esc"),
        "Delete" => msg!("Delete"),
        "Shift_L" | "Shift_R" => msg!("Shift"),
        "Control_L" | "Control_R" => msg!("Ctrl"),
        "Alt_L" | "Alt_R" => msg!("Alt"),
        "Super_L" | "Super_R" => msg!("Super"),
        "Caps_Lock" => msg!("Caps Lock"),
        "ISO_Level3_Shift" => msg!("AltGr"),
        "ISO_Level5_Shift" => msg!("Level 5"),
        "Multi_key" => msg!("Compose"),
        "Menu" => msg!("Menu"),
        _ => return keysym.replace('_', " "),
    };
    tr(name).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pairs(names: &[(&str, &str)]) -> Vec<Pair> {
        let owned = |(layout, variant): &(&str, &str)| ((*layout).into(), (*variant).into());
        names.iter().map(owned).collect()
    }

    #[test]
    fn the_picture_follows_what_changes() {
        let two = pairs(&[("us", ""), ("de", "")]);
        // At first the first one
        assert_eq!(picked_after(&[], 0, &two), 0);
        // An added one, and one with another variant
        let added = pairs(&[("us", ""), ("de", ""), ("fr", "")]);
        assert_eq!(picked_after(&two, 0, &added), 2);
        let changed = pairs(&[("us", ""), ("de", "nodeadkeys")]);
        assert_eq!(picked_after(&two, 0, &changed), 1);
        // The same one after a move
        let moved = pairs(&[("de", ""), ("us", "")]);
        assert_eq!(picked_after(&two, 0, &moved), 1);
        // Another one if it was removed
        assert_eq!(picked_after(&two, 1, &pairs(&[("us", "")])), 0);
        assert_eq!(picked_after(&two, 1, &[]), 0);
    }

    #[test]
    fn the_legend_has_only_the_colors_that_are_there() {
        let signs = |layout: &str, missing: &[&str]| {
            let names = Names {
                layout: layout.to_owned(),
                ..Names::default()
            };
            let keys = Picture::read(&names).map(|picture| picture.keys);
            let keys: Vec<PictureKey> = keys.into_iter().flatten().map(key).collect();
            let missing: Vec<String> = missing.iter().map(|&text| text.to_owned()).collect();
            super::signs(&keys, &missing)
        };
        assert_eq!(signs("us", &[]), []);
        let german = signs("de", &[]);
        assert_eq!(german.len(), 2);
        assert_eq!(german.first(), Some(&(Sign::AltGr, "@".to_owned())));
        assert_eq!(german.last().map(|(sign, _)| *sign), Some(Sign::Accent));
        // Another one if that can't be seen
        let without = signs("de", &["@"]);
        assert!(without.iter().all(|(_, sample)| sample != "@"));
        assert_eq!(without.len(), 2);
    }

    #[test]
    fn keys_have_names() {
        assert_eq!(name_of("BackSpace", 8), "Backspace");
        assert_eq!(name_of("BackSpace", 4), "⌫");
        assert_eq!(name_of("Return", 9), "Enter");
        assert_eq!(name_of("ISO_Level3_Shift", 5), "AltGr");
    }
}
