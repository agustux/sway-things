// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The welcome screen and the read-only banner, with their ring.

use sway_things_core::hook_program::HookProgram;

use super::*;
/// The welcome screen and a page with the read-only banner, checked like the pages.
pub(crate) fn check_read_only_screens(
    screenshots: Option<&Path>,
    scheme: &str,
) -> (Outcome, Outcome) {
    let fixture = match fixture(SWAYFX, STORED, USERS, false) {
        Ok(fixture) => fixture,
        Err(error) => return (Err(error.clone()), Err(error)),
    };
    let window = Window::with_model(&fixture.model);
    window.present();
    let welcome = settle(&window)
        .and_then(|()| wait_for_paint(&window))
        .and_then(|()| {
            let path = screenshots.map(|dir| dir.join(format!("welcome--{scheme}.png")));
            let problems = check_screen(&window, path)?;
            ensure(problems.is_empty(), problems.trim_start())
        });
    window.look_around();
    let directory = screenshots.map(|dir| dir.join("read-only"));
    let banner = check_page(&window, Page::MouseTouchpad, directory.as_deref(), scheme);
    window.destroy();
    (welcome, banner)
}

/// Without the include line the window opens on the welcome screen; "Look Around First" and
/// opening a page lead to the pages with the banner, whose button leads back.
pub(crate) fn check_welcome() -> Outcome {
    let fixture = fixture(SWAYFX, STORED, USERS, false)?;
    let window = Window::with_model(&fixture.model);
    window.present();
    settle(&window)?;
    ensure(window.is_welcome_shown(), "the welcome screen isn't shown")?;
    ensure(window.welcome().is_waiting(), "the ring doesn't spin")?;
    ensure(
        window.welcome().line().starts_with("include ")
            && window.welcome().line().ends_with("/*.conf"),
        &format!("the welcome screen asks for {:?}", window.welcome().line()),
    )?;
    ensure(
        window.sidebar().selected().is_none(),
        "a page is marked in the sidebar",
    )?;
    ensure(
        window.status_banner().is_none(),
        "the banner shows with the welcome screen",
    )?;
    let [_, _, look_around] = window.welcome().buttons();
    ensure(
        look_around.is_focusable(),
        "\"Look Around First\" can't take the focus",
    )?;
    look_around.emit_clicked();
    settle(&window)?;
    ensure(
        !window.is_welcome_shown(),
        "\"Look Around First\" didn't leave the welcome screen",
    )?;
    ensure(
        !window.welcome().is_waiting(),
        "the ring spins while hidden",
    )?;
    ensure(
        window.page() == Page::ALL.first().copied(),
        "no page is open",
    )?;
    ensure(
        window
            .status_banner()
            .is_some_and(|text| text.starts_with("Not set up yet")),
        "the read-only banner isn't shown",
    )?;
    window.status_button().emit_clicked();
    settle(&window)?;
    ensure(
        window.is_welcome_shown(),
        "\"Show Instructions\" didn't bring back the welcome screen",
    )?;
    ensure(
        window.welcome().is_waiting(),
        "the ring doesn't spin after coming back",
    )?;
    // Picking a page from the sidebar counts as looking around.
    window.show_page(Page::Keyboard);
    settle(&window)?;
    ensure(
        !window.is_welcome_shown() && window.page() == Some(Page::Keyboard),
        "opening a page didn't leave the welcome screen",
    )?;
    ensure(
        window.status_banner().is_some(),
        "the banner is gone after opening a page",
    )?;
    // A change from the model, like any row's, doesn't bring the welcome screen back.
    fixture.model.set_status(fixture.status(USERS, false));
    settle(&window)?;
    ensure(
        !window.is_welcome_shown(),
        "the welcome screen came back by itself",
    )?;
    window.destroy();
    Ok(())
}

/// Once the user adds the line, the welcome screen and the banner go away by themselves.
pub(crate) fn check_welcome_closes() -> Outcome {
    let fixture = fixture(SWAYFX, STORED, USERS, false)?;
    let window = Window::with_model(&fixture.model);
    window.present();
    settle(&window)?;
    ensure(window.is_welcome_shown(), "the welcome screen isn't shown")?;
    fixture.model.set_status(fixture.status(USERS, true));
    settle(&window)?;
    ensure(
        !window.is_welcome_shown(),
        "the welcome screen stayed after the line was added",
    )?;
    ensure(
        window.page() == Page::ALL.first().copied(),
        "no page is open",
    )?;
    ensure(
        window.status_banner().is_none(),
        "a banner stayed after the line was added",
    )?;
    let tap = row(&window, "input.touchpad.tap")?;
    ensure(
        tap.controls()
            .iter()
            .all(gtk::prelude::WidgetExt::is_sensitive),
        "the rows stayed locked after the line was added",
    )?;
    window.destroy();
    Ok(())
}

