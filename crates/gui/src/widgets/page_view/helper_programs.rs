// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Helper Programs page: every program Sway Things works with ([`helpers::ENTRIES`]), in a
//! section for each group of the sidebar. A row says what the program is for, links to the pages
//! that use it, and shows the command that installs a missing one to copy; Sway Things never runs
//! it. Where one of several programs is enough, they share a row. What is installed is looked up
//! each time the page shows.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};
use sway_things_core::helpers::{self, Entry, Helper, Job, Kind, Look};
use sway_things_core::registry::{Group, Page, Registry};
use sway_things_ui::linked::Part;
use sway_things_ui::{Folding, Row, linked};

use super::{PageView, Section};
use crate::i18n::{msg, tr, trf};
use crate::model::Model;
use crate::style;
use crate::widgets::install;
use crate::widgets::list::{list_row, section_list};
use crate::widgets::text::dim;

/// Between a row's texts and the commands below them.
const SPACING: i32 = 8;

impl PageView {
    /// The Helper Programs page.
    pub fn helper_programs(model: &Model) -> Self {
        let page = Page::HelperPrograms;
        let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let mut sections = Vec::new();
        let mut lists = Vec::new();
        for group in Group::ALL {
            let entries: Vec<&'static Entry> = helpers::ENTRIES
                .iter()
                .filter(|entry| entry.pages().first().map(|page| page.group()) == Some(group))
                .collect();
            if entries.is_empty() {
                continue;
            }
            let title = group.title();
            let first = sections.is_empty();
            let section = Section::new(model, page, title.msgid(), tr(title), first);
            let list = section_list(tr(title));
            section.body.append(&list);
            body.append(&section.folding);
            sections.push(section);
            lists.push((list, entries));
        }
        let shown = Rc::new(RefCell::new(None::<Look>));
        let rows: Rows = Rows::default();
        let view = Self::new(tr(page.title()), tr(page.description()), &body);
        // The program a link leads to while the rows aren't there yet.
        let wanted = Rc::new(RefCell::new(None::<String>));
        view.set_finder({
            let (rows, wanted) = (Rc::clone(&rows), Rc::clone(&wanted));
            move |name| {
                let row = find(&rows.borrow(), name);
                wanted.replace(row.is_none().then(|| name.to_owned()));
                row
            }
        });
        let weak = view.downgrade();
        let model = model.downgrade();
        body.connect_map(move |_| {
            let Some(path) = model.upgrade().map(|model| model.search_path()) else {
                return;
            };
            let (lists, shown) = (lists.clone(), Rc::clone(&shown));
            let (rows, wanted, weak) = (Rc::clone(&rows), Rc::clone(&wanted), weak.clone());
            glib::spawn_future_local(async move {
                let look = gio::spawn_blocking(move || Look::read(path.as_deref()));
                let Ok(look) = look.await else { return };
                // Unchanged, the rows stay, with what is unfolded in them.
                if shown.borrow().as_ref() == Some(&look) {
                    return;
                }
                rows.borrow_mut().clear();
                for (list, entries) in &lists {
                    list.remove_all();
                    for entry in entries {
                        let row = list_row(&entry_row(entry, &look));
                        list.append(&row);
                        rows.borrow_mut().push((*entry, row));
                    }
                }
                shown.replace(Some(look));
                let name = wanted.take();
                if let (Some(view), Some(name)) = (weak.upgrade(), name) {
                    view.point_to_part(&name);
                }
            });
        });
        view.imp().sections.replace(sections);
        view
    }
}

