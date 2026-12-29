// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is on the keys of a keyboard with a layout: which keys it has, where they are, and what
//! each types alone, with Shift, with `AltGr` and with both.
//!
//! libxkbcommon compiles the keymap, as it does for sway, so the picture is what sway makes of the
//! same names. A keymap doesn't say where its keys are, so the [`Form`] of the keyboard is one of
//! four common ones, told from the model and the layout.

use xkbcommon::xkb::{self, Keycode, Keysym, keysyms};

/// How many quarters of a normal key's width a keyboard is wide.
pub const WIDTH: u16 = 60;

/// What the keymap is made of, as sway's `xkb_model`, `xkb_layout`, `xkb_variant` and
/// `xkb_options` take it. Empty means the default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Names {
    /// The keyboard model: `pc105`
    pub model: String,
    /// One layout: `de`
    pub layout: String,
    /// Its variant: `nodeadkeys`
    pub variant: String,
    /// The options: `ctrl:nocaps`
    pub options: Vec<String>,
}

/// Which keys a keyboard has and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// 104 keys, a wide Enter in one row: the United States and much of Asia
    Ansi,
    /// 105 keys, an Enter over two rows and a key beside the left Shift: Europe
    Iso,
    /// Like [`Form::Iso`] with a key beside the right Shift: Brazil
    Abnt,
    /// 109 keys, with those that switch between the scripts: Japan
    Jis,
}

/// What a key does with some of Shift and `AltGr` held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Legend {
    /// It types this.
    Text(String),
    /// It waits for a letter to put this accent on (a dead key).
    Dead(String),
    /// Something else, by the name of its keysym: `Shift_L`, `ISO_Level3_Shift`.
    Function(String),
}

/// A key of the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// Its name in the keymap: `AD01`.
    pub name: &'static str,
    /// Its row, from the top.
    pub row: u8,
    /// Where it starts, in quarters of a normal key.
    pub x: u16,
    /// How wide it is, in quarters of a normal key.
    pub width: u16,
    /// How wide its part in the row below is, which ends where the key does; `None` for a key in
    /// one row.
    pub below: Option<u16>,
    /// What it does alone.
    pub plain: Option<Legend>,
    /// What it does with Shift, if that is something else.
    pub shift: Option<Legend>,
    /// What it does with `AltGr`, if the layout has an `AltGr` and it is something else.
    pub alt_gr: Option<Legend>,
    /// What it does with Shift and `AltGr`, if that is something else than with `AltGr`.
    pub shift_alt_gr: Option<Legend>,
}

/// The keys of a keyboard with a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// The keyboard drawn.
    pub form: Form,
    /// Its keys, row by row, from the left.
    pub keys: Vec<Key>,
}

