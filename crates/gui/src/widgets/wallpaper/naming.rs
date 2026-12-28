// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The name of a new collection: a field with why a name can't be taken, and _Create_.

use std::rc::Rc;

use gtk::prelude::*;

use super::{Ui, label};
use crate::i18n::{msg, tr};
use crate::style;

/// The field, what is wrong with its text, and _Create_, one below the other. The name goes to
/// `then`, once it is free.
pub(super) fn name_form(ui: &Rc<Ui>, then: impl Fn(&Rc<Ui>, String) + 'static) -> gtk::Box {
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some(tr(msg!("Name, for example Nature"))));
    entry.update_property(&[gtk::accessible::Property::Label(tr(msg!(
        "Name of the collection"
    )))]);
    let hint = label(style::DIM);
    let create = gtk::Button::with_label(tr(msg!("Create")));
    create.add_css_class("suggested-action");
    create.set_sensitive(false);
    let form = gtk::Box::new(gtk::Orientation::Vertical, 8);
    form.set_margin_top(6);
    form.set_margin_bottom(6);
    form.set_margin_start(6);
    form.set_margin_end(6);
    form.append(&crate::widgets::fields::framed(&entry));
    form.append(&hint);
    form.append(&create);

    let weak = Rc::downgrade(ui);
    let check = Rc::new(move |entry: &gtk::Entry| -> Option<String> {
        let ui = weak.upgrade()?;
        let name = entry.text().trim().to_owned();
        let free = ui.is_free_name(&name);
        // Nothing is wrong with a name that isn't there yet.
        let problem = free.err().filter(|_| !name.is_empty());
        hint.set_text(problem.unwrap_or_default());
        free.is_ok().then_some(name)
    });
    entry.connect_changed({
        let check = Rc::clone(&check);
        let create = create.clone();
        move |entry| create.set_sensitive(check(entry).is_some())
    });
    let weak = Rc::downgrade(ui);
    let make = Rc::new({
        let entry = entry.downgrade();
        move || {
            let (Some(ui), Some(entry)) = (weak.upgrade(), entry.upgrade()) else {
                return;
            };
            let Some(name) = check(&entry) else { return };
            if let Some(popover) = entry
                .ancestor(gtk::Popover::static_type())
                .and_downcast::<gtk::Popover>()
            {
                popover.popdown();
            }
            entry.set_text("");
            then(&ui, name);
        }
    });
    entry.connect_activate({
        let make = Rc::clone(&make);
        move |_| make()
    });
    create.connect_clicked(move |_| make());
    form
}