/// With lines of the user's after the include, a banner explains that they win, once.
pub(crate) fn check_not_last() -> Outcome {
    let fixture = fixture(SWAYFX, STORED, USERS, true)?;
    let after = fixture.status_of(&format!("{}gaps inner 3\n", fixture.include_line()));
    fixture.model.set_status(after);
    let window = Window::with_model(&fixture.model);
    window.present();
    settle(&window)?;
    ensure(
        !window.is_welcome_shown(),
        "the welcome screen shows with the line there",
    )?;
    let text = window
        .status_banner()
        .ok_or_else(|| "  no banner for the lines after the include".to_owned())?;
    ensure(
        text.contains("1 of your config lines comes after them"),
        &format!("the banner says {text:?}"),
    )?;
    window.status_button().emit_clicked();
    settle(&window)?;
    ensure(
        window.status_banner().is_none(),
        "the banner can't be dismissed",
    )?;
    window.destroy();
    Ok(())
}

/// Another version of `sway-things` that runs the hooks is named in a banner, while a hook runs.
/// Dismissed, it stays away until yet another version is there.
pub(crate) fn check_hooks_version() -> Outcome {
    let installed = |version: &str| {
        Some(HookProgram {
            path: "/usr/bin/sway-things".into(),
            version: Some(version.to_owned()),
        })
    };
    let own = env!("CARGO_PKG_VERSION");
    let window_of = |stored: &str| -> Result<(Fixture, Window), String> {
        let fixture = fixture(SWAYFX, stored, USERS, true)?;
        let window = Window::with_model(&fixture.model);
        window.present();
        settle(&window)?;
        window.set_hook_program(installed("0.1.0"));
        settle(&window)?;
        Ok((fixture, window))
    };
    let (_fixture, window) = window_of("version = 1\n")?;
    ensure(
        !window.hooks_banner().open(),
        "the banner shows although no hook runs",
    )?;
    window.destroy();

    // The guard that keeps a display on is a hook.
    let (_fixture, window) = window_of("version = 1\n\n[output]\nscale = 2.0\n")?;
    let banner = window.hooks_banner();
    let text = banner.text();
    ensure(
        banner.open()
            && text.contains("/usr/bin/sway-things in version 0.1.0")
            && text.contains(&format!("this app is version {own}")),
        &format!("the banner says {text:?}"),
    )?;
    window.set_hook_program(installed(own));
    settle(&window)?;
    ensure(!banner.open(), "the banner stayed after the update")?;
    window.set_hook_program(installed("0.1.0"));
    settle(&window)?;
    let close = all::<gtk::Button>(banner.upcast_ref())
        .into_iter()
        .find(|button| button.tooltip_text().as_deref() == Some("Dismiss"))
        .ok_or("  the banner has no button that closes it")?;
    close.emit_clicked();
    settle(&window)?;
    window.set_hook_program(installed("0.1.0"));
    settle(&window)?;
    ensure(
        !banner.open(),
        "the banner came back after it was dismissed",
    )?;
    window.set_hook_program(installed("0.2.0"));
    settle(&window)?;
    ensure(banner.open(), "another version isn't named any more")?;
    window.destroy();
    Ok(())
}

/// The welcome screen: its ring, looking around and back, closing once the line is there,
/// and a line that isn't last.
pub(crate) fn check_welcomes(settings: &gtk::Settings) -> Vec<(String, Outcome)> {
    vec![
        (
            "welcome: another version that runs the hooks is named".to_owned(),
            check_hooks_version(),
        ),
        (
            "welcome: the ring turns after coming back".to_owned(),
            check_ring(settings),
        ),
        ("welcome: look around and back".to_owned(), check_welcome()),
        (
            "welcome: closes once the line is there".to_owned(),
            check_welcome_closes(),
        ),
        (
            "welcome: a line that isn't last".to_owned(),
            check_not_last(),
        ),
    ]
}