/// A place for a key: its name, its width and the width of its part in the row below.
type Place = (&'static str, u16, Option<u16>);

const fn one(name: &'static str) -> Place {
    (name, 4, None)
}

const fn wide(name: &'static str, width: u16) -> Place {
    (name, width, None)
}

impl Form {
    /// The form of the keyboard `model`, else the one usual where `layout` is used.
    pub fn of(model: &str, layout: &str) -> Self {
        match model {
            "pc101" | "pc104" | "pc104alt" => return Self::Ansi,
            "pc102" | "pc105" => return Self::Iso,
            "abnt2" => return Self::Abnt,
            "jp106" => return Self::Jis,
            _ => {}
        }
        match layout {
            "us" | "cn" | "tw" | "kr" | "th" | "vn" | "in" | "id" | "my" | "ph" | "au" | "nz" => {
                Self::Ansi
            }
            "br" => Self::Abnt,
            "jp" => Self::Jis,
            _ => Self::Iso,
        }
    }

    /// Its rows from the top, each from the left.
    fn rows(self) -> [Vec<Place>; 5] {
        const NUMBERS: [&str; 13] = [
            "TLDE", "AE01", "AE02", "AE03", "AE04", "AE05", "AE06", "AE07", "AE08", "AE09", "AE10",
            "AE11", "AE12",
        ];
        const UPPER: [&str; 12] = [
            "AD01", "AD02", "AD03", "AD04", "AD05", "AD06", "AD07", "AD08", "AD09", "AD10", "AD11",
            "AD12",
        ];
        const HOME: [&str; 11] = [
            "AC01", "AC02", "AC03", "AC04", "AC05", "AC06", "AC07", "AC08", "AC09", "AC10", "AC11",
        ];
        const LOWER: [&str; 10] = [
            "AB01", "AB02", "AB03", "AB04", "AB05", "AB06", "AB07", "AB08", "AB09", "AB10",
        ];
        let row = |start: &[Place], keys: &[&'static str], end: &[Place]| -> Vec<Place> {
            start
                .iter()
                .copied()
                .chain(keys.iter().copied().map(one))
                .chain(end.iter().copied())
                .collect()
        };
        let numbers = match self {
            Self::Jis => row(&[], &NUMBERS, &[one("AE13"), one("BKSP")]),
            _ => row(&[], &NUMBERS, &[wide("BKSP", 8)]),
        };
        let upper_end = match self {
            Self::Ansi => wide("BKSL", 6),
            _ => ("RTRN", 6, Some(5)),
        };
        let home_end = match self {
            Self::Ansi => wide("RTRN", 9),
            _ => one("BKSL"),
        };
        let lower = match self {
            Self::Ansi => row(&[wide("LFSH", 9)], &LOWER, &[wide("RTSH", 11)]),
            Self::Iso => row(&[wide("LFSH", 5), one("LSGT")], &LOWER, &[wide("RTSH", 11)]),
            Self::Abnt => row(
                &[wide("LFSH", 5), one("LSGT")],
                &LOWER,
                &[one("AB11"), wide("RTSH", 7)],
            ),
            Self::Jis => row(&[wide("LFSH", 9)], &LOWER, &[one("AB11"), wide("RTSH", 7)]),
        };
        let left = [wide("LCTL", 5), wide("LWIN", 5), wide("LALT", 5)];
        let bottom = match self {
            Self::Jis => row(
                &left,
                &[],
                &[
                    one("MUHE"),
                    wide("SPCE", 17),
                    one("HENK"),
                    one("HKTG"),
                    wide("RALT", 5),
                    wide("COMP", 5),
                    wide("RCTL", 6),
                ],
            ),
            _ => row(
                &left,
                &[],
                &[
                    wide("SPCE", 25),
                    wide("RALT", 5),
                    wide("RWIN", 5),
                    wide("COMP", 5),
                    wide("RCTL", 5),
                ],
            ),
        };
        [
            numbers,
            row(&[wide("TAB", 6)], &UPPER, &[upper_end]),
            row(&[wide("CAPS", 7)], &HOME, &[home_end]),
            lower,
            bottom,
        ]
    }
}

impl Picture {
    /// The keys of a keyboard set up with `names`; `None` if there is no such keymap.
    /// Reads the XKB files and compiles the keymap, which takes a few milliseconds, so not on the
    /// main loop.
    pub fn read(names: &Names) -> Option<Self> {
        let options = names.options.join(",");
        // The binding panics over a NUL. A comma would make several layouts of one.
        if [&names.model, &names.layout, &names.variant, &options]
            .iter()
            .any(|name| name.contains('\0'))
            || names.layout.contains(',')
            || names.variant.contains(',')
        {
            return None;
        }
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        let keymap = xkb::Keymap::new_from_names(
            &context,
            super::RULES,
            &names.model,
            &names.layout,
            &names.variant,
            Some(options),
            xkb::KEYMAP_COMPILE_NO_FLAGS,
        )?;
        let form = Form::of(&names.model, &names.layout);
        let reader = Reader::new(&keymap);
        let mut keys = Vec::new();
        for (row, places) in (0..).zip(form.rows()) {
            let mut x = 0;
            for (name, width, below) in places {
                if let Some(code) = keymap.key_by_name(name) {
                    keys.push(reader.key(code, name, row, x, width, below));
                }
                x += width;
            }
        }
        Some(Self { form, keys })
    }

    /// Its key `name`.
    pub fn key(&self, name: &str) -> Option<&Key> {
        self.keys.iter().find(|key| key.name == name)
    }
}

/// Reads what the keys of a keymap do.
struct Reader {
    plain: xkb::State,
    shift: xkb::State,
    /// With `AltGr`, and with Shift and `AltGr`; `None` without a key that is `AltGr`.
    alt_gr: Option<(xkb::State, xkb::State)>,
}

impl Reader {
    fn new(keymap: &xkb::Keymap) -> Self {
        let with = |modifiers: &[&str]| {
            let mask = modifiers
                .iter()
                .map(|name| keymap.mod_get_index(*name))
                .filter(|index| *index != xkb::MOD_INVALID)
                .fold(0, |mask, index| mask | (1 << index));
            let mut state = xkb::State::new(keymap);
            state.update_mask(mask, 0, 0, 0, 0, 0);
            state
        };
        let plain = with(&[]);
        let mut has_alt_gr = false;
        keymap.key_for_each(|_, code| {
            has_alt_gr |=
                plain.key_get_one_sym(code) == Keysym::from(keysyms::KEY_ISO_Level3_Shift);
        });
        // xkeyboard-config has AltGr (`LevelThree`) on Mod5.
        let alt_gr = has_alt_gr.then(|| (with(&["Mod5"]), with(&["Shift", "Mod5"])));
        Self {
            plain,
            shift: with(&["Shift"]),
            alt_gr,
        }
    }

    fn key(
        &self,
        code: Keycode,
        name: &'static str,
        row: u8,
        x: u16,
        width: u16,
        below: Option<u16>,
    ) -> Key {
        let plain = legend(self.plain.key_get_syms(code));
        let shift =
            legend(self.shift.key_get_syms(code)).filter(|shift| Some(shift) != plain.as_ref());
        let (alt_gr, shift_alt_gr) = match &self.alt_gr {
            Some((alt_gr, both)) => {
                let alone = legend(alt_gr.key_get_syms(code));
                let both = legend(both.key_get_syms(code))
                    .filter(|both| Some(both) != alone.as_ref())
                    // A key that knows no AltGr does the same as without.
                    .filter(|both| Some(both) != shift.as_ref());
                (alone.filter(|alone| Some(alone) != plain.as_ref()), both)
            }
            None => (None, None),
        };
        Key {
            name,
            row,
            x,
            width,
            below,
            plain,
            shift,
            alt_gr,
            shift_alt_gr,
        }
    }
}

/// What `syms`, the keysyms of a key at a level, do together.
fn legend(syms: &[Keysym]) -> Option<Legend> {
    let text: String = syms
        .iter()
        .map(|sym| xkb::keysym_to_utf8(*sym))
        .collect::<String>()
        .replace('\0', "");
    if !text.is_empty() && !text.chars().any(char::is_control) {
        return Some(Legend::Text(text));
    }
    let name = xkb::keysym_get_name(*syms.first()?);
    match name.as_str() {
        "NoSymbol" | "VoidSymbol" => None,
        // A control character, which has no name.
        name if name.starts_with("0x") => None,
        _ => Some(match dead(&name) {
            Some(accent) => Legend::Dead(accent.to_owned()),
            None => Legend::Function(name),
        }),
    }
}

/// The accent of the dead key `name`, on its own where Unicode has it so, else on a dotted
/// circle; `None` for other keys and accents that have no sign.
fn dead(name: &str) -> Option<&str> {
    Some(match name.strip_prefix("dead_")? {
        "grave" => "`",
        "acute" => "´",
        "circumflex" => "^",
        "tilde" => "~",
        "macron" => "¯",
        "breve" => "˘",
        "abovedot" => "˙",
        "diaeresis" => "¨",
        "abovering" => "˚",
        "doubleacute" => "˝",
        "caron" => "ˇ",
        "cedilla" => "¸",
        "ogonek" => "˛",
        "iota" => "ͺ",
        "currency" => "¤",
        "greek" => "µ",
        "belowdot" => "◌\u{323}",
        "hook" => "◌\u{309}",
        "horn" => "◌\u{31b}",
        "stroke" => "◌\u{335}",
        "abovecomma" => "◌\u{313}",
        "abovereversedcomma" => "◌\u{314}",
        "doublegrave" => "◌\u{30f}",
        "belowring" => "◌\u{325}",
        "belowmacron" => "◌\u{331}",
        "belowcircumflex" => "◌\u{32d}",
        "belowtilde" => "◌\u{330}",
        "belowbreve" => "◌\u{32e}",
        "belowdiaeresis" => "◌\u{324}",
        "invertedbreve" => "◌\u{311}",
        "belowcomma" => "◌\u{326}",
        "hamza" => "◌\u{654}",
        "schwa" => "ə",
        "SCHWA" | "capital_schwa" => "Ə",
        // The vowels of a few layouts, `dead_a`
        letter if letter.len() == 1 => letter,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(layout: &str, variant: &str) -> Picture {
        Picture::read(&Names {
            layout: layout.to_owned(),
            variant: variant.to_owned(),
            ..Names::default()
        })
        .unwrap()
    }

    /// What key `name` does alone, with Shift, with `AltGr` and with both, an accent as `dead X`,
    /// nothing as an empty text.
    fn on(picture: &Picture, name: &str) -> [String; 4] {
        let key = picture.key(name).unwrap();
        [&key.plain, &key.shift, &key.alt_gr, &key.shift_alt_gr].map(|legend| match legend {
            Some(Legend::Text(text)) => text.clone(),
            Some(Legend::Dead(accent)) => format!("dead {accent}"),
            Some(Legend::Function(name)) => name.clone(),
            None => String::new(),
        })
    }

    #[test]
    fn the_us_layout_has_no_alt_gr() {
        let us = picture("us", "");
        assert_eq!(us.form, Form::Ansi);
        assert_eq!(on(&us, "AD01"), ["q", "Q", "", ""]);
        assert_eq!(on(&us, "AE02"), ["2", "@", "", ""]);
        assert_eq!(on(&us, "RALT")[0], "Alt_R");
        assert!(us.keys.iter().all(|key| key.alt_gr.is_none()));
        assert!(us.key("LSGT").is_none());
    }

    #[test]
    fn a_variant_tells_its_dead_keys() {
        let intl = picture("us", "altgr-intl");
        assert_eq!(on(&intl, "TLDE"), ["`", "~", "dead `", "dead ~"]);
        assert_eq!(on(&intl, "AD03"), ["e", "E", "é", "É"]);
        assert_eq!(on(&intl, "RALT")[0], "ISO_Level3_Shift");
    }

    #[test]
    fn german_with_and_without_dead_keys() {
        let de = picture("de", "");
        assert_eq!(de.form, Form::Iso);
        assert_eq!(on(&de, "AD06")[..2], ["z", "Z"]);
        assert_eq!(on(&de, "AD03")[2], "€");
        assert_eq!(on(&de, "AD01")[..3], ["q", "Q", "@"]);
        assert_eq!(on(&de, "LSGT")[..3], ["<", ">", "|"]);
        assert_eq!(on(&de, "AE12")[..2], ["dead ´", "dead `"]);
        assert_eq!(on(&picture("de", "nodeadkeys"), "AE12")[..2], ["´", "`"]);
    }

    #[test]
    fn french_types_digits_with_shift() {
        let fr = picture("fr", "");
        assert_eq!(on(&fr, "AD01")[..2], ["a", "A"]);
        assert_eq!(on(&fr, "AE02")[..2], ["é", "2"]);
        assert_eq!(on(&fr, "AD11")[..2], ["dead ^", "dead ¨"]);
    }

    #[test]
    fn the_options_and_the_model_count() {
        let names = Names {
            model: "pc104".to_owned(),
            layout: "de".to_owned(),
            options: vec!["ctrl:nocaps".to_owned()],
            ..Names::default()
        };
        let picture = Picture::read(&names).unwrap();
        assert_eq!(picture.form, Form::Ansi);
        assert_eq!(on(&picture, "CAPS")[0], "Control_L");
    }

    #[test]
    fn an_unknown_or_broken_name_has_no_picture() {
        for (layout, variant) in [
            ("no-such-layout", ""),
            ("de", "no-such-variant"),
            ("de,us", ""),
            ("de", "nodeadkeys,"),
            ("d\0e", ""),
        ] {
            let names = Names {
                layout: layout.to_owned(),
                variant: variant.to_owned(),
                ..Names::default()
            };
            assert_eq!(Picture::read(&names), None, "{layout:?} {variant:?}");
        }
    }

    #[test]
    fn every_form_fills_its_rows_without_overlap() {
        for form in [Form::Ansi, Form::Iso, Form::Abnt, Form::Jis] {
            let mut from_above = 0;
            for row in form.rows() {
                let width: u16 = row.iter().map(|(_, width, _)| width).sum();
                assert_eq!(width + from_above, WIDTH, "{form:?} {row:?}");
                from_above = row.iter().filter_map(|(_, _, below)| *below).sum();
            }
            assert_eq!(from_above, 0);
        }
    }

    #[test]
    fn every_key_of_a_form_is_in_the_keymap() {
        for (layout, form) in [
            ("us", Form::Ansi),
            ("de", Form::Iso),
            ("br", Form::Abnt),
            ("jp", Form::Jis),
        ] {
            let picture = picture(layout, "");
            assert_eq!(picture.form, form);
            let places: usize = form.rows().iter().map(Vec::len).sum();
            assert_eq!(picture.keys.len(), places, "{layout}");
        }
    }
}
