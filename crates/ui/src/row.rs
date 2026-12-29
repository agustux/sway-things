// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The row of a setting: its name with small buttons beside it, what it does, the line of a config
//! file and a note below, badges, and its control at the end. On a narrow row the control moves
//! below the texts. Below them there is room for more, such as a command to copy, and what goes
//! wrong unfolds below all of it.
//!
//! A thing in a list, such as a device or an app, is a row as well ([`Row::item`]): with its icon
//! in front, and one line for its name and one for its state, which are cut off instead of wrapped.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::Message;
use crate::message::Kind;
use crate::row_layout::RowLayout;

mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use crate::Message;
    use crate::message::{Kind, Placement};
    use crate::row_layout::RowLayout;

    #[derive(Debug)]
    pub struct Row {
        pub title: gtk::Label,
        /// The title and the buttons beside it.
        pub head: gtk::Box,
        pub hint: gtk::Label,
        pub directive: gtk::Label,
        pub note: gtk::Label,
        pub badges: gtk::Box,
        /// The labels below each other.
        pub texts: gtk::Box,
        /// What stands in front of the texts.
        pub lead: gtk::Box,
        pub controls: gtk::Box,
        /// The texts beside the controls.
        pub line: gtk::Box,
        /// More below the texts and the controls, over the whole width.
        pub below: gtk::Box,
        pub layout: RowLayout,
        pub problem: Message,
    }

    impl Default for Row {
        fn default() -> Self {
            Self {
                title: gtk::Label::default(),
                head: gtk::Box::new(gtk::Orientation::Horizontal, 4),
                hint: gtk::Label::default(),
                directive: gtk::Label::default(),
                note: gtk::Label::default(),
                badges: gtk::Box::new(gtk::Orientation::Horizontal, 6),
                texts: gtk::Box::new(gtk::Orientation::Vertical, 3),
                lead: gtk::Box::new(gtk::Orientation::Horizontal, 12),
                controls: gtk::Box::new(gtk::Orientation::Horizontal, 12),
                line: gtk::Box::default(),
                below: gtk::Box::new(gtk::Orientation::Vertical, 6),
                layout: RowLayout::default(),
                problem: Message::new(Kind::Error, Placement::Row, ""),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Row {
        const NAME: &'static str = "StRow";
        type Type = super::Row;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-row");
            klass.set_layout_manager_type::<gtk::BoxLayout>();
        }
    }

    impl ObjectImpl for Row {
        fn constructed(&self) {
            self.parent_constructed();
            let row = self.obj();
            row.layout_manager()
                .and_downcast::<gtk::BoxLayout>()
                .into_iter()
                .for_each(|layout| layout.set_orientation(gtk::Orientation::Vertical));
            for (label, class) in [
                (&self.title, "st-row-title"),
                (&self.hint, "st-dim"),
                (&self.directive, "st-directive"),
                (&self.note, "st-row-note"),
            ] {
                label.add_css_class(class);
                label.set_xalign(0.0);
                label.set_wrap(true);
                label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            }
            self.note.add_css_class("st-dim");
            self.head.add_css_class("st-row-head");
            self.head.set_halign(gtk::Align::Start);
            self.title.set_margin_end(4);
            self.head.append(&self.title);
            self.badges.set_halign(gtk::Align::Start);
            self.controls.set_valign(gtk::Align::Center);
            let texts = &self.texts;
            texts.set_hexpand(true);
            texts.set_valign(gtk::Align::Center);
            texts.append(&self.head);
            for label in [&self.hint, &self.directive, &self.note] {
                // Without a text it takes no room, also when it is told later.
                label
                    .bind_property("label", label, "visible")
                    .transform_to(|_, text: String| Some(!text.is_empty()))
                    .sync_create()
                    .build();
                texts.append(label);
            }
            self.badges.set_visible(false);
            texts.append(&self.badges);
            self.line.set_layout_manager(Some(self.layout.clone()));
            self.lead.set_valign(gtk::Align::Center);
            self.lead.set_visible(false);
            let start = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            start.append(&self.lead);
            start.append(texts);
            self.line.append(&start);
            self.line.append(&self.controls);
            self.line.set_parent(&*row);
            self.below.add_css_class("st-row-below");
            self.below.set_visible(false);
            self.below.set_parent(&*row);
            self.problem.set_parent(&*row);
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Row {}
}

glib::wrapper! {
    /// The row. In CSS it is `st-row`, its line of the title `.st-row-head` and a button there
    /// `.st-row-action`.
    pub struct Row(ObjectSubclass<imp::Row>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Row {
    /// A row named `title`.
    pub fn new(title: &str) -> Self {
        let row = Self::default();
        row.title().set_text(title);
        row
    }

    /// A row for a thing in a list, named `title`. Its texts keep to one line each and are cut off
    /// on a narrow row, its badges stand beside the name, and its controls never move below.
    pub fn item(title: &str) -> Self {
        let row = Self::new(title);
        let parts = row.imp();
        for label in [&parts.title, &parts.hint] {
            label.set_wrap(false);
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        }
        parts.head.remove_css_class("st-row-head");
        parts.texts.remove(&parts.badges);
        parts.head.append(&parts.badges);
        parts.layout.set_spacing(12, 8);
        parts.layout.set_always_beside(true);
        row
    }

    /// Puts `part` in front of the texts, such as the icon of a device.
    pub fn add_lead(&self, part: &impl IsA<gtk::Widget>) {
        part.set_valign(gtk::Align::Center);
        self.imp().lead.append(part);
        self.imp().lead.set_visible(true);
    }

    /// Adds `line` below the texts, for more than a text says.
    pub fn add_line(&self, line: &impl IsA<gtk::Widget>) {
        self.imp().texts.append(line);
    }

    /// Its name.
    pub fn title(&self) -> &gtk::Label {
        &self.imp().title
    }

    /// What it does, hidden while nothing is said there.
    pub fn hint(&self) -> &gtk::Label {
        &self.imp().hint
    }

    /// The line of a config file it stands for, hidden while nothing is said there.
    pub fn directive(&self) -> &gtk::Label {
        &self.imp().directive
    }

    /// Where its value comes from, or why it can't be changed, hidden while nothing is said there.
    pub fn note(&self) -> &gtk::Label {
        &self.imp().note
    }

    /// Shows `text` in the label `part` of this row, or hides the label without a text.
    pub fn say(part: &gtk::Label, text: &str) {
        part.set_text(text);
        part.set_visible(!text.is_empty());
    }

    /// Adds a small button beside the title. It appears there without moving the control, which
    /// the user may be dragging, and without making the row higher.
    pub fn add_action(&self, button: &impl IsA<gtk::Widget>) {
        button.set_valign(gtk::Align::Center);
        button.add_css_class("flat");
        button.add_css_class("st-row-action");
        crate::fades_in(button);
        self.imp().head.append(button);
    }

    /// Shows `badges` below the texts, or beside the name of an [item](Self::item), in place of
    /// those before.
    pub fn set_badges(&self, badges: &[gtk::Widget]) {
        let place = &self.imp().badges;
        while let Some(old) = place.first_child() {
            place.remove(&old);
        }
        for badge in badges {
            place.append(badge);
        }
        place.set_visible(!badges.is_empty());
    }

    /// The badges it shows.
    pub fn badges(&self) -> Vec<gtk::Widget> {
        let first = self.imp().badges.first_child();
        std::iter::successors(first, WidgetExt::next_sibling).collect()
    }

    /// Shows `parts` below the texts and the controls, over the whole width, in place of those
    /// before, such as the command that installs what it needs.
    pub fn set_below(&self, parts: &[gtk::Widget]) {
        let place = &self.imp().below;
        while let Some(old) = place.first_child() {
            place.remove(&old);
        }
        for part in parts {
            place.append(part);
        }
        place.set_visible(!parts.is_empty());
    }

    /// The place of its controls, at the end.
    pub fn controls(&self) -> &gtk::Box {
        &self.imp().controls
    }

    /// Lets the controls grow `growth` pixels beyond their minimum, such as a slider.
    pub fn set_growth(&self, growth: i32) {
        self.imp().layout.set_growth(growth);
    }

    /// The narrowest it can be with its controls beside its texts, in pixels.
    pub fn beside_width(&self) -> i32 {
        let parts = self.imp();
        RowLayout::beside_width(&parts.layout, &parts.line)
    }

    /// Says below the row what went wrong, or folds it away with `None`: another try begins.
    pub fn set_problem(&self, text: Option<&str>) {
        let problem = self.problem();
        match text {
            Some(text) => problem.say(Kind::Error, text),
            None => problem.set_open(false),
        }
    }

    /// The message below the row, for its button to close it and what it is about.
    pub fn problem(&self) -> &Message {
        &self.imp().problem
    }
}

impl Default for Row {
    fn default() -> Self {
        glib::Object::new()
    }
}
