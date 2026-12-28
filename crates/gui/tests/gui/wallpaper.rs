// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Wallpaper page: the preview of the displays, the pictures of the wallpaper folder, the
//! way back to the default, and the notice about wallpaper tools that the user's config starts.

use super::*;
use gtk::gdk;
use gtk::glib::translate::IntoGlib as _;
use sway_things_core::registry::wallpaper::FOLDER;
use sway_things_core::wallpaper::PICTURES;
use sway_things_ui::{Check, Message, Segments, tile};

pub(crate) fn check_wallpaper() -> Vec<(String, Outcome)> {
    vec![
        (
            "wallpaper: a picture for one display".to_owned(),
            check_wallpaper_picker(),
        ),
        (
            "wallpaper: the displays side by side, as on the Displays page".to_owned(),
            check_wallpaper_arrangement(DESK_OUTPUTS, &[(LEFT, "DP-4"), (RIGHT, "DP-5")]),
        ),
        (
            "wallpaper: displays above, turned and scaled, as on the Displays page".to_owned(),
            check_wallpaper_arrangement(
                STACKED_OUTPUTS,
                &[(LEFT, "DP-4"), (RIGHT, "DP-5"), (PANEL, "eDP-1")],
            ),
        ),
        (
            "wallpaper: the config's PNG comes back by its tile, Use Default and Reset page"
                .to_owned(),
            check_wallpaper_default("png"),
        ),
        (
            "wallpaper: the config's WebP comes back, and says it can't be read".to_owned(),
            check_wallpaper_default("webp"),
        ),
        (
            "wallpaper: a fit alone keeps the config's picture".to_owned(),
            check_wallpaper_fit_alone(),
        ),
        (
            "wallpaper: a click shows a picture of a collection".to_owned(),
            check_collections(),
        ),
        (
            "wallpaper: a collection says that it is in use, or offers it".to_owned(),
            check_use(),
        ),
        (
            "wallpaper: a new collection gets its name where a picture is added".to_owned(),
            check_new_from_picture(),
        ),
        (
            "wallpaper: the tabs stay where they are clicked".to_owned(),
            check_tabs_stay(),
        ),
        (
            "wallpaper: a search leads to the part for the setting".to_owned(),
            check_search_leads(),
        ),
        (
            "wallpaper: another unit keeps the interval".to_owned(),
            check_interval_unit(),
        ),
        (
            "wallpaper: a collection is sorted and leaves pictures out".to_owned(),
            check_open_collection(),
        ),
        (
            "wallpaper: quick edits of a collection all count".to_owned(),
            check_quick_edits(),
        ),
        (
            "wallpaper: the pictures of a folder come and go with it".to_owned(),
            check_folder_of_collection(),
        ),
        (
            "wallpaper: a collection gets another name".to_owned(),
            check_collection_name(),
        ),
        (
            "wallpaper: nothing moves when a picture is picked".to_owned(),
            check_nothing_moves(),
        ),
        (
            "wallpaper: without the include line, nothing can be changed and says why".to_owned(),
            check_locked(),
        ),
        (
            "wallpaper: a folder that is missing leads to another one".to_owned(),
            check_missing_folder(),
        ),
        (
            "wallpaper: what went wrong is said where one clicked".to_owned(),
            check_trouble(),
        ),
        (
            "wallpaper: a tool of the config is managed externally".to_owned(),
            check_wallpaper_notice(),
        ),
    ]
}

/// The screen of a laptop, without a serial, so it is stored by its name.
pub(crate) const LAPTOP_SCREEN: &str = r#"[{"name": "eDP-1", "make": "BOE", "model": "0x0BCA",
  "serial": "Unknown", "active": true, "primary": false,
  "modes": [{"width": 1920, "height": 1080, "refresh": 60000}],
  "current_mode": {"width": 1920, "height": 1080, "refresh": 60000},
  "rect": {"x": 0, "y": 0, "width": 1920, "height": 1080}}]"#;

/// A monitor, one turned on its side right of it at 150 %, and a laptop panel at 200 % below,
/// toward the middle.
const STACKED_OUTPUTS: &str = r#"[
  {"name": "DP-4", "active": true, "primary": false, "make": "Samsung", "model": "LF27T850",
   "serial": "A1", "scale": 1.0, "transform": "normal", "focused": true,
   "modes": [{"width": 2560, "height": 1440, "refresh": 59951}],
   "current_mode": {"width": 2560, "height": 1440, "refresh": 59951},
   "rect": {"x": 0, "y": 0, "width": 2560, "height": 1440}},
  {"name": "DP-5", "active": true, "primary": false, "make": "Samsung", "model": "LF27T850",
   "serial": "B2", "scale": 1.5, "transform": "90",
   "modes": [{"width": 2560, "height": 1440, "refresh": 59951}],
   "current_mode": {"width": 2560, "height": 1440, "refresh": 59951},
   "rect": {"x": 2560, "y": 0, "width": 960, "height": 1707}},
  {"name": "eDP-1", "active": true, "primary": false, "make": "BOE", "model": "0x0BCA",
   "serial": "C3", "scale": 2.0, "transform": "normal",
   "modes": [{"width": 2880, "height": 1800, "refresh": 60000}],
   "current_mode": {"width": 2880, "height": 1800, "refresh": 60000},
   "rect": {"x": 560, "y": 1440, "width": 1440, "height": 900}}
]"#;

/// Where the tiles of `tiles` are, each by its name, relative to the first one and in its size:
/// x, y, width and height. Tiles are a pixel in from their output's edges on both pages.
fn relative_places(tiles: &[(String, gtk::Widget)]) -> Vec<(String, [f64; 4])> {
    let bounds: Vec<(String, [f64; 4])> = tiles
        .iter()
        .filter_map(|(name, tile)| {
            let parent = tile.parent()?;
            let bounds = tile.compute_bounds(&parent)?;
            Some((
                name.clone(),
                [
                    f64::from(bounds.x()) - 1.0,
                    f64::from(bounds.y()) - 1.0,
                    f64::from(bounds.width()) + 2.0,
                    f64::from(bounds.height()) + 2.0,
                ],
            ))
        })
        .collect();
    let Some((_, [x, y, width, height])) = bounds.first().cloned() else {
        return Vec::new();
    };
    bounds
        .into_iter()
        .map(|(name, [tx, ty, tw, th])| {
            (
                name,
                [(tx - x) / width, (ty - y) / height, tw / width, th / height],
            )
        })
        .collect()
}

