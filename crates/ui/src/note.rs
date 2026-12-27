// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The place for a short note over the bottom of a page, which says what a click did and offers to
//! take it back. It stays ten seconds, is announced to screen readers, and its button or Ctrl+Z
//! takes the change back. A new note replaces the one before.

use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::message::Kind;

/// How long a note stays.
const SHOWN: Duration = Duration::from_secs(10);

mod imp {
    use std::cell::RefCell;
    use std::rc::Rc;

    use crate::Message;
    use crate::message::{Kind, Placement};
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    pub struct NotePlace {
        pub message: Message,
        pub button: gtk::Button,
        pub undo: RefCell<Option<Rc<dyn Fn()>>>,
        pub timer: RefCell<Option<glib::SourceId>>,
    }

    impl Default for NotePlace {
        fn default() -> Self {
            Self {
                message: Message::new(Kind::Plain, Placement::Note, ""),
                button: gtk::Button::default(),
                undo: RefCell::default(),
                timer: RefCell::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for NotePlace {
        const NAME: &'static str = "StNotePlace";
        type Type = super::NotePlace;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for NotePlace {
        fn constructed(&self) {
            self.parent_constructed();
            let place = self.obj();
            self.button.connect_clicked(glib::clone!(
                #[weak]
                place,
                move |_| {
                    place.undo();
                }
            ));
            self.message.add_button(&self.button);
            self.message.connect_dismissed(glib::clone!(
                #[weak]
                place,
                move |_| place.close()
            ));
            self.message.set_halign(gtk::Align::Center);
            self.message.set_valign(gtk::Align::End);
            place.add_shortcut();
        }

        fn dispose(&self) {
            if let Some(timer) = self.timer.take() {
                timer.remove();
            }
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for NotePlace {}
}

glib::wrapper! {
    /// A page with the place for its note, over its bottom.
    pub struct NotePlace(ObjectSubclass<imp::NotePlace>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl NotePlace {
    /// Over the bottom of `page`. The buttons that take the change back and that close the note are
    /// named `undo` and `dismiss`.
    pub fn new(page: &impl IsA<gtk::Widget>, undo: &str, dismiss: &str) -> Self {
        let place: Self = glib::Object::new();
        place.imp().button.set_label(undo);
        place.imp().message.set_closable(dismiss);
        let overlay = gtk::Overlay::new();
        overlay.set_child(Some(page));
        overlay.add_overlay(&place.imp().message);
        overlay.set_parent(&place);
        place
    }

    /// The place around `widget`, on a page.
    pub fn around(widget: &impl IsA<gtk::Widget>) -> Option<Self> {
        widget.ancestor(Self::static_type()).and_downcast()
    }

    /// Says `text` for a while; `undo` takes back what it says.
    pub fn show(&self, text: &str, undo: Rc<dyn Fn()>) {
        let imp = self.imp();
        imp.undo.replace(Some(undo));
        imp.message.say(Kind::Plain, text);
        let timer = glib::timeout_add_local_once(
            SHOWN,
            glib::clone!(
                #[weak(rename_to = place)]
                self,
                move || {
                    // The timer ends with this call.
                    place.imp().timer.take();
                    place.close();
                }
            ),
        );
        if let Some(old) = imp.timer.replace(Some(timer)) {
            old.remove();
        }
    }

    /// Takes the note away; its change stays.
    pub fn close(&self) {
        let imp = self.imp();
        if let Some(timer) = imp.timer.take() {
            timer.remove();
        }
        imp.undo.take();
        imp.message.set_open(false);
    }

    /// Takes the change of the note back, and the note away. Says whether there was one.
    fn undo(&self) -> bool {
        let undo = self.imp().undo.take();
        self.close();
        undo.map(|undo| undo()).is_some()
    }

    /// Ctrl+Z, wherever the focus is in the window, but not while a text is typed: there it takes
    /// back what was typed.
    fn add_shortcut(&self) {
        let shortcuts = gtk::ShortcutController::new();
        shortcuts.set_scope(gtk::ShortcutScope::Global);
        // Before a part of the page takes its own last change back.
        shortcuts.set_propagation_phase(gtk::PropagationPhase::Capture);
        shortcuts.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string("<Control>z"),
            Some(gtk::CallbackAction::new(|place, _| {
                let types = place
                    .root()
                    .and_then(|root| root.focus())
                    .is_some_and(|focus| focus.is::<gtk::Text>() || focus.is::<gtk::TextView>());
                let place = place.downcast_ref::<Self>().filter(|_| !types);
                if place.is_some_and(Self::undo) {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            })),
        ));
        self.add_controller(shortcuts);
    }
}
