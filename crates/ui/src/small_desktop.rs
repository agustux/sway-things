// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A small desktop with the notification panel on it, drawn as it is set up: it slides in from its
//! side, its further buttons fold out, and it closes with a click beside it.
//!
//! The notifications, the song and the sliders on it are samples, and its switches do nothing. Only what opens, closes and
//! folds works, so nobody takes it for the real panel.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};
use sway_things_core::theme::Rgb;

use crate::Unfold;

/// The side of the desktop the panel is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// At the left
    Left,
    /// In the middle, from above
    Top,
    /// In the middle, from below
    Bottom,
    /// At the right
    #[default]
    Right,
}

/// A button of the panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelButton {
    /// The name of its icon, if it has one.
    pub icon: Option<&'static str>,
    /// What is written on it.
    pub name: String,
    /// Whether it looks switched on.
    pub on: bool,
}

/// A part of the panel, one below the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelPart {
    /// The buttons, and those that fold out
    Buttons,
    /// The title, with a button that clears the notifications
    Title,
    /// The switch that holds notifications back
    Quiet,
    /// What plays
    Player,
    /// A slider for the volume
    Volume,
    /// A slider for the brightness
    Brightness,
    /// The notifications
    Notifications,
}

/// The colors of the panel, as those of the daemon's stylesheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanelColors {
    /// Behind everything
    pub background: Rgb,
    /// The text
    pub text: Rgb,
    /// Behind a button that is on
    pub highlight: Rgb,
}

/// What the panel is like.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelLook {
    /// Where it is.
    pub side: Side,
    /// Whether it slides, or is there and gone at once.
    pub slides: bool,
    /// How wide it is, in pixels of the picture, as far as the desktop has room.
    pub width: i32,
    /// What is on it, from the top.
    pub parts: Vec<PanelPart>,
    /// The buttons that always show, four beside each other.
    pub first: Vec<PanelButton>,
    /// Those that fold out, one below the other.
    pub more: Vec<PanelButton>,
    /// Its colors.
    pub colors: PanelColors,
    /// How round its corners are, in pixels.
    pub corners: u32,
}

/// The texts on it, in the language of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelTexts {
    /// The name of the bell in the bar.
    pub bell: String,
    /// The button that folds the others out.
    pub more: String,
    /// The title above the notifications.
    pub title: String,
    /// The button beside the title.
    pub clear: String,
    /// The switch that holds notifications back.
    pub quiet: String,
    /// The song that plays, and who plays it.
    pub song: (String, String),
    /// The samples: title and text.
    pub notifications: Vec<(String, String)>,
}

/// How many buttons are beside each other.
const COLUMNS: i32 = 4;

mod imp {
    use std::cell::{Cell, OnceCell, RefCell};
    use std::rc::Rc;
    use std::time::Duration;

    use gtk::prelude::*;
    use gtk::subclass::prelude::*;
    use gtk::{glib, graphene, gsk};

    use super::Side;
    use crate::motion::{self, Spring, Ticker};

    /// The height of the desktop, and the least and the usual width.
    const HIGH: i32 = 380;
    const LEAST: i32 = 280;
    const WIDE: i32 = 560;
    /// The space between the panel and the edge of the desktop.
    const GAP: i32 = 8;
    /// How far a panel in the middle moves while it fades.
    const SHORT: f64 = 30.0;
    /// The narrowest panel its buttons fit on.
    const NARROW: i32 = 200;

    type Told = Rc<dyn Fn(bool)>;

    pub struct SmallDesktop {
        pub bar: gtk::Box,
        /// Two windows beside each other, as sway tiles them.
        pub windows: [gtk::Box; 2],
        pub panel: gtk::ScrolledWindow,
        pub inside: gtk::Box,
        pub unfold: RefCell<Option<crate::Unfold>>,
        pub texts: OnceCell<super::PanelTexts>,
        pub look: RefCell<Option<super::PanelLook>>,
        pub provider: gtk::CssProvider,
        pub told: RefCell<Option<Told>>,
        pub open: Cell<bool>,
        pub side: Cell<Side>,
        pub slides: Cell<bool>,
        pub wide: Cell<i32>,
        /// How much of the way the panel is in, from 0 to 1.
        way: Cell<Spring>,
        pub ticker: Ticker,
    }

