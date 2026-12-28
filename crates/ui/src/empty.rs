// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What stands where there is nothing to show: a large icon, what is missing, what to do about it,
//! and below that a button or a command.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    #[derive(Debug)]
    pub struct Empty {
        pub icon: gtk::Image,
        pub title: gtk::Label,
        pub text: gtk::Label,
    }

    impl Default for Empty {
        fn default() -> Self {
            Self {
                // The title says it all.
                icon: gtk::Image::builder()
                    .accessible_role(gtk::AccessibleRole::Presentation)
                    .build(),
                title: gtk::Label::builder()
                    .accessible_role(gtk::AccessibleRole::Heading)
                    .build(),
                text: gtk::Label::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Empty {
        const NAME: &'static str = "StEmpty";
        type Type = super::Empty;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-empty");
            klass.set_layout_manager_type::<gtk::BoxLayout>();
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }
    }

    impl ObjectImpl for Empty {
        fn constructed(&self) {
            self.parent_constructed();
            let empty = self.obj();
            if let Some(layout) = empty.layout_manager().and_downcast::<gtk::BoxLayout>() {
                layout.set_orientation(gtk::Orientation::Vertical);
            }
            empty.set_valign(gtk::Align::Start);
            self.title.add_css_class("st-empty-title");
            self.text.add_css_class("st-dim");
            self.icon.set_parent(&*empty);
            for label in [&self.title, &self.text] {
                label.set_justify(gtk::Justification::Center);
                label.set_wrap(true);
                label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
                label.set_parent(&*empty);
            }
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Empty {}
}

glib::wrapper! {
    /// The icon with the texts below it. In CSS it is `st-empty`, with `.failed` if something went
    /// wrong.
    pub struct Empty(ObjectSubclass<imp::Empty>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Empty {
    /// `title` below the icon `icon`. The [`text`](Self::text) is empty.
    pub fn new(icon: &str, title: &str) -> Self {
        let empty = Self::default();
        empty.set(icon, title);
        empty
    }

    /// The same for something that can't be shown because it failed, with the sign of an error.
    pub fn failed(title: &str) -> Self {
        let empty = Self::new("dialog-error-symbolic", title);
        empty.add_css_class("failed");
        empty
    }

    /// The same for something that is still read, with the ring in the place of the icon.
    pub fn loading(title: &str) -> Self {
        let empty = Self::new("", title);
        let ring = crate::Busy::default();
        ring.set_halign(gtk::Align::Center);
        empty.imp().icon.set_visible(false);
        ring.insert_before(&empty, Some(&empty.imp().title));
        empty
    }

    /// Shows another icon and title.
    pub fn set(&self, icon: &str, title: &str) {
        self.imp().icon.set_icon_name(Some(icon));
        self.imp().title.set_text(title);
    }

    /// The name of its icon.
    pub fn icon(&self) -> Option<glib::GString> {
        self.imp().icon.icon_name()
    }

    /// What to do about it, or why it is so.
    pub fn text(&self) -> &gtk::Label {
        &self.imp().text
    }

    /// Adds `widget`, such as a button, below the texts.
    pub fn append(&self, widget: &impl IsA<gtk::Widget>) {
        widget.set_parent(self);
    }
}

impl Default for Empty {
    fn default() -> Self {
        glib::Object::new()
    }
}
