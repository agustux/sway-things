// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A button with an arrow that turns: to do something again, such as a search, or to take a change
//! back. The arrow turns around once with each click, and goes on as long as the work does. It is
//! the same button with and without a text.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::glyph::Shape;
use crate::swap::Way;

mod imp {
    use std::cell::Cell;

    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use crate::glyph::{Glyph, Shape};
    use crate::swap::Swap;

    pub struct TurnButton {
        pub glyph: Glyph,
        pub text: Swap,
        pub works: Cell<bool>,
        /// Whether it is there, or only finishes its turn.
        pub stays: Cell<bool>,
    }

    impl Default for TurnButton {
        fn default() -> Self {
            Self {
                glyph: Glyph::new(Shape::Reload, 0.0),
                text: Swap::default(),
                works: Cell::default(),
                stays: Cell::new(true),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TurnButton {
        const NAME: &'static str = "StTurnButton";
        type Type = super::TurnButton;
        type ParentType = gtk::Button;
    }

    impl ObjectImpl for TurnButton {
        fn constructed(&self) {
            self.parent_constructed();
            let button = self.obj();
            self.text.set_visible(false);
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            content.add_css_class("st-turn");
            content.set_halign(gtk::Align::Center);
            content.append(&self.glyph);
            content.append(&self.text);
            button.set_child(Some(&content));
            button.add_css_class("image-button");
            // What it does may take it away. With the focus on it, the page would scroll to where
            // the focus goes next.
            button.set_focus_on_click(false);
        }
    }

    impl WidgetImpl for TurnButton {
        fn unmap(&self) {
            self.parent_unmap();
            self.settle();
        }
    }

    impl ButtonImpl for TurnButton {
        fn clicked(&self) {
            if !self.works.get() {
                self.glyph.turn();
            }
            self.parent_clicked();
        }
    }

    impl TurnButton {
        /// Goes away at once if it was about to.
        pub fn settle(&self) {
            let button = self.obj();
            button.remove_css_class("st-leaves");
            if !self.stays.get() {
                button.set_visible(false);
            }
        }
    }
}

glib::wrapper! {
    /// The button. In CSS it is a `button` with an `st-glyph` in it.
    pub struct TurnButton(ObjectSubclass<imp::TurnButton>)
        @extends gtk::Button, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for TurnButton {
    /// A button that does something again, without a text.
    fn default() -> Self {
        glib::Object::new()
    }
}

impl TurnButton {
    /// A button that does something again, with `text`.
    pub fn again(text: &str) -> Self {
        let button = Self::default();
        button.set_text(text);
        button
    }

    /// A button that takes something back, without a text.
    pub fn back() -> Self {
        let button = Self::default();
        button.set_takes_back();
        button
    }

    /// Has its arrow point and turn back.
    pub fn set_takes_back(&self) {
        self.imp().glyph.set_shape(Shape::Reset);
    }

    /// Shows `text` beside the arrow, or none if it is empty.
    pub fn set_text(&self, text: &str) {
        let imp = self.imp();
        if imp.text.text() != text {
            imp.text.show_text(text, None, Way::Fade);
        }
        imp.text.set_visible(!text.is_empty());
        if text.is_empty() {
            self.add_css_class("image-button");
        } else {
            self.remove_css_class("image-button");
            self.update_property(&[gtk::accessible::Property::Label(text)]);
        }
    }

    /// The text beside the arrow.
    pub fn text(&self) -> glib::GString {
        self.imp().text.text()
    }

    /// Lets the arrow turn as long as the work goes on. After that it finishes its turn.
    pub fn set_works(&self, works: bool) {
        self.imp().works.set(works);
        self.imp().glyph.set_spins(works);
    }

    /// Whether the work goes on.
    pub fn works(&self) -> bool {
        self.imp().works.get()
    }

    /// Shows the button, or lets it fade away with the end of its turn.
    pub fn set_there(&self, there: bool) {
        let imp = self.imp();
        imp.stays.set(there);
        if there {
            self.remove_css_class("st-leaves");
            self.set_visible(true);
            return;
        }
        if !self.is_mapped() || !imp.glyph.is_moving() {
            imp.settle();
            return;
        }
        if self.has_css_class("st-leaves") {
            return;
        }
        self.add_css_class("st-leaves");
        self.add_tick_callback(|button, _| {
            let imp = button.imp();
            if imp.stays.get() {
                return glib::ControlFlow::Break;
            }
            if imp.glyph.is_moving() {
                return glib::ControlFlow::Continue;
            }
            imp.settle();
            glib::ControlFlow::Break
        });
    }

    /// Whether it is there, and not just about to go.
    pub fn is_there(&self) -> bool {
        self.imp().stays.get() && self.get_visible()
    }
}
