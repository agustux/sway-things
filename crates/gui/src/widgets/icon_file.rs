// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Icons given as an image file by its absolute path, as a desktop entry may give one: the file is
//! read in `gio::spawn_blocking`, since a read can wait a long time for a busy disk, and the image
//! shows a generic icon until then. A file read once is kept for the rest of the session, so the
//! next image with it shows it at once. An image asked for another icon meanwhile, as the reused
//! items of a list are, keeps that one. The file is read at [`SIZE`], so a scalable one stays
//! sharp on a scaled display.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

/// The largest file read as an icon.
const LARGEST: u64 = 1024 * 1024;

/// The size in pixels an icon file is read at, the larger side: an icon of 32 pixels four times
/// over.
const SIZE: i32 = 128;

thread_local! {
    /// The files read so far: their picture, or `None` if they aren't a small enough image.
    static READ: RefCell<HashMap<PathBuf, Option<gdk::Texture>>> = RefCell::new(HashMap::new());
    /// The files being read.
    static READING: RefCell<HashSet<PathBuf>> = RefCell::new(HashSet::new());
    /// The images waiting for a file, with the file each waits for.
    static WAITING: RefCell<Vec<(glib::WeakRef<gtk::Image>, PathBuf)>> =
        const { RefCell::new(Vec::new()) };
}

/// Shows the image file at `path` in `image`, or the icon `fallback` of the icon theme while it is
/// read, and if it can't be read or is larger than an icon.
pub(crate) fn show(image: &gtk::Image, path: &Path, fallback: &str) {
    forget(image);
    let known = READ.with(|read| read.borrow().get(path).cloned());
    match known {
        Some(Some(texture)) => image.set_paintable(Some(&texture)),
        Some(None) => image.set_icon_name(Some(fallback)),
        None => {
            image.set_icon_name(Some(fallback));
            WAITING.with(|waiting| {
                waiting
                    .borrow_mut()
                    .push((image.downgrade(), path.to_owned()));
            });
            if READING.with(|reading| reading.borrow_mut().insert(path.to_owned())) {
                read(path.to_owned());
            }
        }
    }
}

/// Stops showing a file in `image` once it is read: `image` shows something else now.
pub(crate) fn forget(image: &gtk::Image) {
    WAITING.with(|waiting| {
        waiting
            .borrow_mut()
            .retain(|(other, _)| other.upgrade().is_some_and(|other| other != *image));
    });
}

/// Reads the file at `path` off the main context, then shows it in the images waiting for it.
fn read(path: PathBuf) {
    glib::spawn_future_local(async move {
        let file = path.clone();
        let loaded = gio::spawn_blocking(move || {
            let small = file
                .metadata()
                .is_ok_and(|meta| meta.is_file() && meta.len() <= LARGEST);
            let pixbuf = small
                .then(|| gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(&file, SIZE, SIZE, true).ok())
                .flatten()?;
            Some(gdk::Texture::for_pixbuf(&pixbuf))
        })
        .await;
        READING.with(|reading| reading.borrow_mut().remove(&path));
        // A read that stopped says nothing about the file: the next image tries again.
        let texture = match loaded {
            Ok(texture) => {
                READ.with(|known| known.borrow_mut().insert(path.clone(), texture.clone()));
                texture
            }
            Err(_) => None,
        };
        let images: Vec<gtk::Image> = WAITING.with(|waiting| {
            let mut waiting = waiting.borrow_mut();
            let (ready, rest): (Vec<_>, Vec<_>) =
                waiting.drain(..).partition(|(_, wanted)| *wanted == path);
            *waiting = rest;
            ready
                .into_iter()
                .filter_map(|(image, _)| image.upgrade())
                .collect()
        });
        if let Some(texture) = texture {
            for image in images {
                image.set_paintable(Some(&texture));
            }
        }
    });
}