    impl Default for SmallDesktop {
        fn default() -> Self {
            Self {
                bar: gtk::Box::new(gtk::Orientation::Horizontal, 0),
                windows: std::array::from_fn(|_| gtk::Box::new(gtk::Orientation::Vertical, 8)),
                panel: gtk::ScrolledWindow::new(),
                inside: gtk::Box::new(gtk::Orientation::Vertical, 0),
                unfold: RefCell::default(),
                texts: OnceCell::new(),
                look: RefCell::default(),
                provider: gtk::CssProvider::new(),
                told: RefCell::default(),
                open: Cell::default(),
                side: Cell::default(),
                slides: Cell::default(),
                wide: Cell::default(),
                way: Cell::new(Spring::new(0.0, motion::MOVE)),
                ticker: Ticker::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SmallDesktop {
        const NAME: &'static str = "StSmallDesktop";
        type Type = super::SmallDesktop;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("st-small-desktop");
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }
    }

    impl ObjectImpl for SmallDesktop {
        fn constructed(&self) {
            self.parent_constructed();
            let desktop = self.obj();
            desktop.set_overflow(gtk::Overflow::Hidden);
            // Before the desktop is in a window: GTK doesn't style a widget again for a
            // stylesheet that comes while it is realized.
            gtk::style_context_add_provider_for_display(
                &desktop.display(),
                &self.provider,
                crate::style::PRIORITY,
            );
            for window in &self.windows {
                window.set_parent(&*desktop);
            }
            self.bar.set_parent(&*desktop);
            self.panel.set_child(Some(&self.inside));
            self.panel
                .set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
            self.panel.set_parent(&*desktop);
            self.panel.set_child_visible(false);
        }

        fn dispose(&self) {
            gtk::style_context_remove_provider_for_display(&self.obj().display(), &self.provider);
            for window in &self.windows {
                window.unparent();
            }
            self.bar.unparent();
            self.panel.unparent();
        }
    }

    impl WidgetImpl for SmallDesktop {
        fn unmap(&self) {
            self.arrive();
            self.parent_unmap();
        }

        fn measure(&self, orientation: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            if orientation == gtk::Orientation::Horizontal {
                (LEAST, WIDE, -1, -1)
            } else {
                (HIGH, HIGH, -1, -1)
            }
        }

        #[expect(
            clippy::cast_possible_truncation,
            reason = "places in a widget of a few hundred pixels"
        )]
        fn size_allocate(&self, width: i32, height: i32, _: i32) {
            let place = |x: f64, y: f64| {
                let point = graphene::Point::new(x as f32, y as f32);
                Some(gsk::Transform::new().translate(&point))
            };
            let bar = self.bar.measure(gtk::Orientation::Vertical, width).1;
            self.bar.allocate(width, bar, -1, None);
            let free = height - bar;
            let wide = self.wide.get().max(NARROW).min(width - 2 * GAP);
            let high = free - 2 * GAP;
            let side = self.side.get();
            // The windows fill the desktop, and the panel lies over them.
            let each = (width - 3 * GAP) / 2;
            for (window, left) in self.windows.iter().zip([GAP, width - GAP - each]) {
                let least = window.measure(gtk::Orientation::Horizontal, -1).0;
                let at = place(f64::from(left), f64::from(bar + GAP));
                window.allocate(each.max(least), high, -1, at);
            }

            let away = 1.0 - self.way.get().value();
            // Off the edge of the desktop, or a little up or down.
            let (far, middle) = (f64::from(wide + 2 * GAP), f64::from((width - wide) / 2));
            let (x, y) = match side {
                Side::Left => (f64::from(GAP) - away * far, 0.0),
                Side::Right => (f64::from(width - wide - GAP) + away * far, 0.0),
                Side::Top => (middle, -away * SHORT),
                Side::Bottom => (middle, away * SHORT),
            };
            let place = place(x, y + f64::from(bar + GAP));
            self.panel.allocate(wide, high, -1, place);
        }

