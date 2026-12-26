// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small picture that always has its own size. A `GtkPicture` gets wider in a higher line, and
//! would take that room from the text beside it.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::RefCell;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{gdk, glib, graphene};

    #[derive(Default)]
    pub struct Still {
        pub picture: RefCell<Option<gdk::Paintable>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Still {
        const NAME: &'static str = "StStill";
        type Type = super::Still;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-still");
            // The text beside it says what it is.
            klass.set_accessible_role(gtk::AccessibleRole::Presentation);
        }
    }

    impl ObjectImpl for Still {}

    impl WidgetImpl for Still {
        fn measure(&self, orientation: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let picture = self.picture.borrow();
            let size = picture.as_ref().map_or(0, |picture| {
                if orientation == gtk::Orientation::Horizontal {
                    picture.intrinsic_width()
                } else {
                    picture.intrinsic_height()
                }
            });
            (size, size, -1, -1)
        }

        #[expect(clippy::cast_possible_truncation, reason = "a few pixels")]
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(picture) = self.picture.borrow().clone() else {
                return;
            };
            let size = |all: i32, own: i32| (f64::from(own), f64::from(all - own) / 2.0);
            let (wide, left) = size(self.obj().width(), picture.intrinsic_width());
            let (high, top) = size(self.obj().height(), picture.intrinsic_height());
            let place = graphene::Point::new(left.round() as f32, top.round() as f32);
            snapshot.save();
            snapshot.translate(&place);
            picture.snapshot(snapshot, wide, high);
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    /// The picture. In CSS it is `st-still`.
    pub struct Still(ObjectSubclass<imp::Still>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Still {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Still {
    /// Shows `picture`, or nothing.
    pub fn show_picture(&self, picture: Option<gtk::gdk::Paintable>) {
        self.imp().picture.replace(picture);
        self.queue_resize();
        self.queue_draw();
    }
}
