// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A picture of a keyboard with what is on its keys, as it is printed on them: what a key does
//! with Shift above, with `AltGr` at the right.
//!
//! It is only looked at. It gets as wide as there is room, up to a size, and its texts with it.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

/// How many quarters of a normal key's width the keyboard is wide, and high.
const WIDE: u16 = 60;
const HIGH: u16 = 20;

/// What a key does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyText {
    /// It types this.
    Types(String),
    /// It puts this accent on the letter that comes next.
    Accent(String),
    /// Its name, for a key that types nothing.
    Name(String),
}

impl KeyText {
    fn text(&self) -> &str {
        match self {
            Self::Types(text) | Self::Accent(text) | Self::Name(text) => text,
        }
    }
}

/// A key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureKey {
    /// Its row, from the top.
    pub row: u8,
    /// Where it starts, in quarters of a normal key.
    pub x: u16,
    /// How wide it is, in quarters of a normal key.
    pub width: u16,
    /// How wide its part in the row below is, which ends where the key does.
    pub below: Option<u16>,
    /// What it does alone, with Shift, with `AltGr` and with both. `None` is the same as with less.
    pub texts: [Option<KeyText>; 4],
}

mod imp {
    use std::cell::RefCell;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{gdk, glib, graphene, gsk, pango};

    use super::{HIGH, KeyText, PictureKey, WIDE};

    /// The width of a quarter of a key, in pixels: the least, the usual and the most.
    const QUARTER: [i32; 3] = [6, 11, 13];
    /// The space between two keys, in pixels.
    const GAP: f32 = 4.0;
    /// The part of a normal key's width the text on it is high.
    const TEXT: f32 = 0.27;
    /// The most a text is made smaller to fit on its key.
    const LEAST_SCALE: f32 = 0.6;

    pub struct KeyPicture {
        pub keys: RefCell<Vec<PictureKey>>,
        /// Not seen: they have the colors, from the stylesheet. A key, its edge, what is on it with
        /// Shift, with `AltGr`, and an accent.
        inks: [gtk::Box; 5],
    }

    const KEY: usize = 0;
    const EDGE: usize = 1;
    const DIM: usize = 2;
    const ALT_GR: usize = 3;
    const ACCENT: usize = 4;
    const INKS: [&str; 5] = ["key", "edge", "dim", "alt-gr", "accent"];

    impl Default for KeyPicture {
        fn default() -> Self {
            Self {
                keys: RefCell::default(),
                inks: std::array::from_fn(|_| gtk::Box::new(gtk::Orientation::Horizontal, 0)),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for KeyPicture {
        const NAME: &'static str = "StKeyPicture";
        type Type = super::KeyPicture;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-key-picture");
            klass.set_accessible_role(gtk::AccessibleRole::Img);
        }
    }

    impl ObjectImpl for KeyPicture {
        fn constructed(&self) {
            self.parent_constructed();
            let picture = self.obj();
            // A keyboard isn't mirrored where the text goes from right to left.
            picture.set_direction(gtk::TextDirection::Ltr);
            for (ink, class) in self.inks.iter().zip(INKS) {
                ink.add_css_class(class);
                ink.set_parent(&*picture);
            }
        }

        fn dispose(&self) {
            for ink in &self.inks {
                ink.unparent();
            }
        }
    }

    impl WidgetImpl for KeyPicture {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let [least, usual, most] = QUARTER;
            let (wide, high) = (i32::from(WIDE), i32::from(HIGH));
            if orientation == gtk::Orientation::Horizontal {
                return (least * wide, usual * wide, -1, -1);
            }
            let width = if for_size < 0 { usual * wide } else { for_size };
            let height = (width * high / wide).clamp(least * high, most * high);
            (height, height, -1, -1)
        }

        #[expect(clippy::cast_precision_loss, reason = "a size in pixels")]
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let picture = self.obj();
            let quarter = (picture.width() as f32 / f32::from(WIDE))
                .min(picture.height() as f32 / f32::from(HIGH));
            let left = (picture.width() as f32 - quarter * f32::from(WIDE)) / 2.0;
            snapshot.save();
            snapshot.translate(&graphene::Point::new(left.round(), 0.0));
            for key in &*self.keys.borrow() {
                self.draw(snapshot, key, quarter);
            }
            snapshot.restore();
        }
    }

    impl KeyPicture {
        fn ink(&self, which: usize) -> gdk::RGBA {
            self.inks
                .get(which)
                .map_or(gdk::RGBA::BLACK, WidgetExt::color)
        }