        /// The bar is above the panel, as on the real desktop.
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let desktop = self.obj();
            for window in &self.windows {
                desktop.snapshot_child(window, snapshot);
            }
            if self.panel.is_child_visible() {
                let fades = matches!(self.side.get(), Side::Top | Side::Bottom);
                snapshot.push_opacity(if fades { self.way.get().value() } else { 1.0 });
                desktop.snapshot_child(&self.panel, snapshot);
                snapshot.pop();
            }
            desktop.snapshot_child(&self.bar, snapshot);
        }
    }

    impl SmallDesktop {
        /// Sends the panel in or out, or puts it there if it doesn't slide.
        pub fn go(&self) {
            let desktop = self.obj();
            let open = self.open.get();
            if open {
                self.panel.set_child_visible(true);
            }
            if !self.slides.get() || !desktop.is_mapped() || !motion::enabled(&*desktop) {
                self.arrive();
                return;
            }
            let mut way = self.way.get();
            way.aim(if open { 1.0 } else { 0.0 });
            self.way.set(way);
            self.ticker
                .run(&*desktop, |desktop, passed| desktop.imp().frame(passed));
        }

        fn frame(&self, passed: Duration) -> glib::ControlFlow {
            let mut way = self.way.get();
            way.step(passed);
            self.way.set(way);
            if way.at_rest() {
                self.arrive();
                return glib::ControlFlow::Break;
            }
            self.obj().queue_allocate();
            glib::ControlFlow::Continue
        }

        /// The panel is where it goes.
        fn arrive(&self) {
            let open = self.open.get();
            let mut way = self.way.get();
            way.jump(if open { 1.0 } else { 0.0 });
            self.way.set(way);
            self.panel.set_child_visible(open);
            self.obj().queue_allocate();
        }
    }
}