/// The rows of the page with what they are of.
type Rows = Rc<RefCell<Vec<(&'static Entry, gtk::ListBoxRow)>>>;

/// The row of `rows` that the program `name` is in.
fn find(rows: &[(&'static Entry, gtk::ListBoxRow)], name: &str) -> Option<gtk::Widget> {
    rows.iter()
        .find(|(entry, _)| entry.helpers().iter().any(|helper| helper.name == name))
        .map(|(_, row)| row.clone().upcast())
}

/// The row of `entry`.
fn entry_row(entry: &'static Entry, look: &Look) -> gtk::Box {
    match entry {
        Entry::One(helper) => helper_row(helper, look),
        Entry::OneOf(job) => job_row(job, look),
    }
}

/// The row of a program that nothing else stands in for.
fn helper_row(helper: &'static Helper, look: &Look) -> gtk::Box {
    let whole = row(helper.name, helper, look.has(helper).then(installed));
    if !look.has(helper) {
        add_install(&whole, helper, look);
    }
    whole
}

/// The row of a job that one of several programs is enough for: which of them is installed, with
/// the others folded away, or what installs each of them.
fn job_row(job: &'static Job, look: &Look) -> gtk::Box {
    let (there, mut others): (Vec<&'static Helper>, Vec<&'static Helper>) =
        job.helpers.iter().partition(|helper| look.has(helper));
    // What can be installed here comes first.
    others.sort_by_key(|helper| {
        look.installer
            .install(&[helper.package])
            .snippet()
            .is_none()
    });
    let names = |helpers: &[&Helper]| -> Vec<&'static str> {
        helpers.iter().map(|helper| helper.name).collect()
    };
    let status = (!there.is_empty()).then(|| {
        trf(
            msg!("{programs} installed"),
            &[("programs", &names(&there).join(", "))],
        )
    });
    let missing = status.is_none();
    let Some(first) = job.helpers.first() else {
        return gtk::Box::default();
    };
    let whole = row(tr(job.title), first, status);
    if missing {
        whole.append(&dim(tr(msg!("One of these is enough"))));
        for helper in others {
            add_install(&whole, helper, look);
        }
    } else if !others.is_empty() {
        let inside = gtk::Box::new(gtk::Orientation::Vertical, SPACING);
        for helper in &others {
            add_install(&inside, helper, look);
        }
        let title = trf(
            msg!("Also works with {programs}"),
            &[("programs", &any_of(&names(&others)))],
        );
        whole.append(&Folding::new(&title, &inside));
    }
    whole
}

/// The status of a program that is installed.
fn installed() -> String {
    tr(msg!("Installed")).to_owned()
}

/// A row titled `title` for what `helper` does, with `status` at its end, or that it isn't
/// installed. The box takes what stands below it.
fn row(title: &str, helper: &Helper, status: Option<String>) -> gtk::Box {
    let row = Row::new(title);
    row.add_line(&purpose(helper));
    if let Kind::Started(key) = helper.kind
        && let Some(line) = started(key)
    {
        row.add_line(&line);
    }
    let label = gtk::Label::new(None);
    label.add_css_class(if status.is_some() {
        style::DIM
    } else {
        "st-not-installed"
    });
    label.set_label(&status.unwrap_or_else(|| tr(msg!("Not installed")).to_owned()));
    row.controls().append(&label);
    let whole = gtk::Box::new(gtk::Orientation::Vertical, SPACING);
    whole.append(&row);
    whole
}

/// What `helper` is for, then the pages that use it as links.
fn purpose(helper: &Helper) -> gtk::Label {
    let mut parts = vec![Part::Text(tr(helper.purpose)), Part::Text(" · ")];
    for (index, page) in helper.pages.iter().enumerate() {
        if index > 0 {
            parts.push(Part::Text(", "));
        }
        parts.push(Part::Link(tr(page.title()), page.id()));
    }
    links(&parts)
}

/// That Sway Things starts the program while the setting `key` is on, with a link to it.
fn started(key: &str) -> Option<gtk::Label> {
    let setting = Registry::builtin().get(key)?;
    // TRANSLATORS: {setting} is the title of a switch, and a link to it.
    let text = tr(msg!("Started by Sway Things while “{setting}” is on"));
    let (before, after) = text.split_once("{setting}")?;
    Some(links(&[
        Part::Text(before),
        Part::Link(tr(setting.title()), key),
        Part::Text(after),
    ]))
}

/// A line of `parts` whose links open a page or a setting.
fn links(parts: &[Part<'_>]) -> gtk::Label {
    let label = linked(parts, |label, target| {
        crate::widgets::open_link(label, target);
    });
    label.add_css_class(style::DIM);
    label
}

/// Adds what installs `helper` to `below`: the command, or on NixOS the line, to copy. Without a
/// package it only says so.
fn add_install(below: &gtk::Box, helper: &'static Helper, look: &Look) {
    for part in install::commands(&[helper], look.installer) {
        below.append(&part);
    }
}

/// `names` as a list to pick from: “mako or dunst”, “wofi, rofi or tofi”.
fn any_of(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [name] => (*name).to_owned(),
        [names @ .., last] => trf(
            // TRANSLATORS: Names of programs of which one is enough: “wofi, rofi or tofi”.
            msg!("{names} or {last}"),
            &[("names", &names.join(", ")), ("last", last)],
        ),
    }
}
