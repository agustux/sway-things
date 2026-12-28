// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! How much ink or toner is left, in the color of the ink. A cartridge with several has a band of
//! each. What it stands for is said beside it or in a tooltip.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use sway_things_core::command::Color;

mod imp {
    use std::cell::{Cell, RefCell};

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{gdk, glib, graphene};
    use sway_things_core::command::Color;

    use crate::hsv::rgba;

    #[derive(Debug, Default)]
    pub struct Ink {
        pub colors: RefCell<Vec<Color>>,
        /// From 0 to 1, or nothing while it isn't known.
        pub level: Cell<Option<f32>>,
        pub upright: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Ink {
        const NAME: &'static str = "StInk";
        type Type = super::Ink;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-ink");
            klass.set_accessible_role(gtk::AccessibleRole::Presentation);
        }
    }

    impl ObjectImpl for Ink {}

    impl WidgetImpl for Ink {
        #[expect(
            clippy::cast_precision_loss,
            reason = "pixels of a small bar and its few colors"
        )]
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let bar = self.obj();
            let (wide, high) = (bar.width() as f32, bar.height() as f32);
            let text = bar.color();
            if let Some(level) = self.level.get() {
                let colors = self.colors.borrow();
                let count = colors.len().max(1) as f32;
                let (across, along) = if self.upright.get() {
                    (wide - 2.0, (high - 2.0) * level)
                } else {
                    (high - 2.0, (wide - 2.0) * level)
                };
                let mirrored = bar.direction() == gtk::TextDirection::Rtl;
                for (index, color) in colors.iter().enumerate() {
                    let start = 1.0 + across / count * index as f32;
                    let band = if self.upright.get() {
                        graphene::Rect::new(start, high - 1.0 - along, across / count, along)
                    } else {
                        let from = if mirrored { wide - 1.0 - along } else { 1.0 };
                        graphene::Rect::new(from, start, along, across / count)
                    };
                    snapshot.append_color(&rgba(*color), &band);
                }
            }
            let whole = graphene::Rect::new(0.0, 0.0, wide, high);
            let edge = gdk::RGBA::new(text.red(), text.green(), text.blue(), 0.6);
            let shape = gtk::gsk::RoundedRect::from_rect(whole, 0.0);
            snapshot.append_border(&shape, &[1.0; 4], &[edge; 4]);
        }
    }
}

glib::wrapper! {
    /// The bar. In CSS it is `st-ink`, with `.st-upright` if it stands.
    pub struct Ink(ObjectSubclass<imp::Ink>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Ink {
    /// A bar that lies, for a line of its own.
    pub fn lying(colors: &[Color], level: Option<f32>) -> Self {
        Self::new(colors, level, (56, 8))
    }

    /// A small bar that stands, for several beside each other.
    pub fn upright(colors: &[Color], level: Option<f32>) -> Self {
        let bar = Self::new(colors, level, (6, 22));
        bar.imp().upright.set(true);
        bar.add_css_class("st-upright");
        bar
    }

    /// A bar in `colors`, gray without one, filled up to `level` from 0 to 1. One whose level isn't
    /// known is empty.
    fn new(colors: &[Color], level: Option<f32>, (width, height): (i32, i32)) -> Self {
        let bar: Self = glib::Object::new();
        let parts = bar.imp();
        parts.colors.replace(if colors.is_empty() {
            vec![Color::rgb(0x80, 0x80, 0x80)]
        } else {
            colors.to_vec()
        });
        parts.level.set(level.map(|level| level.clamp(0.0, 1.0)));
        bar.set_size_request(width, height);
        bar.set_valign(gtk::Align::Center);
        bar
    }
}
