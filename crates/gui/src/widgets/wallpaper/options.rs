// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! “Options” of a collection: when its picture changes, and in which order. The interval keeps its
//! place while it doesn't count, so nothing moves.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use sway_things_core::registry::Value;
use sway_things_core::wallpaper::{self, CHANGE, Change, Collection, INTERVAL, ORDER, Order};
use sway_things_ui::{Segments, appear, open_inward};

use super::{Ui, index_of, label, one_line, segments};
use crate::i18n::{msg, tr, trf};
use crate::style;

/// The longest interval, in minutes: 30 days.
const LONGEST: i32 = 30 * 24 * 60;

/// How many minutes the units of an interval have.
const UNITS: [i64; 3] = [1, 60, 24 * 60];

pub(super) struct Options {
    pub(super) button: gtk::MenuButton,
    change: gtk::DropDown,
    /// What `change` offers, by its choice ids: without timers, a picture changes only at login.
    changes: &'static [&'static str],
    interval: gtk::Box,
    field: gtk::SpinButton,
    unit: gtk::DropDown,
    /// How many minutes the unit has that `field` counts.
    counted: Cell<i64>,
    order: Segments,
    /// The collection they are of.
    of: RefCell<String>,
}

/// `control` below its `title`.
fn titled(title: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let name = one_line(style::DIM);
    name.set_text(title);
    control.set_halign(gtk::Align::Start);
    let widget: &gtk::Widget = control.upcast_ref();
    widget.update_relation(&[gtk::accessible::Relation::LabelledBy(&[name.upcast_ref()])]);
    let whole = gtk::Box::new(gtk::Orientation::Vertical, 6);
    whole.append(&name);
    whole.append(control);
    whole
}

impl Options {
    pub(super) fn new(ui: &std::rc::Weak<Ui>) -> Rc<Self> {
        let has_timers = wallpaper::has_timers();
        let (changes, titles): (&[&str], Vec<&str>) = if has_timers {
            (
                &["login", "daily", "interval", "never"],
                vec![
                    tr(msg!("At login")),
                    tr(msg!("Daily")),
                    tr(msg!("After an interval")),
                    tr(msg!("Never")),
                ],
            )
        } else {
            (
                &["login", "never"],
                vec![tr(msg!("At login")), tr(msg!("Never"))],
            )
        };
        let change = crate::widgets::fields::drop_down(&titles);
        let field = gtk::SpinButton::with_range(1.0, f64::from(LONGEST), 1.0);
        field.set_width_chars(5);
        field.update_property(&[gtk::accessible::Property::Label(tr(msg!("Interval")))]);
        let unit = crate::widgets::fields::drop_down(&[
            tr(msg!("minutes")),
            tr(msg!("hours")),
            tr(msg!("days")),
        ]);
        unit.update_property(&[gtk::accessible::Property::Label(tr(msg!("Unit")))]);
        let interval = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        interval.append(&crate::widgets::fields::boxed(&field));
        interval.append(&unit);
        let order = segments(
            tr(msg!("Order")),
            &[tr(msg!("Shuffle")), tr(msg!("In order"))],
        );

        let inside = gtk::Box::new(gtk::Orientation::Vertical, 14);
        inside.add_css_class("st-wallpaper-options");
        inside.append(&titled(tr(msg!("Change picture")), &change));
        if has_timers {
            inside.append(&titled(tr(msg!("Interval")), &interval));
        } else {
            let note = label(style::DIM);
            note.set_text(tr(msg!("Changing it later needs systemd")));
            inside.append(&note);
        }
        inside.append(&titled(tr(msg!("Order")), &order));
        let popover = gtk::Popover::builder()
            .child(&inside)
            .has_arrow(false)
            .build();
        appear(&popover);
        let button = gtk::MenuButton::builder()
            .label(tr(msg!("Options")))
            .always_show_arrow(true)
            .popover(&popover)
            .build();
        open_inward(&button);
        let options = Rc::new(Self {
            button,
            change,
            changes,
            interval,
            field,
            unit,
            counted: Cell::new(1),
            order,
            of: RefCell::default(),
        });
        options.connect(ui);
        options
    }

