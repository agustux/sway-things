// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the window is blocked by what a user does: each step runs inside a dispatch of the
//! main loop, as an event handler would, and every dispatch until the window is quiet again is
//! timed. Unlike [`super::stalls`], the step itself counts. The group prints a table of the
//! steps (the longest dispatch, the sum of the dispatches of 16 ms or more, the slowest step
//! first) and fails on a dispatch longer than [`LIMIT`].

use std::cell::RefCell;
use std::rc::Rc;

use super::*;

/// The longest a dispatch may block the window after a step.
const LIMIT: Duration = Duration::from_millis(500);

/// A dispatch this long or longer drops a frame at 60 Hz.
const FRAME: Duration = Duration::from_millis(16);

/// How long the main loop has to be quiet before a step counts as done.
const QUIET: Duration = Duration::from_millis(300);

/// The longest a step may take in all.
const LONGEST: Duration = Duration::from_secs(10);

/// What one step cost.
struct Step {
    name: String,
    longest: Duration,
    blocked: Duration,
    dispatches: usize,
    /// The major page faults of the step: pages of mapped files read from disk.
    faults: u64,
}

/// Runs `step` inside a dispatch, then the main loop until it is quiet, and times each dispatch.
fn measure(name: &str, step: impl FnOnce() + 'static) -> Step {
    let context = glib::MainContext::default();
    // Marks where the step starts in what `SWAY_THINGS_MEASURE_CHANGED` writes.
    if std::env::var_os("SWAY_THINGS_MEASURE_CHANGED").is_some() {
        eprintln!("performance: step {name}");
    }
    glib::idle_add_local_once(step);
    let faults = sway_things_gui::stalls::major_faults().unwrap_or(0);
    let started = Instant::now();
    let mut quiet_since = Instant::now();
    let mut longest = Duration::ZERO;
    let mut blocked = Duration::ZERO;
    let mut dispatches = 0;
    while started.elapsed() < LONGEST {
        if context.pending() {
            let start = Instant::now();
            context.iteration(false);
            let took = start.elapsed();
            longest = longest.max(took);
            if took >= FRAME {
                blocked += took;
            }
            dispatches += 1;
            quiet_since = Instant::now();
        } else if quiet_since.elapsed() >= QUIET {
            break;
        } else {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    Step {
        name: name.to_owned(),
        longest,
        blocked,
        dispatches,
        faults: sway_things_gui::stalls::major_faults()
            .unwrap_or(0)
            .saturating_sub(faults),
    }
}

/// Sets `key` to the value written as `text`, as its row would.
fn set(window: &Window, key: &'static str, text: &str) -> impl FnOnce() + 'static {
    let model = window.model().cloned();
    let value = Registry::builtin()
        .get(key)
        .and_then(|setting| setting.kind().parse(text).ok());
    move || {
        if let (Some(model), Some(value)) = (model, value) {
            model.set(key, None, value);
        }
    }
}

/// Sets GTK's text size, as a change of the desktop's text scaling does in a session.
fn text_scale(factor: f64) -> impl FnOnce() + 'static {
    move || {
        if let Some(settings) = gtk::Settings::default() {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "GTK takes the dpi times 1024 as a whole number"
            )]
            settings.set_gtk_xft_dpi((96.0 * 1024.0 * factor) as i32);
        }
    }
}

pub(crate) fn check_performance() -> Vec<(String, Outcome)> {
    vec![(
        format!(
            "performance: no step blocks the window for more than {} ms",
            LIMIT.as_millis()
        ),
        performance(),
    )]
}

