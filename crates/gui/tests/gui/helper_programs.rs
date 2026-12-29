// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helper Programs: what its rows say with programs installed and missing, and their links.

use std::os::unix::fs::PermissionsExt as _;

use sway_things_core::helpers::{ENTRIES, Entry};
use sway_things_ui::{Folding, Row};

use super::*;

/// The checks of Helper Programs.
pub(crate) fn check_helper_programs() -> Vec<(String, Outcome)> {
    vec![
        (
            "helper programs: nothing installed".to_owned(),
            check_all_missing(),
        ),
        (
            "helper programs: some installed, and one of several".to_owned(),
            check_some_installed(),
        ),
        (
            "helper programs: a link opens its page".to_owned(),
            check_page_link(),
        ),
        (
            "helper programs: the checkup leads to a setting without its program".to_owned(),
            check_checkup_link(),
        ),
        (
            "helper programs: a setting without its program is locked and leads to it".to_owned(),
            check_locked_rows(),
        ),
        (
            "helper programs: a section says a missing program once".to_owned(),
            check_said_once(),
        ),
    ]
}

/// A directory with the executables `programs` in it, which do nothing.
fn stand_ins(programs: &[&str]) -> Result<tempfile::TempDir, String> {
    let bin = tempfile::tempdir().map_err(|error| error.to_string())?;
    for program in programs {
        let path = bin.path().join(program);
        std::fs::write(&path, "#!/bin/sh\n").map_err(|error| error.to_string())?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| error.to_string())?;
    }
    Ok(bin)
}

/// The page with only `programs` installed, once its rows are there.
fn page_with(programs: &[&str]) -> Result<(Fixture, tempfile::TempDir, Window), String> {
    let bin = stand_ins(programs)?;
    let fixture = fixture(SWAY, "version = 1\n", USERS, true)?;
    fixture
        .model
        .set_search_path(Some(bin.path().as_os_str().to_owned()));
    let window = open(&fixture, Page::HelperPrograms)?;
    ensure(
        run_until(Duration::from_secs(5), || {
            rows(&window).len() == ENTRIES.len()
        }),
        &format!("  {} rows, not {}", rows(&window).len(), ENTRIES.len()),
    )?;
    Ok((fixture, bin, window))
}

/// The rows of the page.
fn rows(window: &Window) -> Vec<Row> {
    window
        .content()
        .map(|content| all::<Row>(&content))
        .unwrap_or_default()
}

/// What stands in the list's row titled `title`, all of it, and its texts.
fn whole(window: &Window, title: &str) -> Result<(gtk::Widget, Vec<String>), String> {
    let row = rows(window)
        .into_iter()
        .find(|row| row.title().text() == title)
        .ok_or_else(|| format!("  no row {title}"))?;
    let whole = row.parent().ok_or("  a row outside of the list")?;
    let texts = all::<gtk::Label>(&whole)
        .iter()
        .map(|label| label.text().to_string())
        .collect();
    Ok((whole, texts))
}

/// Whether `texts` has the line `text`.
fn says(texts: &[String], text: &str) -> Outcome {
    ensure(
        texts.iter().any(|line| line == text),
        &format!("  no {text:?} among {texts:?}"),
    )
}

fn check_all_missing() -> Outcome {
    let (_fixture, _bin, window) = page_with(&[])?;
    for entry in ENTRIES {
        let title = match entry {
            Entry::One(helper) => helper.name,
            Entry::OneOf(job) => job.title.msgid(),
        };
        let (_, texts) = whole(&window, title)?;
        says(&texts, "Not installed")?;
        if matches!(entry, Entry::OneOf(_)) {
            says(&texts, "One of these is enough")?;
        }
    }
    let (_, texts) = whole(&window, "swayidle")?;
    says(
        &texts,
        "Started by Sway Things while “Lock and turn off automatically” is on",
    )?;
    window.destroy();
    Ok(())
}

fn check_some_installed() -> Outcome {
    let (_fixture, _bin, window) = page_with(&["mako", "makoctl", "swayidle"])?;
    let (_, texts) = whole(&window, "swayidle")?;
    says(&texts, "Installed")?;
    let (_, texts) = whole(&window, "swaylock")?;
    says(&texts, "Not installed")?;
    // The others are there for who wants to change, folded away.
    let (daemons, texts) = whole(&window, "Notification daemon")?;
    says(&texts, "mako installed")?;
    let folding = all::<Folding>(&daemons)
        .into_iter()
        .next()
        .ok_or("  the other daemons aren't folded away")?;
    ensure(
        folding.title() == "Also works with swaync or dunst" && !folding.is_open(),
        &format!("  the other daemons are {:?}", folding.title()),
    )?;
    window.destroy();
    Ok(())
}

fn check_page_link() -> Outcome {
    let (_fixture, _bin, window) = page_with(&[])?;
    let (row, _) = whole(&window, "swaylock")?;
    let link = all::<gtk::Label>(&row)
        .into_iter()
        .find(|label| label.has_css_class("st-linked"))
        .ok_or("  swaylock links to no page")?;
    link.emit_by_name::<bool>("activate-link", &[&Page::LockScreen.id()]);
    ensure(
        run_until(Duration::from_secs(5), || {
            window.page() == Some(Page::LockScreen)
        }),
        "  the link opened no page",
    )?;
    window.destroy();
    Ok(())
}

