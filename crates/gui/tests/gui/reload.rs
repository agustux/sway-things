// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The reload banner and the re-login badge.

use super::*;
/// The checks of the reload banner and the badges of settings that don't apply live.
pub(crate) fn check_reload() -> Vec<(String, Outcome)> {
    vec![
        (
            "reload: the banner counts the waiting changes and goes after the reload".to_owned(),
            check_reload_banner(),
        ),
        (
            "reload: a setting for the next login has its badge".to_owned(),
            check_relogin_badge(),
        ),
        (
            "reload: the page passes beneath the banner".to_owned(),
            check_page_beneath(),
        ),
    ]
}

pub(crate) const WORKSPACE_LAYOUT: &str = "behavior.workspace_layout";
pub(crate) const XWAYLAND: &str = "behavior.xwayland";

/// A window on the Window Behavior page in the session of `sway`, with the default layout of new
/// workspaces changed, which waits for a reload of sway.
pub(crate) fn reload_waits(sway: &FakeSway) -> Result<(Fixture, Window), String> {
    let fixture = live_fixture(sway, STORED)?;
    let window = open(&fixture, Page::WindowBehavior)?;
    ensure(
        window.reload_banner().is_none(),
        "the reload banner shows before a change",
    )?;
    fixture
        .model
        .set(WORKSPACE_LAYOUT, None, Value::Choice("tabbed".to_owned()));
    wait_for_model(&fixture.model)?;
    settle(&window)?;
    Ok((fixture, window))
}

/// Scrolled, a card is seen beside the round corners of the banner and in the room below it, as if
/// it went on beneath the banner, which still gets the clicks.
pub(crate) fn check_page_beneath() -> Outcome {
    let sway = laptop();
    let (_fixture, window) = reload_waits(&sway)?;
    let page = window
        .content()
        .and_then(|content| find::<gtk::ScrolledWindow>(&content))
        .ok_or("  the page has no scrolled window")?
        .vadjustment();
    page.set_value(page.page_size() / 2.0);
    wait_for_paint(&window)?;
    let banner = all::<sway_things_ui::Message>(window.upcast_ref())
        .into_iter()
        .find(|message| message.has_css_class("banner") && message.open())
        .ok_or("  no open banner")?;
    let frame = all::<gtk::Widget>(banner.upcast_ref())
        .into_iter()
        .find(|part| part.has_css_class("st-frame"))
        .and_then(|frame| frame.compute_bounds(&window))
        .ok_or("  the banner has no frame")?;
    let (left, bottom) = (frame.x() + 1.0, frame.y() + frame.height());
    let colors = pixels_at(
        &window,
        &[
            (left, bottom - 1.0),
            (left, bottom + 2.0),
            (left, bottom + 10.0),
        ],
    )?;
    ensure(
        page.value() > 0.0 && colors.iter().all(|color| Some(color) == colors.last()),
        &format!("  the card ends before the banner: {colors:?}"),
    )?;
    let middle = f64::from(frame.x() + frame.width() / 2.0);
    let clicked = window.pick(middle, f64::from(bottom - 2.0), gtk::PickFlags::DEFAULT);
    ensure(
        clicked.is_some_and(|clicked| clicked.is_ancestor(&banner)),
        "  the page beneath the banner gets its clicks",
    )?;
    window.destroy();
    Ok(())
}

/// The colors `window` is drawn with at `points`.
fn pixels_at(window: &Window, points: &[(f32, f32)]) -> Result<Vec<[u8; 4]>, String> {
    let node = render_drawn(window)?;
    let renderer = window.renderer().ok_or("  the window has no renderer")?;
    points
        .iter()
        .map(|(x, y)| {
            let place = gtk::graphene::Rect::new(x.floor(), y.floor(), 1.0, 1.0);
            let mut color = [0; 4];
            let texture = renderer.render_texture(&node, Some(&place));
            ensure(
                (texture.width(), texture.height()) == (1, 1),
                "  a pixel isn't one pixel",
            )?;
            texture.download(&mut color, 4);
            Ok(color)
        })
        .collect()
}

/// A change for the config only shows the banner; a change for the next login doesn't count;
/// the reload saves, asks sway and hides the banner.
pub(crate) fn check_reload_banner() -> Outcome {
    let sway = laptop();
    let (fixture, window) = reload_waits(&sway)?;
    let expected = Some("1 change applies after sway reloads its config".to_owned());
    ensure(
        window.reload_banner() == expected,
        &format!("  the reload banner says {:?}", window.reload_banner()),
    )?;
    ensure(
        window.reload_button().is_sensitive(),
        "Reload sway… can't be pressed",
    )?;
    fixture
        .model
        .set(XWAYLAND, None, Value::Choice("force".to_owned()));
    wait_for_model(&fixture.model)?;
    ensure(
        window.reload_banner() == expected,
        &format!(
            "  after a change for the next login the banner says {:?}",
            window.reload_banner()
        ),
    )?;
    fixture.model.reload_sway();
    wait_for_model(&fixture.model)?;
    ensure(
        sway.commands().iter().any(|command| command == "reload"),
        "sway wasn't asked to reload",
    )?;
    ensure(
        window.reload_banner().is_none(),
        "the reload banner stays after the reload",
    )?;
    ensure(
        window.problem().is_none(),
        &format!("  problem: {:?}", window.problem()),
    )?;
    let generated = std::fs::read_to_string(fixture.locations.path(ConfigFile::Behavior))
        .map_err(|error| format!("  {error}"))?;
    ensure(
        generated.contains("workspace_layout tabbed"),
        "the change wasn't saved before the reload",
    )?;
    window.destroy();
    Ok(())
}

/// Xwayland, which sway only reads at login, says so in a badge.
pub(crate) fn check_relogin_badge() -> Outcome {
    let fixture = fixture(SWAYFX, STORED, USERS, true)?;
    let window = open(&fixture, Page::WindowBehavior)?;
    let xwayland = row(&window, XWAYLAND)?;
    ensure(
        xwayland.badges() == ["Applies after re-login"],
        &format!("  Xwayland has the badges {:?}", xwayland.badges()),
    )?;
    window.destroy();
    let window = open(&fixture, Page::Workspaces)?;
    let layout = row(&window, WORKSPACE_LAYOUT)?;
    ensure(
        layout.badges() == ["Applies after reload"],
        &format!("  the default layout has the badges {:?}", layout.badges()),
    )?;
    window.destroy();
    Ok(())
}

/// The Window Behavior page with the reload banner, checked like the pages.
pub(crate) fn check_reload_screen(screenshots: Option<&Path>, scheme: &str) -> Outcome {
    let sway = laptop();
    let (_fixture, window) = reload_waits(&sway)?;
    ensure(window.reload_banner().is_some(), "no reload banner")?;
    let directory = screenshots.map(|dir| dir.join("reload"));
    let outcome = check_page(&window, Page::WindowBehavior, directory.as_deref(), scheme);
    window.destroy();
    outcome
}