glib::wrapper! {
    /// The desktop. In CSS it is `st-small-desktop`, with `.bar`, `.window` and `.panel` in it.
    pub struct SmallDesktop(ObjectSubclass<imp::SmallDesktop>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SmallDesktop {
    /// A desktop with the panel closed. `time` is what its bar says.
    pub fn new(time: &str, texts: PanelTexts, look: &PanelLook) -> Self {
        let desktop: Self = glib::Object::new();
        let imp = desktop.imp();
        desktop.add_css_class(&fresh_class());
        imp.panel.add_css_class("panel");
        imp.inside.add_css_class("inside");
        for (window, lines) in imp.windows.iter().zip([[0, 0, 0, 90], [40, 0, 70, 0]]) {
            window.add_css_class("window");
            for shorter in lines {
                let line = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                line.add_css_class("line");
                line.set_margin_end(shorter);
                window.append(&line);
            }
        }
        imp.bar.add_css_class("bar");
        let label = gtk::Label::new(Some(time));
        label.set_hexpand(true);
        label.set_xalign(0.0);
        imp.bar.append(&label);
        let bell = gtk::Button::from_icon_name("preferences-system-notifications-symbolic");
        bell.update_property(&[gtk::accessible::Property::Label(&texts.bell)]);
        bell.connect_clicked(glib::clone!(
            #[weak]
            desktop,
            move |_| desktop.ask(!desktop.is_open())
        ));
        imp.bar.append(&bell);
        // The cell is empty: this is the only place that fills it.
        if imp.texts.set(texts).is_err() {
            return desktop;
        }
        desktop.show_look(look);
        desktop.close_beside();
        desktop
    }

    /// Draws the panel as `look` says. It stays open or closed, and unfolded or not.
    pub fn show_look(&self, look: &PanelLook) {
        let imp = self.imp();
        if imp.look.borrow().as_ref() == Some(look) {
            return;
        }
        imp.side.set(look.side);
        imp.slides.set(look.slides);
        imp.wide.set(look.width);
        imp.provider.load_from_string(&self.style(look));
        let same = imp.look.borrow().as_ref().is_some_and(|old| {
            old.parts == look.parts && old.first == look.first && old.more == look.more
        });
        if !same {
            self.fill(look);
        }
        imp.look.replace(Some(look.clone()));
        self.queue_allocate();
        self.queue_draw();
    }

    /// What the panel looks like now.
    pub fn look(&self) -> Option<PanelLook> {
        self.imp().look.borrow().clone()
    }

    /// Opens or closes the panel, without telling anybody.
    pub fn set_open(&self, open: bool) {
        let imp = self.imp();
        if imp.open.replace(open) == open {
            return;
        }
        if let Some(unfold) = imp.unfold.borrow().as_ref().filter(|_| open) {
            // As swaync does, it opens with the further buttons folded away.
            unfold.set_open(false);
            unfold.arrive();
        }
        imp.go();
    }

    /// Whether the panel is open or on its way there.
    pub fn is_open(&self) -> bool {
        self.imp().open.get()
    }

    /// Whether the panel is on its way.
    pub fn is_moving(&self) -> bool {
        self.imp().ticker.is_running()
    }

    /// Calls `told` with whether the panel is open once the user opened or closed it here.
    pub fn connect_asked(&self, told: impl Fn(bool) + 'static) {
        let told: Rc<dyn Fn(bool)> = Rc::new(told);
        self.imp().told.replace(Some(told));
    }

    fn ask(&self, open: bool) {
        self.set_open(open);
        let told = self.imp().told.borrow().clone();
        if let Some(told) = told {
            told(open);
        }
    }

    /// A click beside the panel and Escape close it.
    fn close_beside(&self) {
        let click = gtk::GestureClick::new();
        click.connect_released(glib::clone!(
            #[weak(rename_to = desktop)]
            self,
            move |_, _, x, y| {
                let imp = desktop.imp();
                let is_beside = desktop
                    .pick(x, y, gtk::PickFlags::DEFAULT)
                    .is_none_or(|at| {
                        let within = |part: &gtk::Widget| at == *part || at.is_ancestor(part);
                        !within(imp.panel.upcast_ref()) && !within(imp.bar.upcast_ref())
                    });
                if is_beside && desktop.is_open() {
                    desktop.ask(false);
                }
            }
        ));
        self.add_controller(click);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = desktop)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if key != gdk::Key::Escape || !desktop.is_open() {
                    return glib::Propagation::Proceed;
                }
                desktop.ask(false);
                glib::Propagation::Stop
            }
        ));
        self.add_controller(keys);
    }

    /// Puts the parts into the panel, with samples.
    fn fill(&self, look: &PanelLook) {
        let imp = self.imp();
        let Some(texts) = imp.texts.get() else {
            return;
        };
        let was_unfolded = imp.unfold.take().is_some_and(|unfold| unfold.is_open());
        while let Some(child) = imp.inside.first_child() {
            imp.inside.remove(&child);
        }
        for part in &look.parts {
            match part {
                PanelPart::Buttons => self.add_buttons(look, &texts.more, was_unfolded),
                PanelPart::Title => {
                    let title = line(&texts.title, "title");
                    let clear = line(&texts.clear, "pill");
                    imp.inside.append(&beside(&title, &[clear.upcast_ref()]));
                }
                PanelPart::Quiet => {
                    let knob = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                    knob.add_css_class("switch");
                    let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                    knob.append(&dot);
                    let quiet = line(&texts.quiet, "name");
                    imp.inside.append(&beside(&quiet, &[knob.upcast_ref()]));
                }
                PanelPart::Player => imp.inside.append(&player(&texts.song)),
                PanelPart::Volume => imp.inside.append(&slider(0.6)),
                PanelPart::Brightness => imp.inside.append(&slider(0.8)),
                PanelPart::Notifications => {
                    for (title, text) in &texts.notifications {
                        let sample = gtk::Box::new(gtk::Orientation::Vertical, 0);
                        sample.add_css_class("notification");
                        sample.append(&line(title, "name"));
                        sample.append(&line(text, "text"));
                        imp.inside.append(&sample);
                    }
                }
            }
        }
    }

    /// The grid of buttons, and below it the button `name` that folds the others out.
    fn add_buttons(&self, look: &PanelLook, name: &str, unfolded: bool) {
        let imp = self.imp();
        if look.first.is_empty() && look.more.is_empty() {
            return;
        }
        if !look.first.is_empty() {
            let grid = gtk::Grid::builder()
                .column_homogeneous(true)
                .column_spacing(5)
                .row_spacing(5)
                .vexpand(false)
                .build();
            for (button, at) in look.first.iter().zip(0..) {
                let part = picture_of(button, gtk::Orientation::Vertical);
                grid.attach(&part, at % COLUMNS, at / COLUMNS, 1, 1);
            }
            imp.inside.append(&grid);
        }
        if look.more.is_empty() {
            return;
        }
        let list = gtk::Box::new(gtk::Orientation::Vertical, 4);
        for button in &look.more {
            list.append(&picture_of(button, gtk::Orientation::Horizontal));
        }
        let unfold = Unfold::new(&list);
        unfold.set_open(unfolded);
        unfold.arrive();
        let more = gtk::Button::with_label(name);
        more.add_css_class("more");
        let say = |more: &gtk::Button, open: bool| {
            more.update_state(&[gtk::accessible::State::Expanded(Some(open))]);
        };
        say(&more, unfolded);
        more.connect_clicked(glib::clone!(
            #[weak]
            unfold,
            move |more| {
                let open = !unfold.is_open();
                unfold.set_open(open);
                say(more, open);
            }
        ));
        imp.inside.append(&more);
        imp.inside.append(&unfold);
        imp.unfold.replace(Some(unfold));
    }

    /// The colors and the corners of `look`, for this desktop alone.
    fn style(&self, look: &PanelLook) -> String {
        let class = self
            .css_classes()
            .into_iter()
            .find(|class| class.starts_with(CLASS))
            .unwrap_or_default();
        let color = |Rgb { r, g, b }: Rgb| {
            let part = |value: f64| (value.clamp(0.0, 1.0) * 255.0).round();
            format!("rgb({}, {}, {})", part(r), part(g), part(b))
        };
        let PanelColors {
            background,
            text,
            highlight,
        } = look.colors;
        format!(
            ".{class} {{ --panel: {}; --panel-text: {}; --panel-on: {}; --panel-corners: {}px; }}",
            color(background),
            color(text),
            color(highlight),
            look.corners
        )
    }
}