fn check_checkup_link() -> Outcome {
    let fixture = fixture(SWAY, "version = 1\n\n[idle]\nenabled = true\n", USERS, true)?;
    fixture
        .model
        .set_search_path(Some(std::ffi::OsString::from("/nonexistent")));
    let window = open(&fixture, Page::About)?;
    let content = window.content().ok_or("  no content")?;
    ensure(
        run_until(Duration::from_secs(10), || {
            button_labeled(&content, "Go to Setting").is_some()
        }),
        "  the missing swayidle has no Go to Setting",
    )?;
    if let Some(button) = button_labeled(&content, "Go to Setting") {
        button.emit_clicked();
    }
    ensure(
        run_until(Duration::from_secs(5), || {
            window.page() == Some(Page::LockScreen)
        }),
        "  Go to Setting opened no page",
    )?;
    window.destroy();
    Ok(())
}

/// The page `page` where only `programs` are installed, once the row of `key` is locked.
fn locked_page(
    page: Page,
    key: &str,
    programs: &[&str],
) -> Result<(Fixture, tempfile::TempDir, Window), String> {
    let bin = stand_ins(programs)?;
    let fixture = fixture(SWAY, "version = 1\n", USERS, true)?;
    fixture
        .model
        .set_search_path(Some(bin.path().as_os_str().to_owned()));
    let window = open(&fixture, page)?;
    ensure(
        run_until(Duration::from_secs(5), || {
            row(&window, key).is_ok_and(|row| row.locked().is_some())
        }),
        &format!("  {key} isn't locked"),
    )?;
    settle(&window)?;
    Ok((fixture, bin, window))
}

/// The labels of `widget` that say what to do about a missing program.
fn told(widget: &gtk::Widget) -> Vec<String> {
    all::<gtk::Label>(widget)
        .iter()
        .filter(|label| label.is_mapped())
        .map(|label| label.text().to_string())
        .filter(|text| {
            text.contains("your package manager") || text.contains("isn't in the repositories")
        })
        .collect()
}

fn check_locked_rows() -> Outcome {
    let key = "shortcuts.media.player";
    let (fixture, bin, window) = locked_page(Page::KeyboardShortcuts, key, &["wpctl"])?;
    let player = row(&window, key)?;
    ensure(
        player.badges().contains(&"Requires playerctl".to_owned()),
        &format!("  the badges are {:?}", player.badges()),
    )?;
    let switch = find::<Switch>(player.upcast_ref()).ok_or("  no switch")?;
    ensure(!switch.is_sensitive(), "  it can be switched on")?;
    let volume = row(&window, "shortcuts.media.volume")?;
    ensure(volume.locked().is_none(), "  wpctl is there, but locked")?;
    // The link leads to the program on Helper Programs, whose rows come once it has looked.
    let link = all::<gtk::Label>(player.upcast_ref())
        .into_iter()
        .find(|label| label.has_css_class("st-linked"))
        .ok_or("  no link to Helper Programs")?;
    link.emit_by_name::<bool>("activate-link", &[&"playerctl"]);
    ensure(
        run_until(Duration::from_secs(5), || {
            window.page() == Some(Page::HelperPrograms) && rows(&window).len() == ENTRIES.len()
        }),
        "  the link didn't open Helper Programs",
    )?;
    // Installed meanwhile: opening the page again looks again.
    let program = bin.path().join("playerctl");
    std::fs::write(&program, "#!/bin/sh\n").map_err(|error| error.to_string())?;
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .map_err(|error| error.to_string())?;
    window.show_page(Page::KeyboardShortcuts);
    ensure(
        run_until(Duration::from_secs(5), || switch.is_sensitive()),
        "  it stays locked once playerctl is installed",
    )?;
    drop(fixture);
    window.destroy();
    Ok(())
}

fn check_said_once() -> Outcome {
    // Every row of Style needs swaylock: the message above them says it, and no row does.
    let (_fixture, _bin, window) = locked_page(Page::LockScreen, "lock.look", &["swayidle"])?;
    let look = row(&window, "lock.look")?;
    ensure(
        look.badges().is_empty(),
        &format!("  the row says it too: {:?}", look.badges()),
    )?;
    let content = window.content().ok_or("  no content")?;
    ensure(
        all::<gtk::Label>(&content)
            .iter()
            .any(|label| label.is_mapped() && label.text().starts_with("The lock screen is")),
        "  no message above the rows of Style",
    )?;
    // Of the rows above only some need it: each names it, and the first shows what installs it.
    let locking = row(&window, "idle.lock")?;
    let before_sleep = row(&window, "idle.lock_before_sleep")?;
    for row in [&locking, &before_sleep] {
        ensure(
            row.badges() == ["Requires swaylock"],
            &format!("  the badges are {:?}", row.badges()),
        )?;
    }
    let commands = |row: &SettingRow| {
        all::<sway_things_ui::Code>(row.upcast_ref()).len() + told(row.upcast_ref()).len()
    };
    ensure(
        commands(&locking) == 1 && commands(&before_sleep) == 0,
        "  what installs swaylock isn't there once",
    )?;
    window.destroy();
    Ok(())
}
