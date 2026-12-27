// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is on which display: small things, such as the numbers of workspaces, on a screen for each
//! display. A click sends one to the next display, and it can be dragged to another one. It glides
//! there, and the others make room for it.

use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

/// One of the things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thing {
    /// What it is called where it is moved.
    pub id: String,
    /// What it says.
    pub text: String,
    /// What it says below in small print, if anything.
    pub detail: String,
    /// What a screen reader says.
    pub label: String,
    /// The index of its place.
    pub place: usize,
}

mod imp {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{glib, graphene, gsk};

    use super::Thing;
    use crate::motion::{self, Spring, Ticker};

    /// The room between two things, and around them.
    const GAP: i32 = 8;
    const PAD: i32 = 12;
    /// The room between two screens, and how wide one is at least and at most.
    const BETWEEN: i32 = 20;
    const NARROW: i32 = 150;
    const WIDE: i32 = 300;

    /// A rectangle: its corner, its width and its height.
    type Area = (i32, i32, i32, i32);
    pub type Moved = Rc<dyn Fn(&str, usize)>;

    pub struct Item {
        pub button: gtk::Button,
        pub thing: Thing,
        x: Spring,
        y: Spring,
    }

    impl Item {
        pub fn new(button: gtk::Button, thing: Thing) -> Self {
            Self {
                button,
                thing,
                x: Spring::new(0.0, motion::MOVE),
                y: Spring::new(0.0, motion::MOVE),
            }
        }
    }

    /// The thing that goes with the pointer.
    #[derive(Debug, Clone, Copy)]
    pub struct Carried {
        pub at: usize,
        from: usize,
        /// Where its corner was when it was taken.
        taken: (f64, f64),
    }

    /// Where everything is.
    #[derive(Debug, Default)]
    struct Plan {
        areas: Vec<Area>,
        names: Vec<Area>,
        /// The corner of each thing.
        things: Vec<(i32, i32)>,
        size: (i32, i32),
        height: i32,
    }

    #[derive(Default)]
    pub struct Places {
        /// The screen of each place, and its name.
        pub grounds: RefCell<Vec<(gtk::Box, gtk::Label)>>,
        pub items: RefCell<Vec<Item>>,
        pub carried: Cell<Option<Carried>>,
        /// What changed its place last: it glides above the others.
        last: Cell<Option<usize>>,
        pub hint: RefCell<String>,
        pub moved: RefCell<Option<Moved>>,
        areas: RefCell<Vec<Area>>,
        width: Cell<i32>,
        pub ticker: Ticker,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Places {
        const NAME: &'static str = "StPlaces";
        type Type = super::Places;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-places");
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }
    }

    impl ObjectImpl for Places {
        fn dispose(&self) {
            self.clear();
        }
    }

    impl WidgetImpl for Places {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            if orientation == gtk::Orientation::Horizontal {
                let (wide, _) = self.size();
                let count = i32::try_from(self.grounds.borrow().len()).unwrap_or(1);
                let least = NARROW.max(wide + 2 * PAD);
                let all = count.max(1) * (WIDE + BETWEEN) - BETWEEN;
                return (least, all.max(least), -1, -1);
            }
            let width = if for_size < 0 { 600 } else { for_size };
            let height = self.plan(width).height;
            (height, height, -1, -1)
        }

        #[expect(clippy::cast_possible_truncation, reason = "places in pixels")]
        fn size_allocate(&self, width: i32, _: i32, _: i32) {
            let plan = self.plan(width);
            let resized = self.width.replace(width) != width;
            let put = |widget: &gtk::Widget, (x, y, wide, high): Area| {
                let least = widget.measure(gtk::Orientation::Horizontal, -1).0;
                widget.allocate(
                    wide.max(least),
                    high,
                    -1,
                    Some(shift(f64::from(x) as f32, f64::from(y) as f32)),
                );
            };
            let places = self.grounds.borrow();
            for (index, (area, name)) in places.iter().enumerate() {
                put(area.upcast_ref(), plan.areas[index]);
                put(name.upcast_ref(), plan.names[index]);
            }
            let (wide, high) = plan.size;
            self.aim(&plan, !resized && self.ticker.is_running());
            for item in self.items.borrow().iter() {
                let place = shift(item.x.value() as f32, item.y.value() as f32);
                item.button.allocate(wide, high, -1, Some(place));
            }
            self.areas.replace(plan.areas);
        }

