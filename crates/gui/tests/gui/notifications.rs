// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Notifications page against a stand-in notification daemon.

use sway_things_ui::small_desktop::{PanelPart, Side};

use super::*;
pub(crate) fn check_notifications() -> Vec<(String, Outcome)> {
    vec![
        (
            "notifications: Do Not Disturb follows the daemon and switches it".to_owned(),
            check_notifications_dnd(),
        ),
        (
            "notifications: the picture of the panel opens and closes".to_owned(),
            check_panel_picture(),
        ),
        (
            "notifications: one list for the buttons that show and that fold out".to_owned(),
            check_panel_buttons(),
        ),
    ]
}

const BUTTONS: &str = "notifications.swaync.buttons";
const MORE_BUTTONS: &str = "notifications.swaync.more_buttons";
const WIDGETS: &str = "notifications.swaync.widgets";

/// The Notifications page with `stored`, laid out.
fn notifications_page(stored: &str) -> Result<(Fixture, Window), String> {
    let fixture = fixture(SWAYFX, stored, USERS, true)?;
    let window = Window::with_model(&fixture.model);
    window.present();
    window.show_page(Page::Notifications);
    settle(&window)?;
    Ok((fixture, window))
}

fn names(list: &[&str]) -> Value {
    Value::List(list.iter().map(ToString::to_string).collect())
}

/// The small desktop shows the panel open, and the button beside its text closes and opens it.
fn check_panel_picture() -> Outcome {
    let (fixture, window) = notifications_page("version = 1\n")?;
    let desktop = all::<sway_things_ui::SmallDesktop>(window.upcast_ref())
        .into_iter()
        .next()
        .ok_or("  the page has no picture of the panel")?;
    ensure(desktop.is_open(), "the panel doesn't start open")?;
    for (label, open) in [("Close Panel", false), ("Open Panel", true)] {
        let button = buttons_labeled(&window, label);
        let button = button.first().ok_or(format!("  no button {label}"))?;
        button.emit_clicked();
        ensure(
            desktop.is_open() == open,
            &format!("{label} doesn't do what it says"),
        )?;
    }
    // Each change on the page shows in the picture.
    let model = &fixture.model;
    let choice = |id: &str| Value::Choice(id.to_owned());
    model.set("notifications.position", None, choice("bottom-left"));
    model.set("notifications.swaync.style", None, choice("frosted"));
    model.set(
        "notifications.swaync.corner_radius",
        None,
        Value::Integer(3),
    );
    model.set("notifications.swaync.slide", None, Value::Bool(true));
    model.set(
        "notifications.swaync.panel_width",
        None,
        Value::Integer(600),
    );
    model.set(
        WIDGETS,
        None,
        names(&["volume", "inhibitors", "mpris", "buttons-grid"]),
    );
    model.set(BUTTONS, None, names(&["sound"]));
    let follows = || {
        desktop.look().is_some_and(|look| {
            look.side == Side::Left
                && look.slides
                && look.corners == 3
                && look.first.len() == 1
                && look.width == 336
                && look.parts == [PanelPart::Volume, PanelPart::Player, PanelPart::Buttons]
        })
    };
    ensure(
        run_until(Duration::from_secs(5), follows),
        &format!(
            "the picture doesn't follow the settings: {:?}",
            desktop.look()
        ),
    )?;
    window.destroy();
    Ok(())
}

/// The list below _Buttons_ holds both settings: what is ticked goes below _More controls_, a link
/// to the row that isn't shown leads to the list, and resetting the row resets both.
fn check_panel_buttons() -> Outcome {
    let (fixture, window) = notifications_page("version = 1\n")?;
    let model = &fixture.model;
    let row = row(&window, BUTTONS)?;
    let list = all::<sway_things_ui::Checklist>(window.upcast_ref())
        .into_iter()
        .find(|list| list.check("keep-awake").is_some())
        .ok_or("  the page has no list of buttons")?;
    ensure(
        list.picked() == ["dnd", "wifi", "bluetooth", "more"],
        &format!("the list starts with {:?}", list.picked()),
    )?;
    let hint = || {
        let shown = all::<gtk::Label>(window.upcast_ref());
        shown
            .iter()
            .any(|label| label.text().contains("once “Buttons” is picked") && label.is_visible())
    };
    ensure(hint(), "nothing says that the buttons don't show yet")?;
    model.set(WIDGETS, None, names(&["buttons-grid", "title"]));
    ensure(
        run_until(Duration::from_secs(5), || !hint()),
        "the hint stays once the widget is picked",
    )?;
    let check = list.check("keep-awake").ok_or("  no check button")?;
    check.set_active(true);
    let stored = |key: &'static str| {
        let state = model.state()?;
        state.get(key, None).cloned()
    };
    ensure(
        run_until(Duration::from_secs(5), || {
            stored(MORE_BUTTONS) == Some(names(&["keep-awake"]))
        }),
        &format!("ticking one stored {:?}", stored(MORE_BUTTONS)),
    )?;
    let link = Link::parse(MORE_BUTTONS, Registry::builtin()).map_err(|error| error.to_string())?;
    window.open_link(&link);
    ensure(
        run_until(Duration::from_secs(5), || {
            row.parent()
                .is_some_and(|item| item.has_css_class(style::HIGHLIGHT))
        }),
        "a link to what folds out doesn't lead to the list",
    )?;
    row.reset();
    ensure(
        run_until(Duration::from_secs(5), || {
            stored(MORE_BUTTONS).is_none() && stored(BUTTONS).is_none()
        }),
        "a reset doesn't reset both",
    )?;
    ensure(
        run_until(Duration::from_secs(5), || {
            list.picked() == ["dnd", "wifi", "bluetooth", "more"]
        }),
        &format!("the list shows {:?} after the reset", list.picked()),
    )?;
    window.destroy();
    Ok(())
}