/// The tiles of the Wallpaper page of `window` place the outputs of `outputs` as the Displays
/// page does: the same places and sizes, relative to each other, of each output in `shown`
/// (its identifier and its connector). Outputs that are off don't show on the Wallpaper page.
fn check_wallpaper_arrangement(outputs: &str, shown: &[(&str, &str)]) -> Outcome {
    let sway = with_outputs(&[outputs]);
    let fixture = displays_fixture(&sway, "version = 1\n")?;
    let window = open(&fixture, Page::Displays)?;
    let (arrangement, _) = displays(&window)?;
    let on_displays: Vec<(String, gtk::Widget)> = arrangement
        .canvas()
        .tiles()
        .into_iter()
        .filter_map(|(id, tile)| {
            let (_, name) = shown.iter().find(|(known, _)| *known == id)?;
            Some(((*name).to_owned(), tile.upcast()))
        })
        .collect();
    let displays_places = relative_places(&on_displays);

    window.show_page(Page::Wallpaper);
    settle(&window)?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let on_wallpaper = || -> Vec<(String, gtk::Widget)> {
        let tiles: Vec<(String, gtk::Widget)> = all::<gtk::Button>(&content)
            .into_iter()
            .filter(|button| button.has_css_class("st-wallpaper-tile"))
            .filter_map(|tile| {
                let tooltip = tile.tooltip_text()?;
                let name = tooltip.rsplit(" \u{b7} ").next()?.to_owned();
                Some((name, tile.upcast()))
            })
            .collect();
        // In the order of the Displays page.
        shown
            .iter()
            .filter_map(|(_, name)| tiles.iter().find(|(known, _)| known == name).cloned())
            .chain(
                tiles
                    .iter()
                    .filter(|(known, _)| !shown.iter().any(|(_, name)| name == known))
                    .cloned(),
            )
            .collect()
    };
    // Every tile there and placed.
    let ready = run_until(Duration::from_secs(5), || {
        let tiles = on_wallpaper();
        tiles.len() == shown.len() && tiles.iter().all(|(_, tile)| tile.width() > 1)
    });
    let names: Vec<String> = on_wallpaper().into_iter().map(|(name, _)| name).collect();
    ensure(ready, &format!("  the Wallpaper page shows {names:?}"))?;
    let wallpaper_places = relative_places(&on_wallpaper());
    let alike = displays_places.len() == shown.len()
        && displays_places
            .iter()
            .zip(&wallpaper_places)
            .all(|((a, on_a), (b, on_b))| {
                a == b && on_a.iter().zip(on_b).all(|(x, y)| (x - y).abs() < 0.03)
            });
    ensure(
        alike,
        &format!(
            "  the Displays page places {displays_places:?}, the Wallpaper page {wallpaper_places:?}"
        ),
    )?;
    window.destroy();
    Ok(())
}

/// A wallpaper folder with two pictures, a file that isn't one, and a subfolder with a picture.
fn wallpaper_folder() -> Result<tempfile::TempDir, String> {
    let pictures = tempfile::tempdir().map_err(|error| error.to_string())?;
    for name in ["a.png", "b.jpg", "notes.txt"] {
        std::fs::write(pictures.path().join(name), b"").map_err(|error| error.to_string())?;
    }
    std::fs::create_dir(pictures.path().join("Holidays")).map_err(|error| error.to_string())?;
    std::fs::write(pictures.path().join("Holidays/c.webp"), b"")
        .map_err(|error| error.to_string())?;
    Ok(pictures)
}

/// The preview shows the screen of the session; switched to one display at a time, the tile of
/// the display is the one edited. The pictures of the wallpaper folder and its subfolders are
/// offered, and picking one sets it for that display and selects it.
fn check_wallpaper_picker() -> Outcome {
    let pictures = wallpaper_folder()?;
    let sway = with_outputs(&[LAPTOP_SCREEN]);
    let stored = format!(
        "{STORED}\n[app]\nwallpaper_folder = {:?}\n",
        pictures.path().display().to_string()
    );
    let fixture = displays_fixture(&sway, &stored)?;
    let window = open(&fixture, Page::Wallpaper)?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let same = all::<Switch>(&content)
        .into_iter()
        .next()
        .ok_or_else(|| "  no switch for all displays".to_owned())?;
    ensure(same.active(), "  the displays start out edited one by one")?;
    let tiles = || -> Vec<gtk::Button> {
        all::<gtk::Button>(&content)
            .into_iter()
            .filter(|button| button.has_css_class("st-wallpaper-tile"))
            .collect()
    };
    let shown = run_until(Duration::from_secs(5), || tiles().len() == 1);
    let names: Vec<String> = tiles()
        .iter()
        .filter_map(|tile| tile.tooltip_text().map(Into::into))
        .collect();
    ensure(
        shown && names == ["BOE 0x0BCA · eDP-1"],
        &format!("  the preview shows {names:?}"),
    )?;
    let pictures_shown = || pictures_of(&content);
    let loaded = run_until(Duration::from_secs(5), || pictures_shown().len() == 2);
    ensure(
        loaded,
        &format!("  {} pictures are offered", pictures_shown().len()),
    )?;
    let holidays = row_of(&content, "Holidays").ok_or("  no row for the subfolder")?;
    ensure(
        all::<gtk::FlowBoxChild>(&holidays).len() == 1,
        "  the row of the subfolder doesn't have its picture",
    )?;

    same.set_active(false);
    settle(&window)?;
    ensure(
        tiles().iter().any(|tile| tile.has_css_class("st-editing")),
        "  the display isn't marked as edited",
    )?;
    let second = pictures_shown()
        .into_iter()
        .nth(1)
        .ok_or_else(|| "  no second picture".to_owned())?;
    second.emit_activate();
    wait_for_model(&fixture.model)?;
    let path = pictures.path().join("b.jpg");
    let expected = format!("output \"eDP-1\" bg \"'{}'\" fill #000000", path.display());
    ensure(
        sway.commands().last() == Some(&expected),
        &format!("  sent {:?}", sway.commands()),
    )?;
    let image = Registry::builtin()
        .get("wallpaper.image")
        .ok_or_else(|| "  no wallpaper image".to_owned())?;
    let view = fixture
        .model
        .view(image, Some("eDP-1"))
        .ok_or_else(|| "  no settings".to_owned())?;
    ensure(
        view.source
            == Source::Stored {
                layer: Layer::Host,
                for_type: false,
            },
        &format!("  the display's image comes from {:?}", view.source),
    )?;
    settle(&window)?;
    let selected = pictures_shown().into_iter().nth(1);
    ensure(
        selected.is_some_and(|picture| tile::is_picked(&picture)),
        "the picture in use isn't selected",
    )?;
    let title = all::<gtk::Label>(&content)
        .into_iter()
        .any(|label| label.has_css_class("st-wallpaper-title") && label.text() == "b.jpg");
    ensure(title, "  the picture in use isn't named")?;
    window.destroy();
    Ok(())
}

