// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The log of the moments the main context was blocked: with `SWAY_THINGS_LOG_STALLS` set (to a
//! number of milliseconds, 50 if it isn't one), a timer of high priority ticks every few
//! milliseconds, and each tick that comes later than that writes to stderr how long the main
//! context was blocked and which operation of the model was in progress then ([`doing`]): one
//! that awaits work elsewhere is named too, so the name is a hint, not the cause. Until the main
//! window painted its first frame ([`first_frame`]), the log says so instead: GTK builds, lays
//! out and draws the whole window then. In every build, so the app as installed can be measured
//! on its own disk. Unset, nothing ticks.
//!
//! The tick says only that the main context was blocked. What blocked it is logged as well: each
//! phase of a frame of the main window over the threshold ([`frames`]: the animations, the layout,
//! the drawing and rendering, what follows painting), and each synchronous part of the app's own work that [`part`] times, such as
//! building the window or a page.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::prelude::*;

/// The environment variable that turns the log on, and its threshold in milliseconds.
const VARIABLE: &str = "SWAY_THINGS_LOG_STALLS";

/// The threshold when the variable's value isn't a number.
const DEFAULT: Duration = Duration::from_millis(50);

/// How often the timer ticks while nothing blocks.
const TICK: Duration = Duration::from_millis(5);

thread_local! {
    /// The operation of the model that is running now, if any.
    static DOING: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Whether the main window painted its first frame.
    static PAINTED: Cell<bool> = const { Cell::new(false) };
    /// When the log started, near the start of the app.
    static STARTED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// The threshold, or `None` if the log is off.
fn threshold() -> Option<Duration> {
    static THRESHOLD: OnceLock<Option<Duration>> = OnceLock::new();
    *THRESHOLD.get_or_init(|| {
        let value = std::env::var(VARIABLE).ok()?;
        Some(value.trim().parse().map_or(DEFAULT, Duration::from_millis))
    })
}

/// Starts the log on the main context, if the variable is set.
pub fn watch() {
    let Some(threshold) = threshold() else {
        return;
    };
    eprintln!(
        "sway-things-gui: logging when the main context is blocked for {} ms or longer",
        threshold.as_millis()
    );
    let started = Instant::now();
    STARTED.set(Some(started));
    let last = RefCell::new(Instant::now());
    let faults = Cell::new(major_faults());
    glib::timeout_add_local_full(TICK, glib::Priority::HIGH, move || {
        let now = Instant::now();
        let now_faults = major_faults();
        let faulted = now_faults.zip(faults.replace(now_faults));
        let late = now
            .saturating_duration_since(last.replace(now))
            .saturating_sub(TICK);
        if late >= threshold {
            let doing = if PAINTED.get() {
                DOING.with(|doing| {
                    doing
                        .borrow()
                        .as_ref()
                        .map_or_else(String::new, |op| format!(", while {op} was in progress"))
                })
            } else {
                ", before the window's first frame".to_owned()
            };
            let paged = faulted.map_or_else(String::new, |(now, before)| {
                format!(", {} pages read from disk", now.saturating_sub(before))
            });
            eprintln!(
                "sway-things-gui: main context blocked for {} ms at {:.1} s{doing}{paged}",
                late.as_millis(),
                now.duration_since(started).as_secs_f64(),
            );
        }
        glib::ControlFlow::Continue
    });
}

/// How many major page faults the main thread has had: each one waited for a page of a file
/// mapped into memory, such as the program's own code, a library or a font, to be read from disk.
/// `None` where `/proc` doesn't tell.
pub fn major_faults() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/thread-self/stat").ok()?;
    // The fields after the program's name in parentheses, from the third on; majflt is the 12th.
    let (_, fields) = stat.rsplit_once(')')?;
    fields.split_whitespace().nth(9)?.parse().ok()
}

/// Runs `step`, a synchronous part of the app's work, and logs it as `what` if it took the
/// threshold or longer. `what` is called only then.
pub fn part<T>(what: impl FnOnce() -> String, step: impl FnOnce() -> T) -> T {
    let Some(threshold) = threshold() else {
        return step();
    };
    let start = Instant::now();
    let result = step();
    let took = start.elapsed();
    if took >= threshold {
        eprintln!("sway-things-gui: {} took {} ms", what(), took.as_millis());
    }
    result
}

/// Logs each phase of a frame of `clock` that took the threshold or longer, if the log is on. The
/// end of each phase is marked by a handler connected after the others, which runs after every
/// handler of the phase, GTK's own and the widgets' tick callbacks, whenever they were connected.
fn frames(clock: &gtk::gdk::FrameClock) {
    let Some(threshold) = threshold() else { return };
    let mark = std::rc::Rc::new(Cell::new(None::<Instant>));
    let phases = [
        ("before-paint", None),
        ("update", Some("updating animations")),
        ("layout", Some("layout (measuring and allocating)")),
        ("paint", Some("drawing and rendering")),
        ("after-paint", Some("after painting")),
    ];
    for (signal, name) in phases {
        let mark = std::rc::Rc::clone(&mark);
        clock.connect_local(signal, true, move |_| {
            let now = Instant::now();
            let since = mark.replace(Some(now));
            if let (Some(name), Some(since)) = (name, since) {
                let took = now.saturating_duration_since(since);
                if took >= threshold {
                    eprintln!(
                        "sway-things-gui: frame: {name} took {} ms",
                        took.as_millis()
                    );
                }
            }
            None
        });
    }
}

/// Notes when `window`, just presented, paints its first frame, if the log is on, and logs its
/// slow frames from then on.
pub fn first_frame(window: &impl IsA<gtk::Widget>) {
    if threshold().is_none() {
        return;
    }
    let Some(clock) = window.frame_clock() else {
        PAINTED.set(true);
        return;
    };
    frames(&clock);
    let handler = std::rc::Rc::new(RefCell::new(None::<glib::SignalHandlerId>));
    let once = std::rc::Rc::clone(&handler);
    let id = clock.connect_after_paint(move |clock| {
        PAINTED.set(true);
        if let Some(started) = STARTED.get() {
            eprintln!(
                "sway-things-gui: first frame painted at {:.2} s",
                started.elapsed().as_secs_f64()
            );
        }
        if let Some(id) = once.borrow_mut().take() {
            clock.disconnect(id);
        }
    });
    handler.replace(Some(id));
}

/// Names the operation `what` as the one running until the returned guard is dropped, when the
/// log is on. `what` is called only then.
pub fn doing(what: impl FnOnce() -> String) -> Doing {
    if threshold().is_some() {
        let before = DOING.with(|doing| doing.replace(Some(what())));
        Doing { before }
    } else {
        Doing { before: None }
    }
}

/// Names the operation running until it is dropped; then the one before it again.
#[must_use = "the operation is named only while this lives"]
pub struct Doing {
    before: Option<String>,
}

impl Drop for Doing {
    fn drop(&mut self) {
        if threshold().is_some() {
            let before = self.before.take();
            DOING.with(|doing| doing.replace(before));
        }
    }
}
