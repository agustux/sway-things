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
    ]
}

/// The page with only `programs` installed, once its rows are there.
fn page_with(programs: &[&str]) -> Result<(Fixture, tempfile::TempDir, Window), String> {
    let bin = tempfile::tempdir().map_err(|error| error.to_string())?;
    for program in programs {
        let path = bin.path().join(program);
        std::fs::write(&path, "#!/bin/sh\n").map_err(|error| error.to_string())?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| error.to_string())?;
    }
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