/// The row of the folder or collection `name`.
fn row_of(content: &gtk::Widget, name: &str) -> Option<gtk::Widget> {
    let title = all::<gtk::Label>(content)
        .into_iter()
        .find(|label| label.has_css_class("st-heading") && label.text() == name)?;
    std::iter::successors(title.parent(), WidgetExt::parent)
        .find(|widget| widget.has_css_class("st-wallpaper-shelf"))
}

/// The pictures of the row of the _Default_ tile, after it. The other rows don't count.
fn pictures_of(content: &gtk::Widget) -> Vec<gtk::FlowBoxChild> {
    let children = all::<gtk::FlowBoxChild>(content);
    let is_default = |child: &gtk::FlowBoxChild| child.widget_name() == DEFAULT_TILE;
    let Some(grid) = children
        .iter()
        .find(|child| is_default(child))
        .and_then(WidgetExt::parent)
    else {
        return Vec::new();
    };
    children
        .into_iter()
        .filter(|child| child.parent().as_ref() == Some(&grid) && !is_default(child))
        .collect()
}

/// The widget name of the _Default_ tile.
const DEFAULT_TILE: &str = "st-wallpaper-default";

/// A picture of 16×10 pixels as PNG at `path`.
fn write_png(path: &Path) -> Outcome {
    let pixbuf = gtk::gdk_pixbuf::Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, false, 8, 16, 10)
        .ok_or_else(|| "  no pixbuf".to_owned())?;
    pixbuf.fill(0x2855_77ff);
    pixbuf
        .savev(path, "png", &[])
        .map_err(|error| format!("  the PNG wasn't written: {error}"))
}

/// The user's config sets a picture outside the wallpaper folder (`extension`: a PNG that can be
/// read, or a WebP that can't). It shows as the default, selected, with where it comes from;
/// after another picture is picked, the _Default_ tile, _Use Default_ and _Reset Page…_ each
/// bring it back and send the user's line.
fn check_wallpaper_default(extension: &str) -> Outcome {
    let pictures = wallpaper_folder()?;
    let backgrounds = tempfile::tempdir().map_err(|error| error.to_string())?;
    let original = backgrounds.path().join(format!("original.{extension}"));
    if extension == "png" {
        write_png(&original)?;
    } else {
        // No loader reads an empty file, like swaybg without the WebP loader.
        std::fs::write(&original, b"").map_err(|error| error.to_string())?;
    }
    let sway = with_outputs(&[LAPTOP_SCREEN]);
    let stored = format!(
        "{STORED}\n[app]\nwallpaper_folder = {:?}\n",
        pictures.path().display().to_string()
    );
    let users = format!("{USERS}output * bg {} fill #102030\n", original.display());
    let fixture = fixture_in(SWAY, &stored, &users, true, Some(&sway))?;
    let known = run_until(Duration::from_secs(5), || fixture.model.outputs_known());
    ensure(known, "  the outputs weren't read within 5 s")?;
    let window = open(&fixture, Page::Wallpaper)?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let loaded = run_until(Duration::from_secs(5), || pictures_of(&content).len() == 2);
    ensure(loaded, "  the pictures weren't listed within 5 s")?;
    let page = DefaultPage {
        use_default: button_labeled(&content, "Use Default")
            .ok_or_else(|| "  no Use Default button".to_owned())?,
        reset_page: page_view(&window)
            .and_then(|view| view.reset_button().cloned())
            .ok_or_else(|| "  no Reset page button".to_owned())?,
        name: format!("original.{extension}"),
        users_line: format!("output * bg \"'{}'\" fill #102030", original.display()),
        window: &window,
        content,
        fixture: &fixture,
        sway: &sway,
    };

    page.shows_default("at first")?;
    // The warning that the picture can't be read comes once it was tried.
    let warned = run_until(Duration::from_secs(5), || {
        page.labeled("st-wallpaper-warning")
            .iter()
            .any(|text| text.starts_with(&format!("{} can’t be read", page.name)))
            == (extension == "webp")
    });
    ensure(
        warned,
        &format!(
            "  the warning shows {:?}",
            page.labeled("st-wallpaper-warning")
        ),
    )?;

    page.pick_another("tile")?;
    page.default_tile()
        .ok_or_else(|| "  no Default tile".to_owned())?
        .emit_activate();
    page.back("the Default tile")?;

    page.pick_another("button")?;
    page.use_default.emit_clicked();
    page.back("Use Default")?;

    page.pick_another("page")?;
    fixture.model.reset_page(Page::Wallpaper);
    page.back("Reset page")?;
    ensure(
        !page.reset_page.is_sensitive(),
        "  after Reset page: the wallpaper folder is still stored",
    )?;
    window.destroy();
    Ok(())
}

/// The user's config sets a picture, and only the fit is changed on the page: the picture stays,
/// drawn with the new fit, and _Use Default_ goes back to the user's line.
fn check_wallpaper_fit_alone() -> Outcome {
    let backgrounds = tempfile::tempdir().map_err(|error| error.to_string())?;
    let original = backgrounds.path().join("original.png");
    write_png(&original)?;
    let sway = with_outputs(&[LAPTOP_SCREEN]);
    let users = format!("{USERS}output * bg {} fill #102030\n", original.display());
    let fixture = fixture_in(SWAY, STORED, &users, true, Some(&sway))?;
    let known = run_until(Duration::from_secs(5), || fixture.model.outputs_known());
    ensure(known, "  the outputs weren't read within 5 s")?;
    let window = open(&fixture, Page::Wallpaper)?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let fit = all::<gtk::ToggleButton>(&content)
        .into_iter()
        .find(|button| button.label().as_deref() == Some("Fit"))
        .ok_or_else(|| "  no Fit button".to_owned())?;
    fit.set_active(true);
    wait_for_model(&fixture.model)?;
    settle(&window)?;
    let expected = format!("output * bg \"'{}'\" fit #102030", original.display());
    ensure(
        sway.commands().last() == Some(&expected),
        &format!("  sent {:?}", sway.commands()),
    )?;
    let image = Registry::builtin()
        .get("wallpaper.image")
        .ok_or_else(|| "  no wallpaper image".to_owned())?;
    let view = fixture
        .model
        .view(image, None)
        .map(|view| (view.source, view.value));
    ensure(
        matches!(&view, Some((Source::Stored { .. }, Value::Text(text))) if *text == original.display().to_string()),
        &format!("  the image is {view:?}"),
    )?;
    let use_default = button_labeled(&content, "Use Default")
        .ok_or_else(|| "  no Use Default button".to_owned())?;
    ensure(use_default.is_sensitive(), "  Use Default isn't offered")?;
    use_default.emit_clicked();
    wait_for_model(&fixture.model)?;
    let users_line = format!("output * bg \"'{}'\" fill #102030", original.display());
    ensure(
        sway.commands().last() == Some(&users_line),
        &format!("  Use Default sent {:?}", sway.commands().last()),
    )?;
    window.destroy();
    Ok(())
}

