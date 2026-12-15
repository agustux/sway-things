// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The log of the moments the main context was blocked: with `SWAY_THINGS_LOG_STALLS` set (to a
//! number of milliseconds, 50 if it isn't one), a timer of high priority ticks every few
//! milliseconds, and each tick that comes later than that writes to stderr how long the main
//! context was blocked and which operation of the model was running then ([`doing`]). In every
//! build, so the app as installed can be measured on its own disk. Unset, nothing ticks.

use std::cell::RefCell;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gtk::glib;

/// The environment variable that turns the log on, and its threshold in milliseconds.
const VARIABLE: &str = "SWAY_THINGS_LOG_STALLS";

/// The threshold when the variable's value isn't a number.
const DEFAULT: Duration = Duration::from_millis(50);

/// How often the timer ticks while nothing blocks.
const TICK: Duration = Duration::from_millis(5);

thread_local! {
    /// The operation of the model that is running now, if any.
    static DOING: RefCell<Option<String>> = const { RefCell::new(None) };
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
    let last = RefCell::new(Instant::now());
    glib::timeout_add_local_full(TICK, glib::Priority::HIGH, move || {
        let now = Instant::now();
        let late = now
            .saturating_duration_since(last.replace(now))
            .saturating_sub(TICK);
        if late >= threshold {
            let doing = DOING.with(|doing| {
                doing
                    .borrow()
                    .as_ref()
                    .map_or_else(String::new, |op| format!(", during {op}"))
            });
            eprintln!(
                "sway-things-gui: main context blocked for {} ms at {:.1} s{doing}",
                late.as_millis(),
                now.duration_since(started).as_secs_f64(),
            );
        }
        glib::ControlFlow::Continue
    });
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
