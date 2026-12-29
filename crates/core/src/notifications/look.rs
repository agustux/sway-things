// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What swaync's panel looks like with the stored settings, for a picture of it. The colors are
//! those of the style: swaync's own, as swaync 0.12.6 ships it, or the frosted one, with the ones
//! chosen on the Notifications page on top.

use serde_json::Map;

use super::{Stored, swaync};
use crate::command::Color;
use crate::registry::Value;
use crate::registry::notifications::{WIDGETS, swaync as keys};

/// The widget of the panel with the buttons.
pub const GRID: &str = "buttons-grid";

/// The side of the display the panel is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// At the left
    Left,
    /// In the middle, from above
    Top,
    /// In the middle, from below
    Bottom,
    /// At the right
    Right,
}

/// What the panel looks like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    /// Where it is.
    pub side: Side,
    /// Whether it slides in and out.
    pub slides: bool,
    /// How wide it is, in pixels.
    pub width: u32,
    /// The widgets on it that Sway Things knows, from the top, as in the registry.
    pub widgets: Vec<String>,
    /// The buttons that always show, by preset.
    pub first: Vec<String>,
    /// Those that fold out.
    pub more: Vec<String>,
    /// Behind everything. swaync's is translucent, which the picture isn't.
    pub background: Color,
    /// The text.
    pub text: Color,
    /// Behind a button that is on.
    pub highlight: Color,
    /// How round its corners are, in pixels.
    pub corners: u32,
}

impl Look {
    /// The look with the values in `stored`.
    pub fn of(stored: &Stored<'_>) -> Self {
        let config = swaync::config(*stored, Map::new(), swaync::Gtk::Four);
        let names = |key: &str| match stored.effective(key) {
            Some(Value::List(names)) => names,
            _ => Vec::new(),
        };
        let widgets = names(keys::WIDGETS).into_iter().filter_map(|widget| {
            // `title#mine` is a title too.
            let kind = widget
                .split_once('#')
                .map_or(widget.as_str(), |(kind, _)| kind);
            WIDGETS.contains(&kind).then(|| kind.to_owned())
        });
        let width = match stored.effective(keys::PANEL_WIDTH) {
            Some(Value::Integer(width)) => u32::try_from(width).unwrap_or_default(),
            _ => 0,
        };
        let (background, text, highlight, corners) = if stored.text(keys::STYLE) == Some("frosted")
        {
            (
                Color::rgb(32, 32, 36),
                Color::rgb(244, 244, 245),
                Color::rgb(177, 98, 213),
                10,
            )
        } else {
            (
                Color::rgb(46, 46, 46),
                Color::rgb(255, 255, 255),
                Color::rgb(0, 128, 255),
                12,
            )
        };
        let colors = stored.colors();
        let corners = stored
            .integer(keys::CORNER_RADIUS)
            .and_then(|radius| u32::try_from(radius).ok())
            .unwrap_or(corners);
        Self {
            side: swaync::side(&config),
            slides: stored.bool(keys::SLIDE) == Some(true),
            width,
            widgets: widgets.collect(),
            first: names(keys::BUTTONS),
            more: names(keys::MORE_BUTTONS),
            background,
            text: colors.map_or(text, |colors| colors.text),
            highlight: colors.map_or(highlight, |colors| colors.border),
            corners,
        }
    }
}