#[allow(
    clippy::too_many_lines,
    reason = "one scenario, step by step, reads best in one piece"
)]
fn performance() -> Outcome {
    let sway = laptop();
    let fixture = live_fixture(&sway, "version = 1\n")?;
    let steps = Rc::new(RefCell::new(Vec::new()));
    let run = |name: &str, step: Box<dyn FnOnce()>| {
        steps.borrow_mut().push(measure(name, step));
    };
    let shown = Rc::new(RefCell::new(None));
    run(
        "start: the window built and shown",
        Box::new({
            let (model, shown) = (fixture.model.clone(), shown.clone());
            move || {
                let window = Window::with_model(&model);
                window.present();
                window.show_page(Page::MouseTouchpad);
                shown.replace(Some(window));
            }
        }),
    );
    let window = shown
        .take()
        .ok_or_else(|| "  the window wasn't built".to_owned())?;
    settle(&window)?;
    for factor in [1.25, 1.0] {
        run(
            &format!("text scale {factor}, one page built"),
            Box::new(text_scale(factor)),
        );
    }
    for round in ["first", "again"] {
        for page in Page::ALL {
            let shown = window.clone();
            run(
                &format!("open {} ({round})", page.id()),
                Box::new(move || shown.show_page(page)),
            );
        }
    }
    window.show_page(Page::Windows);
    run_until(Duration::from_millis(300), || false);
    let drawn = window.clone();
    run(
        "Windows page laid out and drawn again, nothing changed",
        Box::new(move || drawn.queue_resize()),
    );
    for gaps in ["8", "12", "4"] {
        run(
            &format!("windows.gaps.inner = {gaps}"),
            Box::new(set(&window, "windows.gaps.inner", gaps)),
        );
    }
    run(
        "windows.opacity = 0.9",
        Box::new(set(&window, "windows.opacity", "0.9")),
    );
    run(
        "windows.focused.border = #aa3355 (accent)",
        Box::new(set(&window, "windows.focused.border", "#aa3355")),
    );
    window.show_page(Page::AppsLookFeel);
    for factor in [1.25, 1.0] {
        run(
            &format!("text scale {factor} (GTK restyles)"),
            Box::new(text_scale(factor)),
        );
    }
    run("text scale 1.5", Box::new(text_scale(1.5)));
    for page in Page::ALL {
        let shown = window.clone();
        run(
            &format!("open {} (after the text size changed)", page.id()),
            Box::new(move || shown.show_page(page)),
        );
    }
    run("text scale 1", Box::new(text_scale(1.0)));
    window.show_page(Page::AppsLookFeel);
    run(
        "look.text_scale = 1.25",
        Box::new(set(&window, "look.text_scale", "1.25")),
    );
    window.show_page(Page::Wallpaper);
    let pictures = tempfile::tempdir().map_err(|error| error.to_string())?;
    for index in 0..30 {
        let pixbuf =
            gtk::gdk_pixbuf::Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, false, 8, 1920, 1080)
                .ok_or_else(|| "  no pixbuf".to_owned())?;
        pixbuf.fill(0x2040_6000 + index * 0x0102_0300);
        pixbuf
            .savev(pictures.path().join(format!("{index:02}.png")), "png", &[])
            .map_err(|error| error.to_string())?;
    }
    let folder = pictures.path().display().to_string();
    run(
        "wallpaper.collection = 30 pictures",
        Box::new(set(&window, "wallpaper.collection", &folder)),
    );
    run(
        "wallpaper.color = #224466",
        Box::new(set(&window, "wallpaper.color", "#224466")),
    );
    wait_for_model(&fixture.model)?;

    let mut steps = steps.take();
    steps.sort_by_key(|step| std::cmp::Reverse(step.longest));
    eprintln!(
        "  step                                              longest  blocked  dispatches  faults"
    );
    for step in &steps {
        eprintln!(
            "  {:<48} {:>5} ms {:>5} ms {:>6} {:>7}",
            step.name,
            step.longest.as_millis(),
            step.blocked.as_millis(),
            step.dispatches,
            step.faults
        );
    }
    let over: Vec<String> = steps
        .iter()
        .filter(|step| step.longest > LIMIT)
        .map(|step| format!("{} ({} ms)", step.name, step.longest.as_millis()))
        .collect();
    ensure(
        over.is_empty(),
        &format!(
            "  blocked longer than {} ms: {}",
            LIMIT.as_millis(),
            over.join(", ")
        ),
    )
}