    fn connect(self: &Rc<Self>, ui: &std::rc::Weak<Ui>) {
        let set = {
            let (ui, options) = (ui.clone(), Rc::downgrade(self));
            move |key: &'static str, value: &dyn Fn(&Self) -> Option<Value>| {
                let (Some(ui), Some(options)) = (ui.upgrade(), options.upgrade()) else {
                    return;
                };
                if let Some(value) = value(&options) {
                    let name = options.of.borrow().clone();
                    ui.set_of(&name, key, value);
                }
            }
        };
        let set = Rc::new(set);
        self.change.connect_selected_notify(glib::clone!(
            #[strong]
            set,
            move |_| set(CHANGE, &|options| {
                let picked = options.changes.get(index_of(options.change.selected()))?;
                Some(Value::Choice((*picked).to_owned()))
            })
        ));
        let interval = {
            let set = Rc::clone(&set);
            move || set(INTERVAL, &|options| Some(Value::Integer(options.minutes())))
        };
        self.field.connect_value_changed(glib::clone!(
            #[strong]
            interval,
            move |_| interval()
        ));
        self.unit.connect_selected_notify(glib::clone!(
            #[weak(rename_to = options)]
            self,
            move |_| {
                options.count_in_unit();
                interval();
            }
        ));
        self.order.connect_picked(move |_, picked| {
            let order = if picked == 0 { "shuffle" } else { "in_order" };
            set(ORDER, &|_| Some(Value::Choice(order.to_owned())));
        });
    }

    /// The interval of the controls, in minutes.
    fn minutes(&self) -> i64 {
        (i64::from(self.field.value_as_int()) * self.counted.get()).min(i64::from(LONGEST))
    }

    /// Has the field count in the unit that is picked, for the same time as before: 30 minutes
    /// must not become 30 hours.
    fn count_in_unit(&self) {
        let unit = *UNITS.get(index_of(self.unit.selected())).unwrap_or(&1);
        let minutes = self.minutes();
        if self.counted.replace(unit) != unit {
            self.show_count(in_unit(minutes, unit));
        }
    }

    fn show_count(&self, count: i64) {
        let count = i32::try_from(count).unwrap_or(1);
        self.field.set_value(f64::from(count));
    }

    /// Shows the settings of `collection`, while [`Ui::syncing`] is set.
    pub(super) fn show(&self, collection: &Collection) {
        self.of.replace(collection.name.clone());
        self.button
            .update_property(&[gtk::accessible::Property::Label(&trf(
                msg!("Options of {name}"),
                &[("name", &collection.name)],
            ))]);
        let change = match collection.change {
            Change::Never => "never",
            Change::Daily if self.changes.contains(&"daily") => "daily",
            Change::Every(_) if self.changes.contains(&"interval") => "interval",
            Change::Login | Change::Daily | Change::Every(_) => "login",
        };
        let position = self.changes.iter().position(|other| *other == change);
        if let Some(position) = position.and_then(|position| u32::try_from(position).ok()) {
            self.change.set_selected(position);
        }
        self.interval.set_sensitive(change == "interval");
        if let Change::Every(period) = collection.change {
            self.show_interval(i64::try_from(period.as_secs() / 60).unwrap_or(i64::from(LONGEST)));
        } else if self.field.value_as_int() == 1 && self.unit.selected() == 0 {
            self.show_interval(30);
        }
        self.order
            .show(Some(usize::from(collection.order != Order::Shuffle)));
    }

    /// Shows `minutes` in the largest unit without a rest. The same time in another unit stays: 60
    /// minutes would become 1 hour under the pointer on the button for more.
    fn show_interval(&self, minutes: i64) {
        if self.minutes() == minutes {
            return;
        }
        let largest = (0u32..3).zip(UNITS).rfind(|(_, unit)| minutes % unit == 0);
        let (index, unit) = largest.unwrap_or((0, 1));
        self.unit.set_selected(index);
        self.counted.set(unit);
        self.show_count(minutes / unit);
    }
}

/// `minutes` as a whole number of a unit of `unit` minutes: the nearest one, and at least one.
fn in_unit(minutes: i64, unit: i64) -> i64 {
    ((minutes + unit / 2) / unit).max(1)
}

#[cfg(test)]
mod tests {
    use super::in_unit;

    #[test]
    fn another_unit_keeps_the_time_as_near_as_it_can() {
        let (hour, day) = (60, 24 * 60);
        assert_eq!(in_unit(30, hour), 1);
        assert_eq!(in_unit(90, hour), 2);
        assert_eq!(in_unit(2 * hour, 1), 120);
        assert_eq!(in_unit(3 * day, hour), 72);
        assert_eq!(in_unit(5, day), 1);
    }
}