/// The Wallpaper page with the collections _Evening_, of the first of three pictures, and
/// _Nature_, of all of them.
struct Collections {
    window: Window,
    content: gtk::Widget,
    fixture: Fixture,
    /// Runs as long as the page.
    _sway: FakeSway,
    pictures: tempfile::TempDir,
}

impl Collections {
    fn new(more: &str) -> Result<Self, String> {
        Self::with(more, true)
    }

    /// With the include line only if `include`.
    fn with(more: &str, include: bool) -> Result<Self, String> {
        let pictures = tempfile::tempdir().map_err(|error| error.to_string())?;
        let mut paths = Vec::new();
        for name in ["a", "b", "c"] {
            let path = pictures.path().join(format!("{name}.png"));
            write_png(&path)?;
            paths.push(path.display().to_string());
        }
        let sway = with_outputs(&[LAPTOP_SCREEN]);
        let stored = format!(
            "{STORED}\n[collection.Evening]\npictures = [{:?}]\n[collection.Nature]\n\
             pictures = {paths:?}\n{more}",
            paths[0]
        );
        let fixture = fixture_in(SWAY, &stored, USERS, include, Some(&sway))?;
        let known = run_until(Duration::from_secs(5), || fixture.model.outputs_known());
        ensure(known, "  the outputs weren't read within 5 s")?;
        let window = open(&fixture, Page::Wallpaper)?;
        let content = window
            .content()
            .ok_or_else(|| "  no content pane".to_owned())?;
        let page = Self {
            window,
            content,
            fixture,
            _sway: sway,
            pictures,
        };
        page.pick_tab(1)?;
        Ok(page)
    }

    /// Goes to the tab at `at`: the pictures, the collections or the colors.
    fn pick_tab(&self, at: usize) -> Outcome {
        self.tabs()?.pick(at);
        settle(&self.window)
    }

    fn tabs(&self) -> Result<Segments, String> {
        all::<Segments>(&self.content)
            .into_iter()
            .find(|tabs| tabs.has_css_class("st-tabs"))
            .ok_or_else(|| "  no tabs".to_owned())
    }

    /// The buttons with a menu that are called `tooltip`.
    fn named_menus(&self, tooltip: &str) -> Vec<gtk::MenuButton> {
        all::<gtk::MenuButton>(&self.content)
            .into_iter()
            .filter(|button| button.tooltip_text().as_deref() == Some(tooltip))
            .collect()
    }

    fn named(&self, tooltip: &str) -> Vec<gtk::Button> {
        all::<gtk::Button>(&self.content)
            .into_iter()
            .filter(|button| button.tooltip_text().as_deref() == Some(tooltip))
            .collect()
    }

    /// The button with `label` on the page, not one of a menu that is closed.
    fn drawn(&self, label: &str) -> Option<gtk::Button> {
        all::<gtk::Button>(&self.content)
            .into_iter()
            .find(|button| button.is_drawable() && button.label().as_deref() == Some(label))
    }

    fn row(&self, name: &str) -> Result<gtk::Widget, String> {
        row_of(&self.content, name).ok_or_else(|| format!("  no row for {name}"))
    }

    /// Opens _Nature_ with “Show All”.
    fn open_nature(&self) -> Outcome {
        button_labeled(&self.row("Nature")?, "Show All")
            .ok_or("  no way to its pictures")?
            .emit_clicked();
        settle(&self.window)
    }

    /// The pictures of the open collection.
    fn members(&self) -> Vec<gtk::FlowBoxChild> {
        all::<Check>(&self.content)
            .iter()
            .filter_map(|check| check.ancestor(gtk::FlowBoxChild::static_type()))
            .filter_map(|child| child.downcast().ok())
            .collect()
    }

    /// The value `key` has for _Nature_, or for `name`.
    fn stored(&self, key: &str, name: Option<&str>) -> Option<Value> {
        self.fixture.model.state()?.get(key, name).cloned()
    }

    /// The names of the pictures in `key` of _Nature_, without the end.
    fn listed(&self, key: &str) -> String {
        match self.stored(key, Some("Nature")) {
            Some(Value::List(entries)) => entries
                .iter()
                .filter_map(|entry| Path::new(entry).file_stem()?.to_str())
                .collect(),
            _ => String::new(),
        }
    }

    fn wait(&self) -> Outcome {
        wait_for_model(&self.fixture.model)?;
        settle(&self.window)
    }
}

/// A click on a picture in the row of a collection shows that one, and marks it there alone.
/// “Show All” leads to all of its pictures and back.
fn check_collections() -> Outcome {
    let page = Collections::new("")?;
    let tiles = |name: &str| -> Result<Vec<gtk::FlowBoxChild>, String> {
        Ok(all::<gtk::FlowBoxChild>(&page.row(name)?))
    };
    tiles("Nature")?
        .get(1)
        .ok_or("  no second picture")?
        .emit_activate();
    page.wait()?;
    let shown = page.stored("wallpaper.collection", None);
    ensure(
        shown == Some(Value::Text("Nature".to_owned())),
        &format!("  a click on its picture shows {shown:?}"),
    )?;
    ensure(
        run_until(Duration::from_secs(5), || {
            tiles("Nature").is_ok_and(|tiles| tiles.get(1).is_some_and(tile::is_picked))
        }),
        "  the picture shown isn't the one marked",
    )?;
    ensure(
        !tiles("Evening")?.iter().any(tile::is_picked),
        "  another collection is marked as well",
    )?;
    let title = all::<gtk::Label>(&page.content)
        .into_iter()
        .any(|label| label.has_css_class("st-wallpaper-title") && label.text() == "b.png");
    ensure(title, "  the picture shown isn't named")?;

    page.open_nature()?;
    ensure(page.row("Evening").is_err(), "  the other collections stay")?;
    let back = page.named("All Collections");
    let back = back.first().ok_or("  no way back")?;
    ensure(back.is_focus(), "  the focus isn't on the way back")?;
    ensure(
        page.members().len() == 3 && page.members().get(1).is_some_and(tile::is_picked),
        "  its pictures aren't there, or none is marked",
    )?;
    back.emit_clicked();
    settle(&page.window)?;
    let all_button = button_labeled(&page.row("Nature")?, "Show All");
    ensure(
        all_button.is_some_and(|button| button.is_focus()),
        "  the way back doesn't lead to the collection",
    )?;
    page.window.destroy();
    Ok(())
}

