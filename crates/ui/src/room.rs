// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Room for a row that is dragged from one list to another one: the rows below the pointer make
//! place for it, so everything stands as it will once the row is dropped. The place it came from
//! closes meanwhile. Within a single list, [`Reorder`](crate::Reorder) does the same.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene};

mod imp {
    use std::cell::Cell;

    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use crate::motion::{self, Spring, Ticker};

    /// Nothing, as high as it is told.
    pub struct Space {
        high: Cell<Spring>,
        ticker: Ticker,
    }

    impl Default for Space {
        fn default() -> Self {
            Self {
                high: Cell::new(Spring::new(0.0, motion::LEAD)),
                ticker: Ticker::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Space {
        const NAME: &'static str = "StSpace";
        type Type = super::Space;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_accessible_role(gtk::AccessibleRole::Presentation);
        }
    }

    impl ObjectImpl for Space {}

    impl WidgetImpl for Space {
        #[expect(clippy::cast_possible_truncation, reason = "a height in pixels")]
        fn measure(&self, orientation: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let size = if orientation == gtk::Orientation::Vertical {
                self.high.get().value().round().max(0.0) as i32
            } else {
                0
            };
            (size, size, -1, -1)
        }
    }

    impl Space {
        pub fn target(&self) -> f64 {
            self.high.get().target()
        }

        pub fn is_moving(&self) -> bool {
            self.ticker.is_running()
        }

        pub fn jump(&self, high: f64) {
            let mut spring = self.high.get();
            spring.jump(high);
            self.high.set(spring);
            self.obj().queue_resize();
        }

        /// Glides to `high`. A space without any height left goes away with its row.
        pub fn aim(&self, high: f64) {
            let space = self.obj();
            let mut spring = self.high.get();
            spring.aim(high);
            self.high.set(spring);
            if !motion::enabled(&*space) {
                self.jump(high);
                self.leave();
                return;
            }
            self.ticker.run(&*space, |space, passed| {
                let imp = space.imp();
                let mut spring = imp.high.get();
                spring.step(passed);
                imp.high.set(spring);
                space.queue_resize();
                if !spring.at_rest() {
                    return glib::ControlFlow::Continue;
                }
                imp.leave();
                glib::ControlFlow::Break
            });
        }

        fn leave(&self) {
            // Not while the list is laid out or goes through its rows.
            let space = self.obj().downgrade();
            glib::idle_add_local_once(move || {
                let Some(space) = space.upgrade() else {
                    return;
                };
                if space.imp().target() <= 0.0 && !space.imp().is_moving() {
                    super::take_out(&space);
                }
            });
        }
    }
}

glib::wrapper! {
    /// The space in the row that stands for the room.
    pub struct Space(ObjectSubclass<imp::Space>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

fn row_of(space: &Space) -> Option<gtk::ListBoxRow> {
    space.parent().and_downcast()
}

fn take_out(space: &Space) {
    let row = row_of(space);
    let list = row.as_ref().and_then(WidgetExt::parent);
    if let (Some(row), Some(list)) = (row, list.and_downcast::<gtk::ListBox>()) {
        list.remove(&row);
    }
}

#[derive(Default)]
struct Inner {
    /// The spaces that are open or on their way.
    spaces: RefCell<Vec<glib::WeakRef<Space>>>,
    /// The row that is dragged, and whether it is still.
    taken: RefCell<Option<glib::WeakRef<gtk::ListBoxRow>>>,
    high: Cell<f64>,
    /// Whether the lists are filled again after the drop.
    held: Cell<bool>,
}

/// How long a drop may take to show, at most.
const PATIENCE: Duration = Duration::from_secs(2);

/// The room for a row that is dragged, in one of several lists. All of them share one. In CSS the
/// row that stands for it is `.st-room`.
#[derive(Clone, Default)]
pub struct Room(Rc<Inner>);

impl std::fmt::Debug for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Room").finish_non_exhaustive()
    }
}

impl Room {
    /// Takes `row` out of its list as long as `source` drags it. Nothing moves at first, as the room
    /// is where the row was.
    pub fn follow(&self, source: &gtk::DragSource, row: &gtk::ListBoxRow) {
        source.connect_drag_begin(glib::clone!(
            #[strong(rename_to = room)]
            self,
            #[weak]
            row,
            move |_, _| {
                // The drag has to know its row until it runs.
                let (room, row) = (room.clone(), row.clone());
                glib::idle_add_local_full(glib::Priority::HIGH, move || {
                    room.take(&row);
                    glib::ControlFlow::Break
                });
            }
        ));
        source.connect_drag_end(glib::clone!(
            #[strong(rename_to = room)]
            self,
            move |_, _, _| room.over()
        ));
    }

    fn taken(&self) -> Option<gtk::ListBoxRow> {
        let taken = self.0.taken.borrow();
        taken.as_ref().and_then(glib::WeakRef::upgrade)
    }

