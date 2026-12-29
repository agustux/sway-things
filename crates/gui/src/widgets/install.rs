// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! How to get a program that isn't installed: what installs it, to copy, and the link to its row on
//! the Helper Programs page. Rows and messages show these parts.

use gtk::prelude::*;

use sway_things_core::helpers::{self, Helper};
use sway_things_core::packages::{Installer, Package};
use sway_things_core::registry::Page;
use sway_things_ui::linked;
use sway_things_ui::linked::Part;

use crate::i18n::{msg, tr, trf};
use crate::style;
use crate::widgets::CopyBlock;
use crate::widgets::text::dim;

/// The window's action that opens Helper Programs at the row of a program; its parameter is the
/// program's name.
pub const SHOW_HELPER: &str = "show-helper";

/// Opens Helper Programs in the window of `label` at the row of the program `name`.
fn show_helper(label: &gtk::Label, name: &str) {
    #[allow(
        clippy::let_underscore_must_use,
        reason = "only a label that isn't in a window has nobody to ask, and then nothing is shown"
    )]
    let _ = label.activate_action(&format!("win.{SHOW_HELPER}"), Some(&name.to_variant()));
}

/// What installs `needed`, to copy: the command, or on NixOS the line. What has no package here is
/// only said.
pub fn commands(needed: &[&'static Helper], installer: Installer) -> Vec<gtk::Widget> {
    let (here, others): (Vec<&Helper>, Vec<&Helper>) = needed
        .iter()
        .copied()
        .partition(|helper| installer.install(&[helper.package]).snippet().is_some());
    let mut parts: Vec<gtk::Widget> = Vec::new();
    let packages: Vec<&Package> = here.iter().map(|helper| helper.package).collect();
    let install = installer.install(&packages);
    if let Some(snippet) = install.snippet() {
        if let Some(note) = install.note() {
            parts.push(dim(note.rich()).upcast());
        }
        parts.push(CopyBlock::of(snippet).widget().clone().upcast());
    }
    for helper in others {
        let text = if installer.manager.is_some() {
            msg!("{program} isn't in the repositories of your distribution")
        } else {
            msg!("Install {program} with your package manager")
        };
        parts.push(dim(trf(text, &[("program", &helper.name)])).upcast());
    }
    parts
}

/// What installs the program `name` of the catalog here, to copy, for a part of a page that isn't
/// the row of a setting.
pub fn parts(name: &str) -> Vec<gtk::Widget> {
    helpers::of_program(name)
        .map(|helper| commands(&[helper], Installer::detect()))
        .unwrap_or_default()
}

/// A link to the row of `helper` on the Helper Programs page.
pub fn link(helper: &'static Helper) -> gtk::Label {
    let label = linked(
        &[Part::Link(tr(Page::HelperPrograms.title()), helper.name)],
        show_helper,
    );
    label.add_css_class(style::DIM);
    label
}

/// The sentence with the link to the row of `helper`, below what installs it.
pub fn more(helper: &'static Helper) -> gtk::Label {
    // TRANSLATORS: {page} is the name of the page Helper Programs, and a link to it.
    let text = tr(msg!("More about it on {page}"));
    let (before, after) = text.split_once("{page}").unwrap_or((text, ""));
    let label = linked(
        &[
            Part::Text(before),
            Part::Link(tr(Page::HelperPrograms.title()), helper.name),
            Part::Text(after),
        ],
        show_helper,
    );
    label.add_css_class(style::DIM);
    label
}

/// The link of [`more`] for `packages`, if one is a helper of the catalog.
pub fn more_about(packages: &[&Package]) -> Option<gtk::Label> {
    helpers::all()
        .find(|helper| packages.contains(&helper.package))
        .map(more)
}
