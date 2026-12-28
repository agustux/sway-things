// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a message holds besides a text: several parts one below the other, lines that belong to the
//! text above them, and steps with what marks each.

use gtk::prelude::*;

use crate::sign::{Kind, align, first_label, sign, unknown};

/// `parts` one below the other: texts, commands to copy, [`lines`], [`steps`].
pub fn blocks(parts: &[&gtk::Widget]) -> gtk::Box {
    stacked(parts, "st-blocks")
}

/// `parts` as lines that belong to the text above them, such as what a program does: indented and
/// close.
pub fn lines(parts: &[&gtk::Widget]) -> gtk::Box {
    stacked(parts, "st-sublines")
}

/// `steps`, made by [`step`], one below the other.
pub fn steps(steps: &[gtk::Box]) -> gtk::Box {
    let parts: Vec<&gtk::Widget> = steps.iter().map(Cast::upcast_ref).collect();
    stacked(&parts, "st-steps")
}

fn stacked(parts: &[&gtk::Widget], class: &str) -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    column.add_css_class(class);
    for part in parts {
        column.append(*part);
    }
    column
}

/// What marks a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    /// Its place in the order, from 1.
    Number(usize),
    /// Whether it is done ([`Kind::Success`]) or not ([`Kind::Warning`], [`Kind::Error`]).
    Sign(Kind),
    /// It isn't known yet.
    Unknown,
}

/// A step of [`steps`]: `marker`, then `content` (texts, commands to copy, lines), and `button`, if
/// any, at its end.
pub fn step(marker: Marker, content: &[&gtk::Widget], button: Option<&gtk::Widget>) -> gtk::Box {
    let step = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    step.add_css_class("st-one-step");
    let body = stacked(content, "st-step-body");
    body.set_hexpand(true);
    let mark: gtk::Widget = match marker {
        Marker::Number(number) => {
            let label = gtk::Label::new(Some(&format!("{number}.")));
            label.set_xalign(0.0);
            label.set_valign(gtk::Align::Start);
            label.upcast()
        }
        Marker::Sign(kind) => sign(kind).upcast(),
        Marker::Unknown => unknown().upcast(),
    };
    mark.add_css_class("st-mark");
    let text = first_label(body.upcast_ref());
    if let (Some(sign), Some(text)) = (mark.downcast_ref::<gtk::Image>(), text) {
        align(sign, &text);
    }
    // Both stand in the middle of a higher button together.
    let lead = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    lead.set_valign(gtk::Align::Center);
    lead.append(&mark);
    lead.append(&body);
    step.append(&lead);
    if let Some(button) = button {
        button.set_valign(gtk::Align::Center);
        step.append(button);
    }
    step
}