/// In an open collection, a picture loses its tick and doesn't take turns any more, the buttons on
/// the corners take one out, and Alt with an arrow key sorts them.
fn check_open_collection() -> Outcome {
    let page = Collections::new("order = \"in_order\"\nchange = \"never\"\n")?;
    page.open_nature()?;
    let check = |at: usize| {
        let checks = all::<Check>(&page.content);
        checks.get(at).cloned().ok_or("  no box on the picture")
    };
    check(1)?.set_active(false);
    page.wait()?;
    ensure(
        page.listed("collection.left_out") == "b" && page.listed("collection.pictures") == "abc",
        "  a picture without its tick isn't left out",
    )?;
    ensure(
        page.members()
            .get(1)
            .is_some_and(|child| child.has_css_class("st-left-out")),
        "  nothing says that the picture is left out",
    )?;
    check(1)?.set_active(true);
    page.wait()?;
    ensure(
        page.listed("collection.left_out").is_empty(),
        "  the picture isn't taken back in",
    )?;

    let members = page.members();
    let first = members.first().ok_or("  no pictures")?;
    first.grab_focus();
    let sort = || -> Result<String, String> {
        ensure(
            press_in_grid(first, gdk::Key::Right, gdk::ModifierType::ALT_MASK),
            "  Alt and an arrow key do nothing",
        )?;
        page.wait()?;
        Ok(page.listed("collection.pictures"))
    };
    let sorted = (sort()?, sort()?);
    ensure(
        sorted == ("bac".to_owned(), "bca".to_owned()),
        &format!("  sorted to {sorted:?}"),
    )?;
    ensure(
        page.members().get(2) == Some(first) && first.is_focus(),
        "  the picture that moved lost the focus",
    )?;

    page.named("Remove from Collection")
        .get(2)
        .ok_or("  no button to take a picture out")?
        .emit_clicked();
    page.wait()?;
    ensure(
        page.listed("collection.pictures") == "bc" && page.members().len() == 2,
        "  the button doesn't take the picture out",
    )?;
    let undo = button_labeled(page.window.upcast_ref(), "Undo").ok_or("  no way to undo it")?;
    undo.emit_clicked();
    page.wait()?;
    ensure(
        page.listed("collection.pictures") == "bca" && page.members().len() == 3,
        "  the picture isn't back in its place",
    )?;
    page.window.destroy();
    Ok(())
}

/// Presses `key` with `held` in the grid of `child`, as if it had the focus.
fn press_in_grid(child: &gtk::FlowBoxChild, key: gdk::Key, held: gdk::ModifierType) -> bool {
    let Some(grid) = child.parent() else {
        return false;
    };
    let controllers = grid.observe_controllers();
    (0..controllers.n_items())
        .filter_map(|at| {
            controllers
                .item(at)
                .and_downcast::<gtk::EventControllerKey>()
        })
        .any(|keys| keys.emit_by_name::<bool>("key-pressed", &[&key.into_glib(), &0u32, &held]))
}

/// What is done quickly one after the other all counts, though nothing of it is stored yet.
fn check_quick_edits() -> Outcome {
    let page = Collections::new("order = \"in_order\"\nchange = \"never\"\n")?;
    page.open_nature()?;
    let checks = all::<Check>(&page.content);
    for check in checks.iter().take(2) {
        check.set_active(false);
    }
    page.wait()?;
    ensure(
        page.listed("collection.left_out") == "ab",
        &format!("  left out: {}", page.listed("collection.left_out")),
    )?;
    let remove = page.named("Remove from Collection");
    for button in remove.iter().take(2) {
        button.emit_clicked();
    }
    page.wait()?;
    ensure(
        page.listed("collection.pictures") == "c" && page.listed("collection.left_out").is_empty(),
        &format!("  left: {}", page.listed("collection.pictures")),
    )?;
    page.window.destroy();
    Ok(())
}

/// The pictures of a folder in a collection show once it was read, also one that came later. They
/// leave with the folder, and come back with it.
fn check_folder_of_collection() -> Outcome {
    let page = Collections::new("")?;
    let folder = page.pictures.path().join("Lakes");
    std::fs::create_dir(&folder).map_err(|error| error.to_string())?;
    write_png(&folder.join("d.png"))?;
    let entries = |entries: &[&Path]| {
        let entries = entries.iter().map(|path| path.display().to_string());
        Value::List(entries.collect())
    };
    let model = &page.fixture.model;
    model.set(PICTURES, Some("Nature"), entries(&[&folder]));
    page.wait()?;
    page.open_nature()?;
    let shows = |count: usize| {
        let there = run_until(Duration::from_secs(5), || page.members().len() == count);
        let found = page.members().len();
        ensure(there, &format!("  {found} pictures instead of {count}"))
    };
    shows(1)?;
    write_png(&folder.join("e.png"))?;
    let single = page.pictures.path().join("a.png");
    model.set(PICTURES, Some("Nature"), entries(&[&folder, &single]));
    shows(3)?;

    let remove = page.named("Remove from Collection");
    // That of the folder, which is above the pictures, and that of the picture on its own.
    ensure(
        remove.len() == 2,
        &format!("  {} buttons to take something out", remove.len()),
    )?;
    remove.first().ok_or("  no button")?.emit_clicked();
    shows(1)?;
    page.wait()?;
    let undo = button_labeled(page.window.upcast_ref(), "Undo").ok_or("  no way to undo it")?;
    undo.emit_clicked();
    shows(3)?;
    page.window.destroy();
    Ok(())
}