        fn draw(&self, snapshot: &gtk::Snapshot, key: &PictureKey, quarter: f32) {
            let high = 4.0 * quarter;
            let (x, y) = (f32::from(key.x) * quarter, f32::from(key.row) * high);
            let area = graphene::Rect::new(
                x + GAP / 2.0,
                y + GAP / 2.0,
                f32::from(key.width) * quarter - GAP,
                high - GAP,
            );
            let below = key.below.map(|below| f32::from(below) * quarter - GAP);
            let path = outline(&area, below, high, 5.0);
            snapshot.append_fill(&path, gsk::FillRule::Winding, &self.ink(KEY));
            let line = outline(
                &area.inset_r(0.5, 0.5),
                below.map(|below| below - 1.0),
                high,
                4.5,
            );
            snapshot.append_stroke(&line, &gsk::Stroke::new(1.0), &self.ink(EDGE));
            self.write(snapshot, key, &area, TEXT * high);
        }

        /// Writes what is on `key`, with letters `size` high.
        fn write(
            &self,
            snapshot: &gtk::Snapshot,
            key: &PictureKey,
            area: &graphene::Rect,
            size: f32,
        ) {
            let inside = area.inset_r(1.4 * GAP, GAP);
            let (normal, dim) = (self.obj().color(), self.ink(DIM));
            let [plain, shift, alt_gr, both] = key.texts.each_ref().map(Option::as_ref);
            if let Some(name @ KeyText::Name(_)) = plain {
                self.put(snapshot, name, &inside, (0.0, 0.5), size, &dim);
                return;
            }
            let middle = inside.width() / 2.0;
            let left = graphene::Rect::new(inside.x(), inside.y(), middle - 1.0, inside.height());
            let right = left.offset_r(middle + 1.0, 0.0);
            let blue = self.ink(ALT_GR);
            // A letter is on its key once, as the capital, and a little larger.
            let (plain, shift, large, above) = if capital(plain, shift) {
                (None, shift, size * 1.15, normal)
            } else {
                (plain, shift, size, dim)
            };
            let both = both.filter(|both| !capital(alt_gr, Some(both)));
            for (text, half, at, size, color) in [
                (plain, &left, (0.0, 1.0), size, normal),
                (shift, &left, (0.0, 0.0), large, above),
                (alt_gr, &right, (1.0, 1.0), size, blue),
                (both, &right, (1.0, 0.0), size, blue),
            ] {
                let Some(text) = text else {
                    continue;
                };
                let color = match text {
                    KeyText::Accent(_) => self.ink(ACCENT),
                    _ => color,
                };
                self.put(snapshot, text, half, at, size, &color);
            }
        }

        /// Writes `text` with letters `size` high into `area`, at the part of the free space `at`
        /// says, smaller if it is too wide.
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            reason = "sizes of a text of a few letters"
        )]
        fn put(
            &self,
            snapshot: &gtk::Snapshot,
            text: &KeyText,
            area: &graphene::Rect,
            at: (f32, f32),
            size: f32,
            color: &gdk::RGBA,
        ) {
            let scale = pango::SCALE as f32;
            let layout = self.obj().create_pango_layout(Some(text.text()));
            // An empty key says more than a box with a number.
            if layout.unknown_glyphs_count() > 0 {
                return;
            }
            let mut font = layout.context().font_description().unwrap_or_default();
            font.set_absolute_size(f64::from(size * scale));
            layout.set_font_description(Some(&font));
            let wide = layout.size().0 as f32 / scale;
            if wide > area.width() {
                let smaller = (area.width() / wide).max(LEAST_SCALE);
                font.set_absolute_size(f64::from(size * smaller * scale));
                layout.set_font_description(Some(&font));
                // Half a name can still be told, half a character can't.
                if matches!(text, KeyText::Name(_)) {
                    layout.set_width((area.width() * scale) as i32);
                    layout.set_ellipsize(pango::EllipsizeMode::End);
                }
            }
            let (_, seen) = layout.extents();
            let (width, height) = (seen.width() as f32 / scale, seen.height() as f32 / scale);
            let x = area.x() + (area.width() - width) * at.0;
            let y = area.y() + (area.height() - height) * at.1;
            snapshot.save();
            snapshot.translate(&graphene::Point::new(x.round(), y.round()));
            snapshot.append_layout(&layout, color);
            snapshot.restore();
        }
    }

    /// Whether `shift` is only the capital of `plain`.
    pub fn capital(plain: Option<&KeyText>, shift: Option<&KeyText>) -> bool {
        matches!((plain, shift), (Some(KeyText::Types(plain)), Some(KeyText::Types(shift)))
            if plain != shift && plain.to_uppercase() == *shift)
    }

    /// The outline of a key on `area`, with a part `below` wide in the next row, which is `row`
    /// further down.
    fn outline(area: &graphene::Rect, below: Option<f32>, row: f32, round: f32) -> gsk::Path {
        let path = gsk::PathBuilder::new();
        let Some(below) = below else {
            path.add_rounded_rect(&gsk::RoundedRect::from_rect(*area, round));
            return path.to_path();
        };
        let (left, top) = (area.x(), area.y());
        let (right, step) = (left + area.width(), top + area.height());
        let (inner, bottom) = (right - below, step + row);
        path.move_to(left + round, top);
        path.line_to(right - round, top);
        path.quad_to(right, top, right, top + round);
        path.line_to(right, bottom - round);
        path.quad_to(right, bottom, right - round, bottom);
        path.line_to(inner + round, bottom);
        path.quad_to(inner, bottom, inner, bottom - round);
        path.line_to(inner, step);
        path.line_to(left + round, step);
        path.quad_to(left, step, left, step - round);
        path.line_to(left, top + round);
        path.quad_to(left, top, left + round, top);
        path.close();
        path.to_path()
    }
}

