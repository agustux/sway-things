// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Adding a VPN on the Network page: the choice of its type, and the file to import.

use std::path::PathBuf;

use gtk::gio;
use gtk::prelude::*;

use super::dialogs::Dialog;
use crate::i18n::{msg, tr};
use crate::style;

/// The kinds of VPN the page can add.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A WireGuard connection, typed in.
    WireGuard,
    /// A WireGuard connection from a `.conf` file.
    ImportWireGuard,
}

/// Asks which kind of VPN to add; `done` gets it, or `None`.
pub fn choose_kind(
    parent: Option<&gtk::Window>,
    done: impl FnOnce(Option<Kind>) + 'static,
) -> Dialog<Kind> {
    let (dialog, content) = Dialog::new(parent, tr(msg!("Add VPN")), done);
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let kinds = [
        (
            Kind::WireGuard,
            tr(msg!("WireGuard")),
            tr(msg!("Fill in the keys and addresses")),
        ),
        (
            Kind::ImportWireGuard,
            tr(msg!("Import WireGuard File…")),
            tr(msg!("A .conf file from whoever runs the server")),
        ),
    ];
    for (_, title, subtitle) in kinds {
        let title = gtk::Label::new(Some(title));
        title.set_xalign(0.0);
        let subtitle = gtk::Label::new(Some(subtitle));
        subtitle.set_xalign(0.0);
        subtitle.add_css_class(style::DIM);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
        text.set_hexpand(true);
        text.append(&title);
        text.append(&subtitle);
        let arrow = gtk::Image::from_icon_name("go-next-symbolic");
        arrow.set_accessible_role(gtk::AccessibleRole::Presentation);
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        line.set_margin_top(10);
        line.set_margin_bottom(10);
        line.set_margin_start(12);
        line.set_margin_end(12);
        line.append(&text);
        line.append(&arrow);
        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&line));
        row.update_property(&[gtk::accessible::Property::Label(&title.text())]);
        list.append(&row);
    }
    let answer = dialog.clone();
    list.connect_row_activated(move |_, row| {
        let kind = usize::try_from(row.index())
            .ok()
            .and_then(|index| kinds.get(index))
            .map(|(kind, _, _)| *kind);
        answer.finish(kind);
    });
    content.append(&list);
    dialog.buttons(&content, None);
    dialog.window().present();
    if let Some(first) = list.row_at_index(0) {
        first.grab_focus();
    }
    dialog
}

/// Asks for a `.conf` file; `done` gets its path.
pub fn choose_file(parent: Option<&gtk::Window>, done: impl FnOnce(PathBuf) + 'static) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(tr(msg!("WireGuard files"))));
    filter.add_suffix("conf");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let chooser = gtk::FileDialog::builder()
        .title(tr(msg!("Import WireGuard File")))
        .modal(true)
        .filters(&filters)
        .accept_label(tr(msg!("Import")))
        .build();
    chooser.open(parent, gio::Cancellable::NONE, move |result| {
        if let Some(path) = result.ok().and_then(|file| file.path()) {
            done(path);
        }
    });
}