/// A section of swaync's settings, and one of its settings.
const FOLDED: &str = "swaync-control-center";
const IN_FOLDED: &str = "notifications.swaync.panel_width";

/// The Notifications page against a stand-in swaync on a private bus: the switch shows its Do
/// Not Disturb, switches it and follows a change made elsewhere, the test notification reaches
/// it, and only swaync's sections show, the folded one still folded.
fn check_notifications_dnd() -> Outcome {
    use sway_things_core::notifications::files::Files;
    use sway_things_core::notifications::stand_in::StandIn as DaemonStandIn;
    use sway_things_core::notifications::{Daemon, Notifications};
    let mut stand_in = DaemonStandIn::start().map_err(|error| error.to_string())?;
    async_io::block_on(stand_in.run(Daemon::Swaync, false)).map_err(|error| error.to_string())?;
    let page_bus = async_io::block_on(stand_in.connect()).map_err(|error| error.to_string())?;
    let test_bus = Notifications::new(
        async_io::block_on(stand_in.connect()).map_err(|error| error.to_string())?,
    );
    let server = async_io::block_on(test_bus.server())
        .map_err(|error| error.to_string())?
        .ok_or("  no stand-in daemon")?;
    let dir = tempfile::tempdir().map_err(|error| error.to_string())?;
    let paths = Paths::new(
        &dir.path().join("config"),
        &dir.path().join("state"),
        "host",
    )
    .map_err(|error| error.to_string())?;
    let locations = Locations::new(
        &dir.path().join("sway/sway-things"),
        &dir.path().join("state"),
    );
    let mut applier = Applier::without_session(
        State::load(Registry::builtin(), paths),
        locations.clone(),
        SwayValidator::with_program("true"),
        SWAY,
    );
    let home = dir.path().join("home");
    applier.sessions_mut().daemon().set_files(
        Files::new(Some(home.clone()), &home.join(".config")),
        Some(Notifications::new(page_bus)),
    );
    let main = dir.path().join("sway/config");
    let files = MemoryFiles::new().file(
        main.to_string_lossy().as_ref(),
        format!(
            "bindsym $mod+n exec swaync-client -t -sw\ninclude {}/*.conf\n",
            locations.directory().display()
        ),
    );
    let status = IncludeStatus::detect(Some(&main), &files, &locations);
    let model = Model::with_applier(applier, status);
    // One of swaync's sections is folded from the start.
    model.set_collapsed(Page::Notifications, FOLDED, true);
    let window = Window::with_model(&model);
    window.present();
    window.show_page(Page::Notifications);
    settle(&window)?;
    let content = window.content().ok_or("  no content pane")?;
    let switch = all::<Switch>(&content)
        .into_iter()
        .next()
        .ok_or("  the page has no switch")?;
    let ready = run_until(Duration::from_secs(5), || switch.is_sensitive());
    ensure(ready, "the Do Not Disturb switch never became usable")?;
    switch.set_active(true);
    let on = run_until(Duration::from_secs(5), || {
        async_io::block_on(test_bus.dnd(&server)).unwrap_or(false)
    });
    ensure(on, "the switch didn't turn swaync's Do Not Disturb on")?;
    async_io::block_on(test_bus.set_dnd(&server, false)).map_err(|error| error.to_string())?;
    let followed = run_until(Duration::from_secs(8), || !switch.active());
    ensure(followed, "the switch didn't follow swaync's Do Not Disturb")?;
    let test = buttons_labeled(&window, "Send Test Notification");
    let test = test.first().ok_or("  no Send Test Notification button")?;
    test.emit_clicked();
    let sent = run_until(Duration::from_secs(5), || {
        !stand_in.record().notified.is_empty()
    });
    ensure(sent, "the test notification didn't reach swaync")?;
    let shown = |key: &str| row(&window, key).map(|row| row.is_mapped());
    let sections = run_until(Duration::from_secs(5), || {
        shown("notifications.swaync.width") == Ok(true)
            && shown("notifications.mako.width") == Ok(false)
    });
    ensure(sections, "the page doesn't show swaync's sections only")?;
    // The stand-in wasn't started with our files: how to restart it is there to copy, and stays the
    // same block while the page looks again every three seconds.
    let restart = || {
        all::<sway_things_ui::Code>(&content)
            .into_iter()
            .find(|code| code.text().contains("swaync/config.json"))
    };
    ensure(
        run_until(Duration::from_secs(5), || restart().is_some()),
        "no command to copy that restarts swaync with our files",
    )?;
    let before = restart();
    run_until(Duration::from_secs(4), || false);
    ensure(
        restart() == before,
        "the note was made anew without a change",
    )?;
    // A binding of the user's that opens the panel past our hook matters once it slides.
    let instead = || {
        all::<sway_things_ui::Code>(&content)
            .into_iter()
            .any(|code| code.text() == "bindsym $mod+n exec sway-things hook panel")
    };
    ensure(!instead(), "the page changes a binding without need")?;
    model.set("notifications.swaync.slide", None, Value::Bool(true));
    ensure(
        run_until(Duration::from_secs(5), instead),
        "nothing says what to write in place of the binding",
    )?;
    let view = page_view(&window).ok_or("  no page")?;
    let folded = view
        .sections()
        .into_iter()
        .find(|(id, _, _)| id == FOLDED)
        .ok_or("  the folded section is missing")?;
    ensure(
        folded.1.is_mapped() && !folded.2 && shown(IN_FOLDED) == Ok(false),
        "a folded section unfolded when the daemon was read",
    )?;
    window.destroy();
    Ok(())
}
