// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a page says about programs that aren't installed, with how to [get](super::install) them. A
//! program is said once. Where every row of a section needs it, a
//! message above the rows does ([`above`]), and the rows are only greyed out. Else the first row
//! that needs it does, and those after it only name it ([`share`]).

use gtk::glib;
use gtk::prelude::*;

use sway_things_core::helpers::{Helper, Lack};

use super::SettingRow;
use crate::i18n::{Msg, msg, trf};
use crate::model::Model;
use crate::widgets::install::{commands, more};
use crate::widgets::message::{self, Kind};
use crate::widgets::text::wrapped;

/// What the message above rows says without a text of its own.
const THESE_NEED: Msg = msg!("These settings need {programs}:");

/// A message that follows the model: what of `lack` is missing now, or hidden.
fn following(model: &Model, text: Msg, lack: impl Fn(&Model) -> Lack + 'static) -> gtk::Box {
    let place = gtk::Box::new(gtk::Orientation::Vertical, 0);
    place.set_margin_bottom(8);
    place.set_visible(false);
    let shown = std::cell::RefCell::new(Lack::default());
    let follow = glib::clone!(
        #[weak]
        place,
        move |model: &Model| {
            let lack = lack(model);
            if *shown.borrow() == lack {
                return;
            }
            while let Some(child) = place.first_child() {
                place.remove(&child);
            }
            place.set_visible(!lack.is_empty());
            if let Some(look) = model.helpers().filter(|_| !lack.is_empty()) {
                let needed = lack.to_install(look.installer);
                let text = wrapped(trf(text, &[("programs", &lack.names().translated())]));
                let mut parts: Vec<gtk::Widget> = vec![text.upcast()];
                parts.extend(commands(&needed, look.installer));
                parts.extend(needed.first().map(|helper| more(helper).upcast()));
                let parts: Vec<&gtk::Widget> = parts.iter().collect();
                place.append(&message::framed(Kind::Info, &message::blocks(&parts), &[]));
            }
            shown.replace(lack);
        }
    );
    follow(model);
    model.connect_changed(follow);
    place
}

/// A message above a part of a page that needs what the setting `key` does.
pub fn for_setting(model: &Model, key: &'static str, text: Option<Msg>) -> gtk::Widget {
    following(model, text.unwrap_or(THESE_NEED), move |model| {
        model.lack_of(key)
    })
    .upcast()
}

/// The programs that all of `lacks` miss, with the others any of them misses; nothing if there is
/// none they have in common.
fn in_common(lacks: &[Lack]) -> Lack {
    let Some((first, others)) = lacks.split_first() else {
        return Lack::default();
    };
    let shared = first
        .all
        .iter()
        .any(|helper| others.iter().all(|lack| lack.all.contains(helper)));
    if others.is_empty() || !shared {
        return Lack::default();
    }
    let mut all: Vec<&'static Helper> = Vec::new();
    for helper in lacks.iter().flat_map(|lack| &lack.all) {
        if !all.contains(helper) {
            all.push(helper);
        }
    }
    Lack {
        all,
        one_of: Vec::new(),
    }
}

/// The message above `rows`, all of a section, for the programs that each of them needs: hidden
/// unless one is missing. While it shows, the rows are only greyed out.
pub fn above(model: &Model, rows: &[SettingRow], text: Option<Msg>) -> gtk::Widget {
    share(model, rows);
    let settings: Vec<_> = rows.iter().filter_map(SettingRow::setting).collect();
    following(model, text.unwrap_or(THESE_NEED), move |model| {
        let lacks: Vec<Lack> = settings.iter().map(|setting| model.lack(setting)).collect();
        in_common(&lacks)
    })
    .upcast()
}

/// Has `rows`, all of a section, say each missing program once.
fn share(model: &Model, rows: &[SettingRow]) {
    let rows: Vec<_> = rows.iter().map(ObjectExt::downgrade).collect();
    let follow = move |model: &Model| {
        let rows: Vec<SettingRow> = rows.iter().filter_map(glib::WeakRef::upgrade).collect();
        let lacks: Vec<Lack> = rows
            .iter()
            .map(|row| row.setting().map(|it| model.lack(it)).unwrap_or_default())
            .collect();
        let above = in_common(&lacks).all;
        let mut said: Vec<Lack> = Vec::new();
        for (row, lack) in rows.iter().zip(lacks) {
            let left = lack.without(&above);
            row.set_lack_said(above.clone(), said.contains(&left));
            if !left.is_empty() {
                said.push(left);
            }
        }
    };
    follow(model);
    model.connect_changed(follow);
}

#[cfg(test)]
mod tests {
    use sway_things_core::helpers;

    use super::*;

    fn lack(names: &[&str]) -> Lack {
        Lack {
            all: names
                .iter()
                .filter_map(|name| helpers::of_program(name))
                .collect(),
            one_of: Vec::new(),
        }
    }

    #[test]
    fn a_program_every_row_needs_is_said_above_them() {
        let idle = in_common(&[lack(&["swayidle"]), lack(&["swayidle", "swaylock"])]);
        assert_eq!(idle.names().english(), "swayidle and swaylock");
        // Installed since, only some rows lack something.
        assert!(in_common(&[lack(&[]), lack(&["swaylock"])]).is_empty());
        assert!(in_common(&[lack(&["wpctl"]), lack(&["swayosd-client"])]).is_empty());
        // A single row says it itself.
        assert!(in_common(&[lack(&["swaylock"])]).is_empty());
        assert!(in_common(&[]).is_empty());
    }
}