    /// Takes `row` out of its list, as a drag that begins does.
    pub fn take(&self, row: &gtk::ListBoxRow) {
        let Some(list) = row.parent().and_downcast::<gtk::ListBox>() else {
            return;
        };
        self.0.taken.replace(Some(row.downgrade()));
        let (_, high, _, _) = row.measure(gtk::Orientation::Vertical, list.width());
        self.0.high.set(f64::from(high));
        let space = self.put(&list, row.index());
        space.imp().jump(f64::from(high));
        row.set_visible(false);
    }

    fn put(&self, list: &gtk::ListBox, index: i32) -> Space {
        let space: Space = glib::Object::new();
        let row = gtk::ListBoxRow::builder()
            .child(&space)
            .activatable(false)
            .selectable(false)
            .focusable(false)
            .can_target(false)
            .build();
        row.add_css_class("st-room");
        list.insert(&row, index);
        self.0.spaces.borrow_mut().push(space.downgrade());
        space
    }

    fn spaces(&self) -> Vec<Space> {
        let mut known = self.0.spaces.borrow_mut();
        known.retain(|space| {
            let row = space.upgrade().as_ref().and_then(row_of);
            row.is_some_and(|row| row.parent().is_some())
        });
        known.iter().filter_map(glib::WeakRef::upgrade).collect()
    }

    /// Makes room in `list` before the row at `index`, or at its end, and closes what was open. Does
    /// nothing unless a row is dragged.
    pub fn open(&self, list: &gtk::ListBox, index: Option<i32>) {
        if self.taken().is_none() {
            return;
        }
        let high = self.0.high.get();
        let index = index.unwrap_or(-1);
        let next = if index < 0 {
            None
        } else {
            next_row(list, index)
        };
        let mut found = false;
        for space in self.spaces() {
            let is_here = row_of(&space).is_some_and(|room| {
                room.parent().as_ref() == Some(list.upcast_ref())
                    && next_row(list, room.index()) == next
            });
            space.imp().aim(if is_here && !found { high } else { 0.0 });
            found |= is_here;
        }
        if !found {
            self.put(list, index).imp().aim(high);
        }
    }

    /// Closes it, as the row won't land in any of the lists.
    pub fn close(&self) {
        for space in self.spaces() {
            space.imp().aim(0.0);
        }
    }

    /// Whether the room is open at a place of `widget`: what is under the pointer there is where it
    /// was before.
    pub fn is_at(&self, widget: &impl IsA<gtk::Widget>, x: f64, y: f64) -> bool {
        #[expect(clippy::cast_possible_truncation, reason = "a place in pixels")]
        let point = graphene::Point::new(x as f32, y as f32);
        self.spaces().iter().any(|space| {
            let area = space.compute_bounds(widget);
            space.imp().target() > 0.0 && area.is_some_and(|area| area.contains_point(&point))
        })
    }

    /// The list with the open room, and the row after it.
    pub fn place(&self) -> Option<(gtk::ListBox, Option<gtk::ListBoxRow>)> {
        let spaces = self.spaces();
        let space = spaces.iter().find(|space| space.imp().target() > 0.0)?;
        let row = row_of(space)?;
        let list = row.parent().and_downcast::<gtk::ListBox>()?;
        let next = next_row(&list, row.index());
        Some((list, next))
    }

    /// Keeps all as it is after a drop until the list of the row that was dragged is filled again,
    /// for lists that show a change only once it is stored. Without a change, the row comes back.
    pub fn hold(&self) {
        self.0.held.set(true);
    }

    /// The drag is over: the row is there again.
    pub fn over(&self) {
        let held = self.0.held.take();
        let row = self.taken().filter(|row| row.parent().is_some());
        let Some(row) = row.filter(|_| held) else {
            self.end();
            return;
        };
        let ends = |room: &Self| {
            // Only for this drag, not for the next one.
            let (room, row) = (room.clone(), row.downgrade());
            move || {
                if room
                    .taken()
                    .is_some_and(|taken| Some(taken) == row.upgrade())
                {
                    room.end();
                }
            }
        };
        let end = ends(self);
        let end = Rc::new(end);
        row.connect_parent_notify(move |_| {
            // Not while the list is filled.
            let end = Rc::clone(&end);
            glib::idle_add_local_full(glib::Priority::HIGH, move || {
                end();
                glib::ControlFlow::Break
            });
        });
        glib::timeout_add_local_once(PATIENCE, ends(self));
    }

    /// All is at once as it was before the drag, but for what the drop changed.
    fn end(&self) {
        for space in self.spaces() {
            take_out(&space);
        }
        if let Some(row) = self.taken() {
            row.set_visible(true);
        }
        self.0.taken.replace(None);
    }
}

/// The row that is seen at `index` of `list` or after it, other than a room.
fn next_row(list: &gtk::ListBox, index: i32) -> Option<gtk::ListBoxRow> {
    let mut index = index;
    while let Some(row) = list.row_at_index(index) {
        if row.is_visible() && !row.has_css_class("st-room") {
            return Some(row);
        }
        index += 1;
    }
    None
}
