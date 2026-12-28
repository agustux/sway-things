// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The banners above a page, which passes beneath them as it scrolls.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::OnceCell;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{glib, graphene};

    /// How far up the page is still seen beneath the banners, in pixels: the room below the last
    /// one and its round corners.
    const SEEN: i32 = 16;

    #[derive(Debug, Default)]
    pub struct Beneath {
        pub page: OnceCell<gtk::Widget>,
        pub banners: OnceCell<gtk::Widget>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Beneath {
        const NAME: &'static str = "StBeneath";
        type Type = super::Beneath;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-beneath");
        }
    }

    impl ObjectImpl for Beneath {
        fn dispose(&self) {
            for part in self.parts() {
                part.unparent();
            }
        }
    }

    impl WidgetImpl for Beneath {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let sizes = self.parts().map(|part| {
                let (minimum, natural, _, _) = part.measure(orientation, for_size);
                (minimum, natural)
            });
            let (minimum, natural) = if orientation == gtk::Orientation::Horizontal {
                sizes.fold((0, 0), |all, part| (all.0.max(part.0), all.1.max(part.1)))
            } else {
                sizes.fold((0, 0), |all, part| (all.0 + part.0, all.1 + part.1))
            };
            (minimum, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _: i32) {
            let (Some(page), Some(banners)) = (self.page.get(), self.banners.get()) else {
                return;
            };
            let high = banners.measure(gtk::Orientation::Vertical, width).0;
            banners.size_allocate(&gtk::Allocation::new(0, 0, width, high), -1);
            page.size_allocate(
                &gtk::Allocation::new(0, high, width, (height - high).max(0)),
                -1,
            );
        }

        #[expect(
            clippy::cast_precision_loss,
            reason = "pixels of a window are far below 2^24, where f32 starts to round"
        )]
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let (Some(page), Some(banners)) = (self.page.get(), self.banners.get()) else {
                return;
            };
            let beneath = self.obj();
            let top = (banners.height() - SEEN).max(0);
            snapshot.push_clip(&graphene::Rect::new(
                0.0,
                top as f32,
                beneath.width() as f32,
                (beneath.height() - top) as f32,
            ));
            beneath.snapshot_child(page, snapshot);
            snapshot.pop();
            beneath.snapshot_child(banners, snapshot);
        }
    }

    impl Beneath {
        fn parts(&self) -> impl Iterator<Item = &gtk::Widget> {
            self.page.get().into_iter().chain(self.banners.get())
        }
    }
}

glib::wrapper! {
    /// Banners and the page below them. What scrolls away goes beneath the last banner instead of
    /// being cut off beside its round corners. In CSS it is `st-beneath`.
    pub struct Beneath(ObjectSubclass<imp::Beneath>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Beneath {
    /// `page` passes beneath `banners`. It must not clip what it scrolls: this does.
    pub fn new(banners: &impl IsA<gtk::Widget>, page: &impl IsA<gtk::Widget>) -> Self {
        let beneath: Self = glib::Object::new();
        let imp = beneath.imp();
        // The banners come last, so that they get the clicks where both are.
        page.as_ref().set_parent(&beneath);
        banners.as_ref().set_parent(&beneath);
        imp.page.get_or_init(|| page.as_ref().clone());
        imp.banners.get_or_init(|| banners.as_ref().clone());
        beneath.set_hexpand(true);
        beneath.set_vexpand(true);
        beneath
    }
}
