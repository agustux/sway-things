// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The row of settings that belong together, such as the colors of a window: what they are called,
//! the line of a config file they share, their values, and an arrow. It is a button that unfolds
//! their rows below it.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use sway_things_core::command::Color;

use crate::{Swatch, Unfold};

mod imp {
    use std::cell::{OnceCell, RefCell};

    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use crate::glyph::Shape;
    use crate::{Glyph, Swatch, Unfold};

    #[derive(Debug)]
    pub struct Group {
        pub button: gtk::Button,
        pub title: gtk::Label,
        pub directive: gtk::Label,
        pub values: gtk::Label,
        pub colors: gtk::Box,
        pub swatches: RefCell<Vec<Swatch>>,
        pub arrow: Glyph,
        pub rows: gtk::Box,
        pub unfold: OnceCell<Unfold>,
    }

    impl Default for Group {
        fn default() -> Self {
            Self {
                button: gtk::Button::default(),
                title: gtk::Label::default(),
                directive: gtk::Label::default(),
                values: gtk::Label::default(),
                colors: gtk::Box::new(gtk::Orientation::Horizontal, 4),
                swatches: RefCell::default(),
                arrow: Glyph::new(Shape::Chevron, 0.0),
                rows: gtk::Box::new(gtk::Orientation::Vertical, 0),
                unfold: OnceCell::new(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Group {
        const NAME: &'static str = "StGroup";
        type Type = super::Group;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-group");
            klass.set_layout_manager_type::<gtk::BoxLayout>();
        }
    }

    impl ObjectImpl for Group {
        fn constructed(&self) {
            self.parent_constructed();
            let group = self.obj();
            if let Some(layout) = group.layout_manager().and_downcast::<gtk::BoxLayout>() {
                layout.set_orientation(gtk::Orientation::Vertical);
            }
            self.title.add_css_class("st-row-title");
            self.directive.add_css_class("st-directive");
            self.directive.set_visible(false);
            let texts = gtk::Box::new(gtk::Orientation::Vertical, 3);
            texts.set_hexpand(true);
            for label in [&self.title, &self.directive] {
                label.set_xalign(0.0);
                label.set_wrap(true);
                label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
                texts.append(label);
            }
            self.values.add_css_class("st-dim");
            // Several values with their names are long: they take more lines in a narrow window.
            self.values.set_wrap(true);
            self.values.set_xalign(1.0);
            self.values.set_justify(gtk::Justification::Right);
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            for part in [
                texts.upcast_ref::<gtk::Widget>(),
                self.values.upcast_ref(),
                self.colors.upcast_ref(),
                self.arrow.upcast_ref(),
            ] {
                part.set_valign(gtk::Align::Center);
                line.append(part);
            }
            self.button.set_child(Some(&line));
            self.button.add_css_class("flat");
            self.button
                .update_state(&[gtk::accessible::State::Expanded(Some(false))]);
            self.button.connect_clicked(glib::clone!(
                #[weak]
                group,
                move |_| group.set_open(!group.is_open())
            ));
            self.button.set_parent(&*group);
            self.unfold
                .get_or_init(|| Unfold::new(&self.rows))
                .set_parent(&*group);
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Group {}
}

glib::wrapper! {
    /// The row with the rows below it. In CSS it is `st-group`, and each of its rows is in a
    /// `.st-member`.
    pub struct Group(ObjectSubclass<imp::Group>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Group {
    /// `rows` below a row named `title`, folded away.
    pub fn new(title: &str, rows: &[gtk::Widget]) -> Self {
        let group: Self = glib::Object::new();
        let parts = group.imp();
        parts.title.set_text(title);
        parts
            .button
            .update_property(&[gtk::accessible::Property::Label(title)]);
        for row in rows {
            let member = gtk::Box::new(gtk::Orientation::Vertical, 0);
            member.add_css_class("st-member");
            member.append(row);
            parts.rows.append(&member);
        }
        group
    }

    /// The button that unfolds it, which takes the focus.
    pub fn button(&self) -> &gtk::Button {
        &self.imp().button
    }

    /// Shows the line of a config file that its settings share, or hides it.
    pub fn set_directive(&self, line: Option<&str>) {
        crate::Row::say(&self.imp().directive, line.unwrap_or_default());
    }

    /// The line it shows, if any.
    pub fn directive(&self) -> Option<String> {
        let line = &self.imp().directive;
        line.is_visible().then(|| line.text().to_string())
    }

    /// Shows the values of its rows as a text at the end.
    pub fn set_values(&self, values: &str) {
        self.imp().values.set_text(values);
    }

    /// Shows the values of its rows as samples at the end, each with its color and a tooltip.
    pub fn set_colors(&self, colors: &[(Color, String)]) {
        let parts = self.imp();
        let mut swatches = parts.swatches.borrow_mut();
        while swatches.len() > colors.len() {
            if let Some(swatch) = swatches.pop() {
                parts.colors.remove(&swatch);
            }
        }
        for (index, (color, name)) in colors.iter().enumerate() {
            if index == swatches.len() {
                let swatch = Swatch::new(*color);
                parts.colors.append(&swatch);
                swatches.push(swatch);
            }
            swatches[index].set_color(*color);
            swatches[index].set_tooltip_text(Some(name));
        }
    }

    /// The colors of the samples.
    pub fn colors(&self) -> Vec<Color> {
        self.imp()
            .swatches
            .borrow()
            .iter()
            .map(Swatch::shows)
            .collect()
    }

    /// Whether its rows are shown.
    pub fn is_open(&self) -> bool {
        self.imp().unfold.get().is_some_and(Unfold::is_open)
    }

    /// Unfolds its rows or folds them away.
    pub fn set_open(&self, open: bool) {
        let parts = self.imp();
        if let Some(unfold) = parts.unfold.get() {
            unfold.set_open(open);
        }
        parts.arrow.set_level(if open { 1.0 } else { 0.0 });
        parts
            .button
            .update_state(&[gtk::accessible::State::Expanded(Some(open))]);
    }

    /// Unfolds its rows at once, for one of them that is shown next.
    pub fn open_at_once(&self) {
        self.set_open(true);
        if let Some(unfold) = self.imp().unfold.get() {
            unfold.arrive();
        }
    }
}