        /// What is carried is above everything else.
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let whole = self.obj();
            for (area, name) in self.grounds.borrow().iter() {
                whole.snapshot_child(area, snapshot);
                whole.snapshot_child(name, snapshot);
            }
            let held = self.carried.get().map(|carried| carried.at);
            let held = held.or(self.last.get());
            let items = self.items.borrow();
            for (index, item) in items.iter().enumerate() {
                if Some(index) != held {
                    whole.snapshot_child(&item.button, snapshot);
                }
            }
            if let Some(item) = held.and_then(|at| items.get(at)) {
                whole.snapshot_child(&item.button, snapshot);
            }
        }

        fn unmap(&self) {
            self.parent_unmap();
            self.drop(true);
        }
    }

    fn shift(x: f32, y: f32) -> gsk::Transform {
        gsk::Transform::new().translate(&graphene::Point::new(x, y))
    }

    impl Places {
        pub fn clear(&self) {
            self.carried.set(None);
            self.last.set(None);
            for (area, name) in self.grounds.take() {
                area.unparent();
                name.unparent();
            }
            for item in self.items.take() {
                item.button.unparent();
            }
        }

        /// The size of a thing: all are as big as the biggest one.
        fn size(&self) -> (i32, i32) {
            let items = self.items.borrow();
            let sizes = items.iter().map(|item| item.button.preferred_size().1);
            sizes.fold((0, 0), |most, size| {
                (most.0.max(size.width()), most.1.max(size.height()))
            })
        }

        fn plan(&self, width: i32) -> Plan {
            let mut plan = self.screens(width);
            if self.obj().direction() == gtk::TextDirection::Rtl {
                for (x, _, wide, _) in plan.areas.iter_mut().chain(&mut plan.names) {
                    *x = width - *x - *wide;
                }
                for (x, _) in &mut plan.things {
                    *x = width - *x - plan.size.0;
                }
            }
            plan
        }

        /// The indices of the things at the place `index`, in their order.
        fn at(&self, index: usize) -> Vec<usize> {
            let items = self.items.borrow();
            let here = items.iter().enumerate();
            here.filter(|(_, item)| item.thing.place == index)
                .map(|(at, _)| at)
                .collect()
        }

        fn screens(&self, width: i32) -> Plan {
            let (wide, high) = self.size();
            let places = self.grounds.borrow();
            let count = i32::try_from(places.len()).unwrap_or(1).max(1);
            let least = NARROW.max(wide + 2 * PAD);
            let across = ((width + BETWEEN) / (least + BETWEEN)).clamp(1, count);
            let long = ((width - (across - 1) * BETWEEN) / across).min(WIDE);
            let step = wide + GAP;
            let fit = ((long - 2 * PAD + GAP) / step).max(1);
            let mut plan = Plan {
                things: vec![(0, 0); self.items.borrow().len()],
                size: (wide, high),
                ..Plan::default()
            };
            let number = |part: usize| i32::try_from(part).unwrap_or_default();
            let all: Vec<Vec<usize>> = (0..places.len()).map(|index| self.at(index)).collect();
            let rows = |here: &[usize]| (number(here.len()) + fit - 1) / fit;
            let most = all.iter().map(|here| rows(here)).max().unwrap_or(1).max(1);
            let tall = (long * 10 / 16).max(most * (high + GAP) - GAP + 2 * PAD);
            let below = places.first().map_or(0, |(_, name)| {
                name.measure(gtk::Orientation::Vertical, -1).1
            });
            for (index, here) in all.iter().enumerate() {
                let index = number(index);
                let line = index / across;
                let in_line = across.min(count - line * across);
                let used = in_line * (long + BETWEEN) - BETWEEN;
                let left = (width - used) / 2 + (index % across) * (long + BETWEEN);
                let top = line * (tall + GAP + below + BETWEEN);
                plan.areas.push((left, top, long, tall));
                plan.names.push((left, top + tall + GAP, long, below));
                let whole = rows(here) * (high + GAP) - GAP;
                for (nth, at) in here.iter().enumerate() {
                    let (row, nth) = (number(nth) / fit, number(nth) % fit);
                    let in_row = fit.min(number(here.len()) - row * fit);
                    let start = left + (long - (in_row * step - GAP)) / 2;
                    let first = top + (tall - whole) / 2;
                    plan.things[*at] = (start + nth * step, first + row * (high + GAP));
                }
                plan.height = top + tall + GAP + below;
            }
            plan
        }

        /// Sends everything to its place, or puts it there unless it `glides`.
        fn aim(&self, plan: &Plan, glides: bool) {
            let held = self.carried.get().map(|carried| carried.at);
            let mut items = self.items.borrow_mut();
            for (index, (item, (x, y))) in items.iter_mut().zip(&plan.things).enumerate() {
                if held == Some(index) {
                    continue;
                }
                let (x, y) = (f64::from(*x), f64::from(*y));
                if glides {
                    item.x.aim(x);
                    item.y.aim(y);
                } else {
                    item.x.jump(x);
                    item.y.jump(y);
                }
            }
        }

        fn go(&self) {
            let whole = self.obj();
            whole.queue_resize();
            if !whole.is_mapped() || !motion::enabled(&*whole) {
                return;
            }
            self.ticker.run(&*whole, |whole, passed| {
                let held = whole.imp().carried.get().map(|carried| carried.at);
                let mut rests = true;
                for (index, item) in whole.imp().items.borrow_mut().iter_mut().enumerate() {
                    item.x.step(passed);
                    item.y.step(passed);
                    rests &= Some(index) == held || (item.x.at_rest() && item.y.at_rest());
                }
                whole.queue_allocate();
                if rests {
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
            self.aim(&self.plan(self.width.get()), true);
        }

        /// Puts the thing `at` on `place`.
        pub fn put(&self, at: usize, place: usize) {
            let before = self.items.borrow_mut().get_mut(at).map(|item| {
                let before = item.thing.place;
                item.thing.place = place;
                before
            });
            if before.is_some_and(|before| before != place) {
                self.last.set(Some(at));
                self.go();
            }
        }

        /// Shows the thing `at` as it is set now, unless it is carried.
        pub fn follow(&self, at: usize, thing: &Thing) {
            if self.carried.get().is_some_and(|carried| carried.at == at) {
                return;
            }
            if let Some(item) = self.items.borrow_mut().get_mut(at) {
                item.thing.label.clone_from(&thing.label);
                let label = gtk::accessible::Property::Label(&thing.label);
                item.button.update_property(&[label]);
            }
            self.put(at, thing.place);
        }

        /// Puts the thing `at` on `place` and tells where it went.
        pub fn send(&self, at: usize, place: usize) {
            self.put(at, place);
            self.tell(at);
        }

        fn tell(&self, at: usize) {
            let thing = self.items.borrow().get(at).map(|item| item.thing.clone());
            let moved = self.moved.borrow().clone();
            if let (Some(thing), Some(moved)) = (thing, moved) {
                moved(&thing.id, thing.place);
            }
        }

        /// The thing at a spot.
        pub fn thing_at(&self, x: f64, y: f64) -> Option<usize> {
            let (wide, high) = self.size();
            self.items.borrow().iter().position(|item| {
                let (left, top) = (item.x.value(), item.y.value());
                (left..left + f64::from(wide)).contains(&x)
                    && (top..top + f64::from(high)).contains(&y)
            })
        }

        pub fn take(&self, at: usize) {
            let items = self.items.borrow();
            let Some(item) = items.get(at) else {
                return;
            };
            item.button.add_css_class("st-carried");
            self.carried.set(Some(Carried {
                at,
                from: item.thing.place,
                taken: (item.x.value(), item.y.value()),
            }));
        }

        /// What is carried is `far` from where it was taken, with the pointer at `x` and `y`.
        pub fn carry(&self, far: (f64, f64), x: f64, y: f64) {
            let Some(carried) = self.carried.get() else {
                return;
            };
            if let Some(item) = self.items.borrow_mut().get_mut(carried.at) {
                item.x.jump(carried.taken.0 + far.0);
                item.y.jump(carried.taken.1 + far.1);
            }
            let inside = |(left, top, wide, high): &Area| {
                (f64::from(*left)..f64::from(left + wide)).contains(&x)
                    && (f64::from(*top)..f64::from(top + high)).contains(&y)
            };
            let over = self.areas.borrow().iter().position(inside);
            for (index, (area, _)) in self.grounds.borrow().iter().enumerate() {
                if over == Some(index) {
                    area.add_css_class("st-over");
                } else {
                    area.remove_css_class("st-over");
                }
            }
            self.put(carried.at, over.unwrap_or(carried.from));
            self.obj().queue_allocate();
        }

        /// Lets it go, where it is or `back` to where it was.
        pub fn drop(&self, back: bool) {
            let Some(carried) = self.carried.take() else {
                return;
            };
            for (area, _) in self.grounds.borrow().iter() {
                area.remove_css_class("st-over");
            }
            let place = self.items.borrow().get(carried.at).map(|item| {
                item.button.remove_css_class("st-carried");
                item.thing.place
            });
            if back {
                self.put(carried.at, carried.from);
            }
            self.go();
            if !back && place.is_some_and(|place| place != carried.from) {
                self.tell(carried.at);
            }
        }
    }
}

glib::wrapper! {
    /// The places. In CSS it is `st-places`, with `.st-place` for each of them, `.st-over` while
    /// something is dragged over it, `.st-thing` for each thing and `.st-carried` for the dragged
    /// one.
    pub struct Places(ObjectSubclass<imp::Places>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Places {
    fn default() -> Self {
        Self::new()
    }
}

impl Places {
    /// No places yet.
    pub fn new() -> Self {
        let whole: Self = glib::Object::new();
        whole.follow_pointer();
        whole
    }

    /// Says in the tooltip of each thing how it is moved.
    pub fn set_hint(&self, hint: &str) {
        let imp = self.imp();
        for item in imp.items.borrow().iter() {
            item.button.set_tooltip_text(Some(hint));
        }
        imp.hint.replace(hint.to_owned());
    }

    /// Whether [`show`](Self::show) with these only moves what is there.
    pub fn holds(&self, names: &[String], things: &[Thing]) -> bool {
        let items = self.imp().items.borrow();
        let alike = |old: &Thing, new: &Thing| {
            old.id == new.id && old.text == new.text && old.detail == new.detail
        };
        self.names() == names
            && items.len() == things.len()
            && items
                .iter()
                .zip(things)
                .all(|(old, new)| alike(&old.thing, new))
    }

    /// Shows `things` on the places `names`. What is there already glides to its place.
    pub fn show(&self, names: &[String], things: &[Thing]) {
        let imp = self.imp();
        if self.holds(names, things) {
            for (at, thing) in things.iter().enumerate() {
                imp.follow(at, thing);
            }
            return;
        }
        imp.clear();
        self.build(names, things);
        self.queue_resize();
    }

    fn build(&self, names: &[String], things: &[Thing]) {
        let imp = self.imp();
        for name in names {
            let area = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            area.add_css_class("st-place");
            area.set_can_target(false);
            area.set_parent(self);
            let name = gtk::Label::builder()
                .label(name)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            name.set_parent(self);
            imp.grounds.borrow_mut().push((area, name));
        }
        for (at, thing) in things.iter().enumerate() {
            let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
            content.set_valign(gtk::Align::Center);
            content.append(&gtk::Label::new(Some(&thing.text)));
            if !thing.detail.is_empty() {
                let detail = gtk::Label::builder()
                    .label(&thing.detail)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .max_width_chars(10)
                    .build();
                detail.add_css_class("st-dim");
                content.append(&detail);
            }
            let button = gtk::Button::builder().child(&content).build();
            button.add_css_class("st-thing");
            button.update_property(&[gtk::accessible::Property::Label(&thing.label)]);
            let hint = imp.hint.borrow();
            button.set_tooltip_text(Some(hint.as_str()).filter(|hint| !hint.is_empty()));
            drop(hint);
            button.set_parent(self);
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = whole)]
                self,
                move |_| whole.send_on(at)
            ));
            let item = imp::Item::new(button, thing.clone());
            imp.items.borrow_mut().push(item);
        }
    }

    /// Sends the thing `at` to the next place, as a click does.
    fn send_on(&self, at: usize) {
        let imp = self.imp();
        let place = imp.items.borrow().get(at).map(|item| item.thing.place);
        let count = imp.grounds.borrow().len();
        if let Some(place) = place.filter(|_| count > 1) {
            imp.send(at, (place + 1) % count);
        }
    }

    /// The names of the places.
    pub fn names(&self) -> Vec<String> {
        let places = self.imp().grounds.borrow();
        let names = places.iter().map(|(_, name)| name.text().to_string());
        names.collect()
    }

    /// The things as they are now.
    pub fn things(&self) -> Vec<Thing> {
        let items = self.imp().items.borrow();
        items.iter().map(|item| item.thing.clone()).collect()
    }

    /// The button of the thing `at`.
    pub fn button(&self, at: usize) -> Option<gtk::Button> {
        let items = self.imp().items.borrow();
        items.get(at).map(|item| item.button.clone())
    }

    /// Calls `moved` once a thing has another place, with its id and the index of the place.
    pub fn connect_moved(&self, moved: impl Fn(&str, usize) + 'static) {
        let moved: imp::Moved = Rc::new(moved);
        self.imp().moved.replace(Some(moved));
    }

    /// Whether something is on its way.
    pub fn is_moving(&self) -> bool {
        self.imp().ticker.is_running()
    }

    fn follow_pointer(&self) {
        let drag = gtk::GestureDrag::new();
        // Before the buttons, which take the click unless it becomes a drag.
        drag.set_propagation_phase(gtk::PropagationPhase::Capture);
        drag.connect_drag_update(glib::clone!(
            #[weak(rename_to = whole)]
            self,
            move |drag, x, y| {
                let Some((left, top)) = drag.start_point() else {
                    return;
                };
                if whole.imp().carried.get().is_none() {
                    let (x, y) = (left + x, top + y);
                    #[expect(clippy::cast_possible_truncation, reason = "places in pixels")]
                    let far =
                        whole.drag_check_threshold(left as i32, top as i32, x as i32, y as i32);
                    let taken = whole.imp().thing_at(left, top).filter(|_| far);
                    let Some(at) = taken else {
                        return;
                    };
                    drag.set_state(gtk::EventSequenceState::Claimed);
                    whole.set_cursor_from_name(Some("grabbing"));
                    whole.imp().take(at);
                }
                whole.imp().carry((x, y), left + x, top + y);
            }
        ));
        let let_go = |whole: &Self, back| {
            whole.set_cursor(None);
            whole.imp().drop(back);
        };
        drag.connect_drag_end(glib::clone!(
            #[weak(rename_to = whole)]
            self,
            move |_, _, _| let_go(&whole, false)
        ));
        drag.connect_cancel(glib::clone!(
            #[weak(rename_to = whole)]
            self,
            move |_, _| let_go(&whole, true)
        ));
        self.add_controller(drag);
    }
}