/// A class of its own for the colors of each desktop.
const CLASS: &str = "st-desktop-";

fn fresh_class() -> String {
    thread_local!(static NEXT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    let number = NEXT.get();
    NEXT.set(number.wrapping_add(1));
    format!("{CLASS}{number}")
}

/// A button of the panel that only shows what it looks like.
fn picture_of(button: &PanelButton, orientation: gtk::Orientation) -> gtk::Box {
    let part = gtk::Box::new(orientation, 6);
    part.add_css_class("button");
    if button.on {
        part.add_css_class("on");
    }
    let is_line = orientation == gtk::Orientation::Horizontal;
    if let Some(icon) = button.icon {
        let icon = gtk::Image::from_icon_name(icon);
        icon.set_accessible_role(gtk::AccessibleRole::Presentation);
        part.append(&icon);
    }
    let name = gtk::Label::new(Some(&button.name));
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    name.set_justify(gtk::Justification::Center);
    if is_line {
        name.set_hexpand(true);
    } else {
        // "Do Not Disturb" takes two lines.
        name.set_wrap(true);
        name.set_lines(2);
        name.set_vexpand(true);
        name.set_valign(gtk::Align::Center);
    }
    part.append(&name);
    part
}

fn line(text: &str, class: &str) -> gtk::Label {
    let line = gtk::Label::new(Some(text));
    line.set_xalign(0.0);
    line.set_ellipsize(gtk::pango::EllipsizeMode::End);
    line.add_css_class(class);
    line
}

/// `first` with `others` at the end of its line.
fn beside(first: &gtk::Label, others: &[&gtk::Widget]) -> gtk::Box {
    let whole = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    whole.add_css_class("part");
    first.set_hexpand(true);
    whole.append(first);
    for other in others {
        other.set_valign(gtk::Align::Center);
        whole.append(*other);
    }
    whole
}

/// What plays: its cover, the song, who plays it, and the buttons of a player.
fn player((song, artist): &(String, String)) -> gtk::Box {
    let icon = |name: &str| {
        let icon = gtk::Image::from_icon_name(name);
        icon.set_accessible_role(gtk::AccessibleRole::Presentation);
        icon
    };
    let cover = icon("audio-x-generic-symbolic");
    cover.add_css_class("cover");
    let texts = gtk::Box::new(gtk::Orientation::Vertical, 0);
    texts.set_hexpand(true);
    texts.set_valign(gtk::Align::Center);
    texts.append(&line(song, "name"));
    texts.append(&line(artist, "text"));
    let whole = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    whole.add_css_class("notification");
    whole.add_css_class("player");
    whole.append(&cover);
    whole.append(&texts);
    for name in [
        "media-skip-backward-symbolic",
        "media-playback-pause-symbolic",
        "media-skip-forward-symbolic",
    ] {
        whole.append(&icon(name));
    }
    whole
}

/// A slider that is `full`, from 0 to 1.
fn slider(full: f64) -> gtk::ProgressBar {
    gtk::ProgressBar::builder()
        .fraction(full)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .css_classes(["part", "level"])
        .build()
}