/// A collection gets another name, also where a display shows it. One that is taken doesn't count.
fn check_collection_name() -> Outcome {
    let page = Collections::new("[wallpaper]\ncollection = \"Nature\"\n")?;
    page.open_nature()?;
    let name = all::<gtk::EditableLabel>(&page.content)
        .into_iter()
        .find(WidgetExt::is_drawable)
        .ok_or("  the name can't be changed")?;
    let rename = |new: &str| {
        name.start_editing();
        name.set_text(new);
        name.stop_editing(true);
        page.wait()
    };
    rename("Evening")?;
    ensure(
        name.text() == "Nature" && page.stored("collection.pictures", Some("Nature")).is_some(),
        "  it got the name of another one",
    )?;
    rename("Lakes")?;
    ensure(
        page.stored("collection.pictures", Some("Lakes")).is_some()
            && page.stored("collection.pictures", Some("Nature")).is_none()
            && page.stored("wallpaper.collection", None) == Some(Value::Text("Lakes".to_owned())),
        "  it didn't get the new name everywhere",
    )?;
    ensure(
        name.is_drawable() && name.text() == "Lakes",
        "  it isn't open any more",
    )?;
    page.window.destroy();
    Ok(())
}

/// The collection in use says so, another one offers to be used, and one without pictures says why
/// it can't be.
fn check_use() -> Outcome {
    let page = Collections::new("[collection.Empty]\npictures = []\n")?;
    // Whether the row says that it is in use, and its button.
    let state = |name: &str| -> Result<(bool, Option<gtk::Button>), String> {
        let row = page.row(name)?;
        let says = all::<gtk::Label>(&row)
            .iter()
            .any(|label| label.is_drawable() && label.text() == "In use");
        let button = button_labeled(&row, "Use").filter(WidgetExt::is_drawable);
        Ok((says, button))
    };
    let (says, button) = state("Nature")?;
    ensure(!says, "  it is in use already")?;
    button.ok_or("  no button to use it")?.emit_clicked();
    page.wait()?;
    ensure(
        page.stored("wallpaper.collection", None) == Some(Value::Text("Nature".to_owned())),
        "  it isn't used",
    )?;
    let (says, button) = state("Nature")?;
    ensure(says && button.is_none(), "  it doesn't say that it is used")?;
    let (says, button) = state("Evening")?;
    ensure(!says && button.is_some(), "  the other one isn't offered")?;
    let empty = state("Empty")?.1.ok_or("  no button for the empty one")?;
    ensure(!empty.is_sensitive(), "  one without pictures can be used")?;
    let reason = reason_on(empty.upcast_ref());
    ensure(
        reason.as_deref() == Some("Add pictures to the collection first"),
        &format!("  it says {reason:?}"),
    )?;
    page.window.destroy();
    Ok(())
}

/// _New Collection…_ in the menu of a picture asks for the name there, and the collection starts
/// with the picture.
fn check_new_from_picture() -> Outcome {
    let page = Collections::new("")?;
    let folder = page.pictures.path().display().to_string();
    let setting = Registry::builtin()
        .get("app.wallpaper_folder")
        .ok_or("  no wallpaper folder")?;
    page.fixture
        .model
        .set(setting.key(), None, Value::Text(folder));
    page.wait()?;
    page.pick_tab(0)?;
    let is_listed = || !page.named_menus("Add to Collection").is_empty();
    ensure(
        run_until(Duration::from_secs(5), is_listed),
        "  the pictures of the folder aren't listed",
    )?;
    let menus = page.named_menus("Add to Collection");
    let add = menus.first().ok_or("  no way to add a picture")?;
    add.popup();
    settle(&page.window)?;
    let popover = add.popover().ok_or("  no menu")?;
    button_labeled(popover.upcast_ref(), "New Collection…")
        .ok_or("  no new collection")?
        .emit_clicked();
    settle(&page.window)?;
    let entry = all::<gtk::Entry>(popover.upcast_ref())
        .into_iter()
        .next()
        .ok_or("  it doesn't ask for the name")?;
    let create = button_labeled(popover.upcast_ref(), "Create").ok_or("  no Create")?;
    entry.set_text("Nature");
    ensure(!create.is_sensitive(), "  a name can be taken twice")?;
    entry.set_text("Lakes");
    create.emit_clicked();
    page.wait()?;
    let count = match page.stored("collection.pictures", Some("Lakes")) {
        Some(Value::List(entries)) => entries.len(),
        _ => 0,
    };
    ensure(count == 1, &format!("  it has {count} pictures"))?;
    ensure(!popover.is_visible(), "  the menu stays open")?;
    page.window.destroy();
    Ok(())
}

/// In a page that is scrolled, a click on a tab leaves the tabs where they are, whether the next
/// one is higher or lower.
fn check_tabs_stay() -> Outcome {
    let page = Collections::new("")?;
    let tabs = page.tabs()?;
    let area = tabs
        .ancestor(gtk::ScrolledWindow::static_type())
        .and_downcast::<gtk::ScrolledWindow>()
        .ok_or("  nothing scrolls")?;
    page.window.set_default_size(900, 500);
    settle(&page.window)?;
    let place = area.vadjustment();
    let top = || tabs.compute_bounds(&area).map(|bounds| bounds.y().round());
    // As far down as the page goes, where a lower one has the least room.
    place.set_value(place.upper());
    settle(&page.window)?;
    ensure(place.value() > 0.0, "  the page doesn't scroll")?;
    let before = top();
    for at in [2, 0, 1, 2, 1] {
        page.pick_tab(at)?;
        ensure(
            top() == before,
            &format!("  tab {at}: from {before:?} to {:?}", top()),
        )?;
    }
    page.window.destroy();
    Ok(())
}

/// A search for a setting of a collection leads to its tab and the button it is behind, in the
/// row of the collection in use.
fn check_search_leads() -> Outcome {
    let page = Collections::new("[wallpaper]\ncollection = \"Nature\"\n")?;
    page.pick_tab(0)?;
    let lead = |key: &str| -> Outcome {
        let link = Link::parse(key, Registry::builtin()).map_err(|error| error.to_string())?;
        page.window.open_link(&link);
        settle(&page.window)
    };
    let focused = |widget: &gtk::Widget| {
        run_until(Duration::from_secs(5), || {
            gtk::prelude::GtkWindowExt::focus(&page.window)
                .is_some_and(|focus| focus == *widget || focus.is_ancestor(widget))
        })
    };
    lead("collection.order")?;
    ensure(page.tabs()?.picked() == Some(1), "  another tab is shown")?;
    let options = all::<gtk::MenuButton>(&page.row("Nature")?)
        .into_iter()
        .find(|button| button.label().as_deref() == Some("Options"))
        .ok_or("  no options")?;
    ensure(focused(options.upcast_ref()), "  Options isn't marked")?;
    lead("app.wallpaper_folder")?;
    ensure(page.tabs()?.picked() == Some(0), "  the folder isn't shown")?;
    // From the open collection it goes back to the rows.
    page.pick_tab(1)?;
    page.open_nature()?;
    lead("collection.change")?;
    ensure(
        options.is_drawable() && focused(options.upcast_ref()),
        "  the open collection hides Options",
    )?;
    page.window.destroy();
    Ok(())
}

