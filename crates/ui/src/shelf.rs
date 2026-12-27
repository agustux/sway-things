// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A single row of pictures that goes on sideways, when there are more than fit. A touchpad, Shift
//! and the wheel, and the arrow keys move it, and so do its buttons, which are there only while
//! there is more that way.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

mod imp {
    use std::cell::{Cell, OnceCell};

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{gio, glib};

    use crate::motion::{self, Spring, Ticker};

    pub struct Shelf {
        pub area: gtk::ScrolledWindow,
        pub row: OnceCell<gtk::Widget>,
        /// Its pictures, to count them.
        pub children: OnceCell<gio::ListModel>,
        /// The buttons to the start and to the end.
        pub buttons: [gtk::Button; 2],
        /// What fades out at the start and at the end.
        pub edges: [gtk::Box; 2],
        way: Cell<Spring>,
        ticker: Ticker,
        /// Whether it has been shown at its start.
        begun: Cell<bool>,
    }

    impl Default for Shelf {
        fn default() -> Self {
            let button = |icon: &str| {
                let button = gtk::Button::from_icon_name(icon);
                button.add_css_class("st-shelf-button");
                // The arrow keys do the same in the row, so Tab needs no stop here.
                button.set_focusable(false);
                button.set_valign(gtk::Align::Center);
                button
            };
            let edge = || {
                let edge = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                edge.set_can_target(false);
                edge
            };
            Self {
                area: gtk::ScrolledWindow::new(),
                row: OnceCell::new(),
                children: OnceCell::new(),
                buttons: [button("go-previous-symbolic"), button("go-next-symbolic")],
                edges: [edge(), edge()],
                way: Cell::new(Spring::new(0.0, motion::MOVE)),
                ticker: Ticker::default(),
                begun: Cell::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Shelf {
        const NAME: &'static str = "StShelf";
        type Type = super::Shelf;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-shelf");
            klass.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for Shelf {
        fn constructed(&self) {
            self.parent_constructed();
            // Without a bar, but it scrolls.
            self.area
                .set_policy(gtk::PolicyType::External, gtk::PolicyType::Never);
            let whole = gtk::Overlay::builder().child(&self.area).build();
            let sides = [gtk::Align::Start, gtk::Align::End];
            for (side, (edge, name)) in sides
                .into_iter()
                .zip(self.edges.iter().zip(["st-start", "st-end"]))
            {
                edge.add_css_class("st-shelf-edge");
                edge.add_css_class(name);
                edge.set_halign(side);
                whole.add_overlay(edge);
            }
            for (side, button) in sides.into_iter().zip(&self.buttons) {
                button.set_halign(side);
                whole.add_overlay(button);
            }
            whole.set_parent(&*self.obj());
            for (button, onward) in self.buttons.iter().zip([false, true]) {
                button.connect_clicked(glib::clone!(
                    #[weak(rename_to = widget)]
                    self.obj(),
                    move |_| widget.imp().turn(onward)
                ));
            }
            let scrolled = self.area.hadjustment();
            for signal in ["changed", "value-changed"] {
                scrolled.connect_local(
                    signal,
                    true,
                    glib::clone!(
                        #[weak(rename_to = widget)]
                        self.obj(),
                        #[upgrade_or]
                        None,
                        move |_| {
                            widget.imp().follow();
                            None
                        }
                    ),
                );
            }
        }

        fn dispose(&self) {
            if let Some(whole) = self.obj().first_child() {
                whole.unparent();
            }
        }
    }

    impl WidgetImpl for Shelf {
        fn unmap(&self) {
            let mut way = self.way.get();
            way.jump(way.target());
            self.way.set(way);
            self.parent_unmap();
        }
    }

    impl Shelf {
        fn is_mirrored(&self) -> bool {
            self.obj().direction() == gtk::TextDirection::Rtl
        }

        /// Shows the buttons and the edges where there is more.
        fn follow(&self) {
            let scrolled = self.area.hadjustment();
            let last = scrolled.upper() - scrolled.page_size();
            if self.is_mirrored() && last > 0.0 && !self.begun.replace(true) {
                // The row begins at the right.
                scrolled.set_value(last);
            }
            let mut more = [scrolled.value() > 1.0, scrolled.value() < last - 1.0];
            if self.is_mirrored() {
                more.reverse();
            }
            for ((button, edge), more) in self.buttons.iter().zip(&self.edges).zip(more) {
                button.set_can_target(more);
                for part in [button.upcast_ref::<gtk::Widget>(), edge.upcast_ref()] {
                    if more {
                        part.add_css_class("st-there");
                    } else {
                        part.remove_css_class("st-there");
                    }
                }
            }
        }

        /// Goes on by what is shown, up to the first picture that isn't there as a whole.
        fn turn(&self, onward: bool) {
            let scrolled = self.area.hadjustment();
            let page = scrolled.page_size();
            let from = if self.ticker.is_running() {
                self.way.get().target()
            } else {
                scrolled.value()
            };
            let right = onward != self.is_mirrored();
            let places = self.places();
            let next = if right {
                let cut = places.iter().find(|(_, end)| *end > from + page + 1.0);
                cut.map(|(start, _)| *start)
            } else {
                let cut = places.iter().rev().find(|(start, _)| *start < from - 1.0);
                cut.map(|(_, end)| *end - page)
            };
            // A picture wider than the row would keep it where it is.
            let next = next
                .filter(|next| (next - from).abs() > 1.0 && (*next > from) == right)
                .unwrap_or(if right { from + page } else { from - page });
            self.go(next);
        }

        /// Where the pictures begin and end, from left to right, with the room around them.
        fn places(&self) -> Vec<(f64, f64)> {
            let Some(row) = self.row.get() else {
                return Vec::new();
            };
            let mut places = Vec::new();
            let mut part = row.first_child();
            while let Some(picture) = part {
                part = picture.next_sibling();
                places.extend(place(row, &picture));
            }
            places.sort_by(|one, other| one.0.total_cmp(&other.0));
            places
        }

        /// Shows `picture`, a part of the row, as a whole.
        pub fn bring(&self, picture: &gtk::Widget) {
            let Some((start, end)) = self.row.get().and_then(|row| place(row, picture)) else {
                return;
            };
            let scrolled = self.area.hadjustment();
            if start < scrolled.value() {
                self.go(start);
            } else if end > scrolled.value() + scrolled.page_size() {
                self.go(end - scrolled.page_size());
            }
        }

        fn go(&self, to: f64) {
            let scrolled = self.area.hadjustment();
            let to = to.clamp(0.0, (scrolled.upper() - scrolled.page_size()).max(0.0));
            let widget = self.obj();
            if !widget.is_mapped() || !motion::enabled(&*widget) {
                scrolled.set_value(to);
                return;
            }
            let mut way = self.way.get();
            if !self.ticker.is_running() {
                way.jump(scrolled.value());
            }
            way.aim(to);
            self.way.set(way);
            self.ticker.run(&*widget, |widget, passed| {
                let widget = widget.imp();
                let scrolled = widget.area.hadjustment();
                let mut way = widget.way.get();
                // The user scrolls meanwhile: that counts.
                if (scrolled.value() - way.value()).abs() > 1.0 {
                    way.jump(scrolled.value());
                    widget.way.set(way);
                    return glib::ControlFlow::Break;
                }
                way.step(passed);
                widget.way.set(way);
                if way.at_rest() {
                    scrolled.set_value(way.target());
                    return glib::ControlFlow::Break;
                }
                scrolled.set_value(way.value());
                glib::ControlFlow::Continue
            });
        }

        pub fn is_moving(&self) -> bool {
            self.ticker.is_running()
        }
    }

    /// Where `picture` begins and ends in `row`, as far as it can scroll, with the room around it.
    fn place(row: &gtk::Widget, picture: &gtk::Widget) -> Option<(f64, f64)> {
        // A widget counts from inside its padding, but the padding scrolls along.
        let edge = row.compute_bounds(row)?.x();
        let place = picture.compute_bounds(row)?;
        let start = f64::from(place.x() - edge);
        let end = start + f64::from(place.width());
        Some((start - super::ROOM, end + super::ROOM))
    }
}

/// The room around a picture in the row, for the outline of the one with the focus.
const ROOM: f64 = 6.0;

/// The names of the buttons, for tooltips and screen readers.
#[derive(Debug, Clone, Copy)]
pub struct Names<'a> {
    /// Of the button to the start of the row.
    pub back: &'a str,
    /// Of the button to its end.
    pub onward: &'a str,
}

glib::wrapper! {
    /// The row with its buttons. In CSS it is `st-shelf`, its buttons are `.st-shelf-button` and
    /// what fades out at its ends is `.st-shelf-edge`, both with `.st-there` while there is more
    /// that way. `--st-shelf` is the color it stands on, that of a card without it.
    pub struct Shelf(ObjectSubclass<imp::Shelf>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Shelf {
    /// `tiles` in a single row that keeps their order, however many there are.
    pub fn new(tiles: &gtk::FlowBox, names: Names) -> Self {
        let shelf: Self = glib::Object::new();
        let parts = shelf.imp();
        for (button, name) in parts.buttons.iter().zip([names.back, names.onward]) {
            button.set_tooltip_text(Some(name));
            button.update_property(&[gtk::accessible::Property::Label(name)]);
        }
        tiles.add_css_class("st-shelf-row");
        // GTK takes the width of the least number for the width of the row, so it is exact.
        let children = tiles.observe_children();
        let follow = glib::clone!(
            #[weak]
            tiles,
            move |children: &gio::ListModel| {
                let count = children.n_items().max(1);
                tiles.set_max_children_per_line(count);
                tiles.set_min_children_per_line(count);
            }
        );
        follow(&children);
        children.connect_items_changed(move |children, _, _, _| follow(children));
        parts.children.get_or_init(|| children);
        tiles.set_halign(gtk::Align::Start);
        parts.area.set_child(Some(tiles));
        parts.row.get_or_init(|| tiles.clone().upcast());
        shelf
    }

    /// Scrolls to `picture`, one of the row, unless it is seen as a whole already.
    pub fn bring(&self, picture: &impl IsA<gtk::Widget>) {
        self.imp().bring(picture.as_ref());
    }

    /// Whether it scrolls by itself now.
    pub fn is_moving(&self) -> bool {
        self.imp().is_moving()
    }
}
