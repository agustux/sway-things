// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! One page after the other in the same place. The new one shows through a picture of the old one
//! until only it is left, so what both have in common stays as it is, and nothing flickers.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use std::cell::{Cell, RefCell};
    use std::time::Duration;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{glib, graphene};

    use crate::motion::{self, Ticker};

    /// How far the new page is after `time`, from 0 to 1: slow at both ends.
    fn way(time: Duration) -> f64 {
        let part = (time.as_secs_f64() / motion::LEAD.as_secs_f64()).min(1.0);
        part * part * (3.0 - 2.0 * part)
    }

    #[derive(Default)]
    pub struct Scene {
        pub page: RefCell<Option<gtk::Widget>>,
        /// The picture of the page before and its place, while it still shows.
        before: RefCell<Option<(gtk::gdk::Paintable, graphene::Point)>>,
        /// How long the change has been going on, or none once the page is there.
        time: Cell<Option<Duration>>,
        ticker: Ticker,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Scene {
        const NAME: &'static str = "StScene";
        type Type = super::Scene;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-scene");
            klass.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for Scene {
        fn constructed(&self) {
            self.parent_constructed();
            // The picture of a page that was larger ends here.
            self.obj().set_overflow(gtk::Overflow::Hidden);
        }

        fn dispose(&self) {
            if let Some(page) = self.page.take() {
                page.unparent();
            }
        }
    }

    impl WidgetImpl for Scene {
        /// The page has its place from the start, so a click or the focus finds it there. Only the
        /// picture of it is on its way.
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(time) = self.time.get() else {
                self.parent_snapshot(snapshot);
                return;
            };
            snapshot.push_cross_fade(way(time));
            self.draw_before(snapshot);
            snapshot.pop();
            self.parent_snapshot(snapshot);
            snapshot.pop();
        }

        fn unmap(&self) {
            self.arrive();
            self.parent_unmap();
        }
    }

    impl Scene {
        /// Keeps the picture of the page that is about to go.
        pub fn keep(&self, page: &gtk::Widget) {
            let place = page
                .compute_point(&*self.obj(), &graphene::Point::zero())
                .filter(|_| page.is_mapped());
            let picture = |place| {
                let picture = gtk::WidgetPaintable::new(Some(page)).current_image();
                (picture, place)
            };
            self.before.replace(place.map(picture));
        }

        fn draw_before(&self, snapshot: &gtk::Snapshot) {
            if let Some((picture, place)) = self.before.borrow().as_ref() {
                let (wide, high) = (picture.intrinsic_width(), picture.intrinsic_height());
                snapshot.save();
                snapshot.translate(place);
                picture.snapshot(snapshot, f64::from(wide), f64::from(high));
                snapshot.restore();
            }
        }

        /// Lets the page that was just put here come in.
        pub fn enter(&self) {
            let scene = self.obj();
            if !scene.is_mapped() || !motion::enabled(&*scene) {
                self.arrive();
                return;
            }
            self.time.set(Some(Duration::ZERO));
            scene.queue_draw();
            self.ticker.run(&*scene, |scene, passed| {
                let imp = scene.imp();
                let time = imp.time.get().unwrap_or_default().saturating_add(passed);
                imp.time.set(Some(time));
                scene.queue_draw();
                if time < motion::LEAD {
                    return glib::ControlFlow::Continue;
                }
                imp.arrive();
                glib::ControlFlow::Break
            });
        }

        fn arrive(&self) {
            self.time.set(None);
            self.before.take();
        }

        pub fn shows_before(&self) -> bool {
            self.before.borrow().is_some()
        }

        pub fn is_moving(&self) -> bool {
            self.ticker.is_running()
        }
    }
}

glib::wrapper! {
    /// The place of the pages. In CSS it is `st-scene`.
    pub struct Scene(ObjectSubclass<imp::Scene>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Scene {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Scene {
    /// Shows `page` in place of the one before, which is taken out and stays as it was left. It can
    /// come back at any time, also while this one is still on its way.
    pub fn change_to(&self, page: &impl IsA<gtk::Widget>) {
        let page = page.upcast_ref::<gtk::Widget>();
        let before = self.page();
        if before.as_ref() == Some(page) {
            return;
        }
        if let Some(before) = before {
            self.imp().keep(&before);
            before.unparent();
        }
        page.set_parent(self);
        self.imp().page.replace(Some(page.clone()));
        self.imp().enter();
    }

    /// The page that is shown.
    pub fn page(&self) -> Option<gtk::Widget> {
        self.imp().page.borrow().clone()
    }

    /// Whether something of the page before still shows.
    pub fn shows_before(&self) -> bool {
        self.imp().shows_before()
    }

    /// Whether the page is still on its way.
    pub fn is_moving(&self) -> bool {
        self.imp().is_moving()
    }
}
