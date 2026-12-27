// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A short number on a disc, such as that of a display. What is seen of it is in the middle: a
//! label centers the line it stands on, which has more room above a digit than below, or the other
//! way round, depending on the font.

use gtk::glib;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::RefCell;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{glib, graphene};

    #[derive(Default)]
    pub struct Disc {
        pub text: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Disc {
        const NAME: &'static str = "StDisc";
        type Type = super::Disc;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-disc");
            klass.set_accessible_role(gtk::AccessibleRole::Label);
        }
    }

    impl ObjectImpl for Disc {}

    impl WidgetImpl for Disc {
        fn measure(&self, orientation: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let (seen, _) = self.layout().pixel_extents();
            let size = match orientation {
                gtk::Orientation::Horizontal => seen.width(),
                _ => seen.height(),
            };
            (size, size, -1, -1)
        }

        #[expect(clippy::cast_precision_loss, reason = "the size of a short text")]
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let disc = self.obj();
            let layout = self.layout();
            let (seen, _) = layout.extents();
            let pixels = |units: i32| units as f32 / gtk::pango::SCALE as f32;
            // Whole pixels keep the digits sharp.
            let start = |room: i32, from: i32, size: i32| {
                ((room as f32 - pixels(size)) / 2.0 - pixels(from)).round()
            };
            let x = start(disc.width(), seen.x(), seen.width());
            let y = start(disc.height(), seen.y(), seen.height());
            snapshot.save();
            snapshot.translate(&graphene::Point::new(x, y));
            snapshot.append_layout(&layout, &disc.color());
            snapshot.restore();
        }
    }

    impl Disc {
        fn layout(&self) -> gtk::pango::Layout {
            self.obj().create_pango_layout(Some(&self.text.borrow()))
        }
    }
}

glib::wrapper! {
    /// The disc with its number. In CSS it is `st-disc`. A longer number makes it wider.
    pub struct Disc(ObjectSubclass<imp::Disc>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Disc {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Disc {
    /// A disc with `text` on it.
    pub fn new(text: &str) -> Self {
        let disc = Self::default();
        disc.set_text(text);
        disc
    }

    /// Shows `text` instead.
    pub fn set_text(&self, text: &str) {
        use gtk::prelude::*;
        if *self.imp().text.borrow() == text {
            return;
        }
        self.imp().text.replace(text.to_owned());
        self.update_property(&[gtk::accessible::Property::Label(text)]);
        self.queue_resize();
    }

    /// What is on it.
    pub fn text(&self) -> String {
        self.imp().text.borrow().clone()
    }
}