glib::wrapper! {
    /// The picture. In CSS it is `st-key-picture`, with the colors in the boxes `.key`, `.edge`,
    /// `.dim`, `.alt-gr` and `.accent`.
    pub struct KeyPicture(ObjectSubclass<imp::KeyPicture>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for KeyPicture {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl KeyPicture {
    /// A picture of `keys`, `name` for screen readers.
    pub fn new(name: &str, keys: Vec<PictureKey>) -> Self {
        let picture = Self::default();
        picture.show(name, keys);
        picture
    }

    /// Shows `keys` instead, now called `name`.
    pub fn show(&self, name: &str, keys: Vec<PictureKey>) {
        self.update_property(&[gtk::accessible::Property::Label(name)]);
        self.imp().keys.replace(keys);
        self.queue_draw();
    }

    /// What isn't on the keys because no installed font has the characters.
    pub fn missing(&self) -> Vec<String> {
        let keys = self.imp().keys.borrow();
        let texts = keys.iter().flat_map(|key| key.texts.iter().flatten());
        let missing = texts.filter(|text| {
            let layout = self.create_pango_layout(Some(text.text()));
            layout.unknown_glyphs_count() > 0
        });
        missing.map(|text| text.text().to_owned()).collect()
    }

    /// What is on the keys now.
    pub fn keys(&self) -> Vec<PictureKey> {
        self.imp().keys.borrow().clone()
    }
}

/// What a color in the picture means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    /// A character that needs `AltGr`
    AltGr,
    /// An accent for the letter that comes next
    Accent,
}

/// What the colors mean, to put below a picture: each with a `sample` from it in its color and what
/// is `said` of it. In CSS it is `.st-key-legend`, with `.alt-gr` and `.accent`.
pub fn legend(signs: &[(Sign, &str, &str)]) -> gtk::Box {
    let legend = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    legend.add_css_class("st-key-legend");
    for (sign, sample, said) in signs {
        let sample = gtk::Label::new(Some(sample));
        sample.add_css_class(match sign {
            Sign::AltGr => "alt-gr",
            Sign::Accent => "accent",
        });
        // The words are enough where the color can't be seen.
        sample.set_accessible_role(gtk::AccessibleRole::Presentation);
        let said = gtk::Label::builder()
            .label(*said)
            .wrap(true)
            .xalign(0.0)
            .build();
        said.add_css_class("st-dim");
        let both = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        both.append(&sample);
        both.append(&said);
        legend.append(&both);
    }
    legend
}

#[cfg(test)]
mod tests {
    use super::KeyText::{Accent, Types};
    use super::imp::capital;

    #[test]
    fn only_a_capital_is_left_out() {
        let types = |text: &str| Some(Types(text.to_owned()));
        for (plain, shift, expected) in [
            (types("q"), types("Q"), true),
            (types("я"), types("Я"), true),
            (types("2"), types("@"), false),
            (types("ß"), types("?"), false),
            (types("1"), None, false),
            (Some(Accent("^".to_owned())), types("°"), false),
        ] {
            assert_eq!(capital(plain.as_ref(), shift.as_ref()), expected);
        }
    }
}
