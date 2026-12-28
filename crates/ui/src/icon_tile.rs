// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tile in front of a thing in a list: a small icon on a rounded square, as large as the icon of
//! an app.

use gtk::prelude::*;

/// The class that draws the tile behind a small sign.
pub const ICON_TILE: &str = "st-icon-tile";
/// The size of the tile in front of an item row, in pixels.
const TILE_SIZE: i32 = 32;

/// `icon` on the rounded tile an item row starts with, as large as an app's icon. The tile shows
/// only while `icon` does. The icon is decoration: the row's text says what it stands for.
pub fn icon_tile(icon: &gtk::Image) -> gtk::Box {
    icon.set_pixel_size(16);
    icon.set_accessible_role(gtk::AccessibleRole::Presentation);
    tile_with(icon)
}

/// The tile of [`icon_tile`] with any small picture, such as a [`Glyph`](crate::Glyph).
pub fn tile_with(icon: &impl IsA<gtk::Widget>) -> gtk::Box {
    icon.set_hexpand(true);
    icon.set_halign(gtk::Align::Center);
    icon.set_valign(gtk::Align::Center);
    let tile = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tile.add_css_class(ICON_TILE);
    tile.set_size_request(TILE_SIZE, TILE_SIZE);
    // The icon's expansion centers it; the tile itself stays its size.
    tile.set_hexpand(false);
    tile.set_valign(gtk::Align::Center);
    tile.append(icon);
    icon.bind_property("visible", &tile, "visible")
        .sync_create()
        .build();
    tile
}