/// Another unit of the interval keeps the time: 30 minutes become an hour, not 30 hours.
fn check_interval_unit() -> Outcome {
    // The page offers an interval where a systemd user manager runs, which its socket tells. It is
    // there only while the page is built, so nothing asks a manager for a timer.
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").ok_or("  no XDG_RUNTIME_DIR")?;
    let socket = Path::new(&runtime).join("systemd").join("private");
    let ours = !socket.exists();
    if ours {
        let dir = Path::new(&runtime).join("systemd");
        std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
        std::fs::write(&socket, "").map_err(|error| error.to_string())?;
    }
    let page = Collections::new(
        "change = \"interval\"\ninterval = 120\n\n[wallpaper]\n\
         collection = \"Nature\"\n",
    );
    if ours {
        std::fs::remove_file(&socket).map_err(|error| error.to_string())?;
    }
    let page = page?;
    let options = all::<gtk::MenuButton>(&page.row("Nature")?)
        .into_iter()
        .find(|button| button.label().as_deref() == Some("Options"))
        .ok_or("  no options")?;
    let popover = options.popover().ok_or("  Options opens nothing")?;
    let field = all::<gtk::SpinButton>(popover.upcast_ref())
        .into_iter()
        .next()
        .ok_or("  no field for the interval")?;
    let unit = field
        .ancestor(gtk::Box::static_type())
        .and_then(|boxed| boxed.next_sibling())
        .and_downcast::<gtk::DropDown>()
        .ok_or("  no unit")?;
    let shows = |count: i32, picked: u32, what: &str| {
        ensure(
            field.value_as_int() == count && unit.selected() == picked,
            &format!(
                "  {what}: {} of unit {}",
                field.value_as_int(),
                unit.selected()
            ),
        )
    };
    shows(2, 1, "120 minutes")?;
    unit.set_selected(0);
    shows(120, 0, "2 hours in minutes")?;
    field.set_value(30.0);
    unit.set_selected(1);
    shows(1, 1, "30 minutes in hours")?;
    page.window.destroy();
    Ok(())
}

/// Whatever is picked, the tabs below the displays stay where they are.
fn check_nothing_moves() -> Outcome {
    let page = Collections::new("")?;
    // To where the pictures are: what is clicked out of sight would be scrolled to.
    let area = page.tabs()?.ancestor(gtk::ScrolledWindow::static_type());
    let area = area.and_downcast::<gtk::ScrolledWindow>();
    let down = area.ok_or("  nothing scrolls")?.vadjustment();
    down.set_value(down.upper());
    settle(&page.window)?;
    let place = || {
        let row = page.row("Nature").ok()?;
        let bounds = row.compute_bounds(&page.window)?;
        Some((bounds.y(), bounds.height()))
    };
    let before = place();
    ensure(before.is_some(), "  no row for the collection")?;
    for at in [0, 2] {
        let tiles = all::<gtk::FlowBoxChild>(&page.row("Nature")?);
        tiles.get(at).ok_or("  no picture")?.emit_activate();
        page.wait()?;
        ensure(
            place() == before,
            &format!("  the rows moved from {before:?} to {:?}", place()),
        )?;
    }
    ensure(page.pictures.path().exists(), "  the pictures are gone")?;
    page.window.destroy();
    Ok(())
}

/// Why `widget` can't be used, as it says when the pointer is on it: the first tooltip of it and of
/// what it is in, but for those the pointer doesn't find.
fn reason_on(widget: &gtk::Widget) -> Option<String> {
    let around = std::iter::successors(Some(widget.clone()), WidgetExt::parent);
    let around: Vec<gtk::Widget> = around.collect();
    let unseen = around.iter().rposition(|one| !one.can_target());
    let found = around.iter().skip(unseen.map_or(0, |at| at + 1));
    found
        .filter_map(WidgetExt::tooltip_text)
        .map(Into::into)
        .next()
}

/// Without the include line, what would change a setting is gray and says why, on every tab. The
/// pictures of a collection can still be looked at.
fn check_locked() -> Outcome {
    const REASON: &str = "Add the include line to change settings";
    let page = Collections::with("[app]\nwallpaper_folder = \"/nonexistent\"\n", false)?;
    let is_locked = |name: &str, widget: &gtk::Widget| {
        ensure(!widget.is_sensitive(), &format!("  {name} can be used"))?;
        let reason = reason_on(widget);
        ensure(
            reason.as_deref() == Some(REASON),
            &format!("  {name} says {reason:?}"),
        )
    };
    let menu = |label: &str| {
        all::<gtk::MenuButton>(&page.content)
            .into_iter()
            .find(|button| button.is_drawable() && button.label().as_deref() == Some(label))
            .ok_or_else(|| format!("  no button {label}"))
    };
    is_locked("New Collection…", menu("New Collection…")?.upcast_ref())?;
    is_locked("Options", menu("Options")?.upcast_ref())?;
    let use_default = button_labeled(&page.content, "Use Default").ok_or("  no Use Default")?;
    is_locked("Use Default", use_default.upcast_ref())?;
    let tiles = all::<gtk::FlowBoxChild>(&page.row("Nature")?);
    is_locked(
        "a picture",
        tiles.first().ok_or("  no pictures")?.upcast_ref(),
    )?;

    page.open_nature()?;
    let members = page.members();
    ensure(members.len() == 3, "  “Show All” doesn't show them")?;
    is_locked("a picture of the open collection", members[0].upcast_ref())?;
    let add = button_labeled(&page.content, "Add Pictures…").ok_or("  no way to add some")?;
    is_locked("Add Pictures…", add.upcast_ref())?;
    let back = page.named("All Collections");
    ensure(
        back.first().is_some_and(WidgetExt::is_sensitive),
        "  no way back",
    )?;

    page.pick_tab(0)?;
    let choose = page.drawn("Choose Folder…").ok_or("  no other folder")?;
    is_locked("Choose Folder…", choose.upcast_ref())?;
    page.pick_tab(2)?;
    is_locked("Other Color…", menu("Other Color…")?.upcast_ref())?;
    let color = all::<gtk::FlowBoxChild>(&page.content)
        .into_iter()
        .find(WidgetExt::is_drawable)
        .ok_or("  no colors")?;
    is_locked("a color", color.upcast_ref())?;
    page.window.destroy();
    Ok(())
}

