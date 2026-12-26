// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is dragged within the app, such as an item of the bar. It has a type of its own: a text
//! would land in every text field, also those of other apps.

use gtk::glib;

/// What names the thing that is dragged, for the page it is on.
#[derive(Debug, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "StDragged")]
pub struct Dragged(pub String);
