// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The on-screen display of SwayOSD on Keyboard Shortcuts: its switch below the volume keys can be
//! turned on while SwayOSD is installed (stand-ins in a directory of the search path) and off
//! while it is stored, it turns the volume keys into `swayosd-client` bindings, and the note
//! below it says when `swayosd-server` doesn't run (a stand-in process of that name runs).

use std::os::unix::fs::PermissionsExt as _;

use super::*;

const VOLUME: &str = "shortcuts.media.volume";
const VOLUME_OSD: &str = "shortcuts.media.volume_osd";

pub(crate) fn check_swayosd() -> Vec<(String, Outcome)> {
    vec![
        (
            "swayosd: the switch is locked while SwayOSD is missing, unless it is on".to_owned(),
            check_osd_switch(),
        ),
        (
            "swayosd: the note says when its server doesn't run, and how to start it".to_owned(),
            check_osd_server(),
        ),
    ]
}

/// A directory with the executables `names` in it, which do nothing.
fn stand_in(names: &[&str]) -> Result<tempfile::TempDir, String> {
    let dir = tempfile::tempdir().map_err(|error| error.to_string())?;
    for name in names {
        let path = dir.path().join(name);
        std::fs::write(&path, "#!/bin/sh\n").map_err(|error| error.to_string())?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .map_err(|error| error.to_string())?;
    }
    Ok(dir)
}

/// The programs of the volume keys with their display.
const SWAYOSD: &[&str] = &["wpctl", "swayosd-client", "swayosd-server"];

/// The switch of the row of `key`.
fn switch_of(window: &Window, key: &str) -> Result<Switch, String> {
    let row = row(window, key)?;
    find::<Switch>(row.upcast_ref()).ok_or_else(|| format!("  {key} has no switch"))
}

/// The search path of the model with `dir` first.
fn path_with(dir: &Path) -> std::ffi::OsString {
    let mut path = dir.as_os_str().to_owned();
    if let Some(rest) = std::env::var_os("PATH") {
        path.push(":");
        path.push(rest);
    }
    path
}

/// The text of the note below the switch of the display, while it shows.
fn server_note(window: &Window) -> Option<String> {
    let content = window.content()?;
    all::<gtk::Box>(&content)
        .into_iter()
        .find(|note| note.has_css_class("st-shortcut-osd") && note.is_visible())
        .map(|note| all_texts(note.upcast_ref()).join("\n"))
}

fn check_osd_switch() -> Outcome {
    let stored = "version = 1\n\n[shortcuts.media]\nvolume = true\n";
    // Installed: the switch below the volume keys switches them to swayosd-client.
    let bin = stand_in(SWAYOSD)?;
    let fixture = fixture_with_path(stored, USERS, bin.path())?;
    let window = open(&fixture, Page::KeyboardShortcuts)?;
    let osd = row(&window, VOLUME_OSD)?;
    let switch =
        find::<Switch>(osd.upcast_ref()).ok_or_else(|| "  the display has no switch".to_owned())?;
    ensure(
        osd.is_sensitive() && server_note(&window).is_none(),
        "  the display's switch is off but grey or with a note",
    )?;
    ensure(
        list_item(&window, "Raise the volume").is_ok(),
        "  the volume keys don't raise the volume with wpctl",
    )?;
    switch.set_active(true);
    wait_for_model(&fixture.model)?;
    settle(&window)?;
    let raised = run_until(Duration::from_secs(2), || {
        list_item(&window, "Raise the volume, with an on-screen display").is_ok()
    });
    ensure(
        raised,
        "  the volume keys don't show the display once it is on",
    )?;
    let generated = fixture
        .model
        .bindings(None)
        .map(|listing| {
            listing
                .rows()
                .iter()
                .filter_map(|row| row.line.command.clone())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    ensure(
        generated
            .iter()
            .any(|command| command == "exec \"swayosd-client --output-volume raise\""),
        &format!("  the bindings are {generated:?}"),
    )?;
    window.destroy();
    // Missing: what is on can be switched off, and what is off can't be switched on.
    let stored = "version = 1\n\n[shortcuts.media]\nvolume = true\nvolume_osd = true\n";
    let fixture = super::common::fixture(SWAY, stored, USERS, true)?;
    fixture
        .model
        .set_search_path(Some(std::ffi::OsString::from("/nonexistent")));
    let window = open(&fixture, Page::KeyboardShortcuts)?;
    let locked = run_until(Duration::from_secs(5), || {
        row(&window, VOLUME_OSD)
            .is_ok_and(|row| row.badges().contains(&"Requires swayosd".to_owned()))
    });
    ensure(locked, "  the display doesn't say that it needs swayosd")?;
    // The display does what wpctl did, so the keys themselves need nothing.
    ensure(
        !row(&window, VOLUME)?
            .badges()
            .iter()
            .any(|badge| badge.contains("wpctl")),
        "  the volume keys need wpctl with the display on",
    )?;
    let osd = switch_of(&window, VOLUME_OSD)?;
    ensure(
        osd.is_sensitive(),
        "  a display that is on but not installed can't be switched off",
    )?;
    osd.set_active(false);
    wait_for_model(&fixture.model)?;
    settle(&window)?;
    ensure(
        !osd.is_sensitive(),
        "  a display that isn't installed can be switched on",
    )?;
    window.destroy();
    Ok(())
}

/// A model with `stored` and the sway config `users`, looking for programs in `dir` first.
fn fixture_with_path(stored: &str, users: &str, dir: &Path) -> Result<Fixture, String> {
    let fixture = fixture(SWAY, stored, users, true)?;
    fixture.model.set_search_path(Some(path_with(dir)));
    Ok(fixture)
}

fn check_osd_server() -> Outcome {
    let stored = "version = 1\n\n[shortcuts.media]\nvolume = true\nvolume_osd = true\n";
    let bin = stand_in(SWAYOSD)?;
    // Nothing starts the server: the note says how.
    let fixture = fixture_with_path(stored, USERS, bin.path())?;
    let window = open(&fixture, Page::KeyboardShortcuts)?;
    let note = server_note(&window).unwrap_or_default();
    ensure(
        note.contains("isn't running")
            && note.contains("\nexec swayosd-server\n")
            && note.contains("\nswaymsg exec swayosd-server"),
        &format!("  without a server the note says {note:?}"),
    )?;
    window.destroy();
    // The config starts it: the note says where.
    let users = format!("{USERS}exec swayosd-server\n");
    let fixture = fixture_with_path(stored, &users, bin.path())?;
    let window = open(&fixture, Page::KeyboardShortcuts)?;
    let note = server_note(&window).unwrap_or_default();
    ensure(
        note.contains("Your config starts it") && note.contains(":3"),
        &format!("  with an exec line the note says {note:?}"),
    )?;
    // It runs: no note.
    let server = tempfile::tempdir().map_err(|error| error.to_string())?;
    let program = server.path().join("swayosd-server");
    std::fs::copy("/usr/bin/sleep", &program).map_err(|error| error.to_string())?;
    let mut child = std::process::Command::new(&program)
        .arg("30")
        .spawn()
        .map_err(|error| error.to_string())?;
    let gone = run_until(Duration::from_secs(5), || {
        // Checked again with every change of the model.
        fixture.model.set_search_path(Some(path_with(bin.path())));
        server_note(&window).is_none()
    });
    sway_things_core::child::end(&mut child);
    ensure(gone, "  the note stays while the server runs")?;
    window.destroy();
    Ok(())
}