/// The texts of the messages that show in `widget`.
fn messages(widget: &gtk::Widget) -> Vec<String> {
    all::<Message>(widget)
        .into_iter()
        .filter(|message| message.is_drawable() && message.open())
        .map(|message| message.text())
        .collect()
}

/// A wallpaper folder that isn't there is said in plain words, with the button to choose another.
/// The default can still be picked.
fn check_missing_folder() -> Outcome {
    let page = Collections::new("[app]\nwallpaper_folder = \"/nonexistent\"\n")?;
    page.pick_tab(0)?;
    let said = messages(&page.content);
    ensure(
        said == ["/nonexistent doesn't exist"],
        &format!("  it says {said:?}"),
    )?;
    let choose = page.drawn("Choose Folder…");
    ensure(
        choose.is_some_and(|button| button.is_sensitive()),
        "  no way to another folder",
    )?;
    let tiles = all::<gtk::FlowBoxChild>(&page.row("nonexistent")?);
    ensure(
        tiles.len() == 1 && tiles[0].widget_name() == DEFAULT_TILE,
        "  the default can't be picked",
    )?;
    page.window.destroy();
    Ok(())
}

/// A picture that can't be shown says so in the row it was clicked in, and in the open collection
/// if it was clicked there. The next click takes the message away.
fn check_trouble() -> Outcome {
    let page = Collections::new("")?;
    std::fs::remove_file(page.pictures.path().join("b.png")).map_err(|error| error.to_string())?;
    let click = |tiles: Vec<gtk::FlowBoxChild>, at: usize| -> Outcome {
        tiles.get(at).ok_or("  no picture")?.emit_activate();
        page.wait()
    };
    let row = page.row("Nature")?;
    click(all(&row), 1)?;
    let said = messages(&row);
    ensure(
        said.len() == 1 && messages(&page.content) == said,
        &format!("  the row says {said:?}"),
    )?;
    click(all(&page.row("Evening")?), 0)?;
    let said = messages(&page.content);
    ensure(said.is_empty(), &format!("  it still says {said:?}"))?;
    page.window.destroy();
    Ok(())
}

/// The Wallpaper page of [`check_wallpaper_default`], with the user's picture.
struct DefaultPage<'a> {
    window: &'a Window,
    content: gtk::Widget,
    fixture: &'a Fixture,
    sway: &'a FakeSway,
    use_default: gtk::Button,
    reset_page: gtk::Button,
    /// The file name of the user's picture.
    name: String,
    /// The command of the user's `bg` line.
    users_line: String,
}

impl DefaultPage<'_> {
    /// The _Default_ tile of the grid.
    fn default_tile(&self) -> Option<gtk::FlowBoxChild> {
        all::<gtk::FlowBoxChild>(&self.content)
            .into_iter()
            .find(|child| child.widget_name() == DEFAULT_TILE)
    }

    /// The texts of the labels shown with `class`.
    fn labeled(&self, class: &str) -> Vec<String> {
        all::<gtk::Label>(&self.content)
            .into_iter()
            .filter(|label| label.has_css_class(class) && label.is_drawable())
            .map(|label| label.text().into())
            .collect()
    }

    /// The user's picture shows, from their config, with the _Default_ tile selected.
    fn shows_default(&self, step: &str) -> Outcome {
        settle(self.window)?;
        let image = Registry::builtin()
            .get("wallpaper.image")
            .ok_or_else(|| "  no wallpaper image".to_owned())?;
        let source = self.fixture.model.view(image, None).map(|view| view.source);
        ensure(
            matches!(source, Some(Source::Config { .. })),
            &format!("  {step}: the image comes from {source:?}"),
        )?;
        let title = self.labeled("st-wallpaper-title");
        ensure(
            title == [self.name.as_str()],
            &format!("  {step}: the title is {title:?}"),
        )?;
        let origin = self
            .labeled("st-dim")
            .iter()
            .any(|text| text.starts_with("Default · from your config, "));
        ensure(
            origin,
            &format!("  {step}: nothing says where it comes from"),
        )?;
        ensure(
            self.default_tile()
                .is_some_and(|tile| tile::is_picked(&tile))
                && !self.use_default.is_sensitive(),
            &format!("  {step}: the Default tile isn't selected, or Use Default can be used"),
        )?;
        // The folder of the pictures is stored on this page until _Reset Page_ resets it too.
        let folder_stored = self
            .fixture
            .model
            .state()
            .is_some_and(|state| state.get(FOLDER, None).is_some());
        ensure(
            self.reset_page.is_sensitive() == folder_stored,
            &format!(
                "  {step}: Reset page can be pressed: {}, the folder is stored: {folder_stored}",
                self.reset_page.is_sensitive()
            ),
        )
    }

    /// Picks the second picture of the folder, b.jpg.
    fn pick_another(&self, step: &str) -> Outcome {
        let second = pictures_of(&self.content)
            .into_iter()
            .nth(1)
            .ok_or_else(|| "  no second picture".to_owned())?;
        second.emit_activate();
        wait_for_model(&self.fixture.model)?;
        settle(self.window)?;
        let title = self.labeled("st-wallpaper-title");
        ensure(
            title == ["b.jpg"] && self.use_default.is_sensitive() && self.reset_page.is_sensitive(),
            &format!("  {step}: after picking b.jpg the title is {title:?}"),
        )?;
        ensure(
            !self
                .default_tile()
                .is_some_and(|tile| tile::is_picked(&tile)),
            &format!("  {step}: the Default tile stays selected"),
        )
    }

    /// After `step`, the user's picture is back, and their line was sent.
    fn back(&self, step: &str) -> Outcome {
        wait_for_model(&self.fixture.model)?;
        self.shows_default(&format!("after {step}"))?;
        let last = self.sway.commands().last().cloned();
        ensure(
            last.as_ref() == Some(&self.users_line),
            &format!("  {step}: sent {last:?}"),
        )
    }
}

/// A wallpaper tool that the user's config starts is named with its line.
fn check_wallpaper_notice() -> Outcome {
    let users = format!("{USERS}exec swww-daemon\n");
    let fixture = fixture(SWAY, STORED, &users, true)?;
    let window = open(&fixture, Page::Wallpaper)?;
    let content = window
        .content()
        .ok_or_else(|| "  no content pane".to_owned())?;
    let notice = all::<gtk::Label>(&content)
        .into_iter()
        .find(|label| label.text().starts_with("Your config starts swww-daemon ("));
    ensure(
        notice.is_some_and(|label| label.is_drawable() && label.text().contains(":3)")),
        "  no notice about swww-daemon at line 3",
    )?;
    window.destroy();
    Ok(())
}
