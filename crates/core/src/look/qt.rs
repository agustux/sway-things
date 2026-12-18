// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The looks of Qt apps that the Apps Look & Feel page offers ([`QT_THEME`]), and whether Qt 5
//! and Qt 6 can load each: the platform theme plugin (`platformthemes/libqxdgdesktopportal.so`,
//! `libqgtk3.so`, `libqt5ct.so`, `libqt6ct.so`) or the style plugin (`styles/libkvantum.so`) in
//! a plugin directory of that Qt. Qt loads what isn't installed as no theme, so a missing plugin
//! only leaves the apps as they are.
//!
//! The plugin directories are the distributions' own: `/usr/lib/qt/plugins` (Qt 5 on Arch),
//! `/usr/lib{,64}/qt5/plugins` and `/usr/lib{,64}/qt6/plugins` (Fedora, openSUSE, Arch's Qt 6),
//! and Debian's multiarch directories `/usr/lib/<triplet>/qt5/plugins` and `qt6/plugins`.
//!
//! ```
//! use sway_things_core::look::qt::{self, QtTheme};
//! use sway_things_core::sway_config::MemoryFiles;
//!
//! let files = MemoryFiles::new()
//!     .file("/usr/lib/qt6/plugins/platformthemes/libqt6ct.so", "")
//!     .file("/usr/lib/x86_64-linux-gnu/qt5/plugins/styles/libkvantum.so", "");
//! let qtct = qt::coverage(&files, QtTheme::Qtct);
//! assert!(qtct.qt6 && !qtct.qt5);
//! let kvantum = qt::coverage(&files, QtTheme::Kvantum);
//! assert!(kvantum.qt5 && !kvantum.qt6);
//! ```
//!
//! [`QT_THEME`]: crate::registry::look::QT_THEME

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use crate::delegate::Tool;
use crate::packages::Manager;
use crate::sway_config::{Disk, Files};

/// A look of Qt apps other than Qt's own, a choice of
/// [`QT_THEME`](crate::registry::look::QT_THEME).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QtTheme {
    /// The platform theme `xdgdesktopportal`, which follows the style.
    Portal,
    /// The platform theme `gtk3`, which follows the GTK theme.
    Gtk,
    /// The platform themes of qt5ct and qt6ct.
    Qtct,
    /// The style Kvantum.
    Kvantum,
}

/// A major version of Qt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Major {
    /// Qt 5.
    Qt5,
    /// Qt 6.
    Qt6,
}

/// Which Qt can load a look.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Qt 5 finds its plugin.
    pub qt5: bool,
    /// Qt 6 finds its plugin.
    pub qt6: bool,
}

impl Coverage {
    /// Neither Qt finds it.
    pub fn none(self) -> bool {
        !self.qt5 && !self.qt6
    }
}

/// A look as installed: which Qt can load it, and the program that sets it up, if one is
/// installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Installed {
    /// The look.
    pub theme: QtTheme,
    /// Which Qt can load it.
    pub coverage: Coverage,
    /// qt6ct or qt5ct for [`QtTheme::Qtct`], Kvantum Manager for [`QtTheme::Kvantum`].
    pub tool: Option<Tool>,
}

/// qt6ct, which sets up the look of Qt 6 apps.
pub const QT6CT: Tool = Tool { program: "qt6ct" };
/// qt5ct, which sets up the look of Qt 5 apps.
pub const QT5CT: Tool = Tool { program: "qt5ct" };
/// Kvantum Manager, which picks Kvantum's theme.
pub const KVANTUM_MANAGER: Tool = Tool {
    program: "kvantummanager",
};

impl QtTheme {
    /// Every look, in the order of the choices.
    pub const ALL: [Self; 4] = [Self::Portal, Self::Gtk, Self::Qtct, Self::Kvantum];

    /// The id of its choice.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Portal => "portal",
            Self::Gtk => "gtk",
            Self::Qtct => "qtct",
            Self::Kvantum => "kvantum",
        }
    }

    /// The look of the choice `id`; `None` for Qt's own and unknown ids.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.id() == id)
    }

    /// The plugin of `major` that makes the look: its directory below the plugin directory, and
    /// its file.
    pub const fn plugin(self, major: Major) -> (&'static str, &'static str) {
        match (self, major) {
            (Self::Portal, _) => ("platformthemes", "libqxdgdesktopportal.so"),
            (Self::Gtk, _) => ("platformthemes", "libqgtk3.so"),
            (Self::Qtct, Major::Qt5) => ("platformthemes", "libqt5ct.so"),
            (Self::Qtct, Major::Qt6) => ("platformthemes", "libqt6ct.so"),
            (Self::Kvantum, _) => ("styles", "libkvantum.so"),
        }
    }

    /// The programs that set the look up, the one preferred first.
    pub const fn tools(self) -> &'static [Tool] {
        match self {
            Self::Qtct => &[QT6CT, QT5CT],
            Self::Kvantum => &[KVANTUM_MANAGER],
            Self::Portal | Self::Gtk => &[],
        }
    }

    /// The packages that install the look for Qt 6 apps on the distributions of `manager`, its
    /// program with it. Checked against each distribution's package index; see the Sway
    /// Reference.
    pub const fn packages(self, manager: Manager) -> &'static [&'static str] {
        use Manager::{Apt, Dnf, Pacman, Zypper};
        match (self, manager) {
            (Self::Portal, Zypper) => &["qt6-platformtheme-xdgdesktopportal"],
            (Self::Portal, Apt) => &["qt6-xdgdesktopportal-platformtheme"],
            (Self::Gtk, Zypper) => &["qt6-platformtheme-gtk3"],
            (Self::Gtk, Apt) => &["qt6-gtk-platformtheme"],
            (Self::Portal | Self::Gtk, Dnf) => &["qt6-qtbase-gui"],
            (Self::Portal | Self::Gtk, Pacman) => &["qt6-base"],
            (Self::Qtct, _) => &["qt6ct"],
            (Self::Kvantum, Zypper) => &["kvantum-qt6", "kvantum-manager"],
            (Self::Kvantum, Apt) => &["qt-style-kvantum"],
            (Self::Kvantum, Dnf | Pacman) => &["kvantum"],
        }
    }
}

/// The plugin directories of `major` in `files`, in the distributions' places.
pub fn plugin_dirs(files: &impl Files, major: Major) -> Vec<PathBuf> {
    let name = match major {
        Major::Qt5 => "qt5",
        Major::Qt6 => "qt6",
    };
    let lib = Path::new("/usr/lib");
    let mut dirs = Vec::new();
    if major == Major::Qt5 {
        dirs.push(lib.join("qt/plugins"));
    }
    dirs.push(lib.join(name).join("plugins"));
    dirs.push(Path::new("/usr/lib64").join(name).join("plugins"));
    // Debian's and Ubuntu's multiarch directories.
    if let Ok(mut entries) = files.list(lib) {
        entries.sort();
        dirs.extend(
            entries
                .iter()
                .filter(|entry| entry.contains("-linux-"))
                .map(|entry| lib.join(entry).join(name).join("plugins")),
        );
    }
    dirs
}

/// Which Qt in `files` can load `theme`.
pub fn coverage(files: &impl Files, theme: QtTheme) -> Coverage {
    let finds = |major| {
        let (kind, file) = theme.plugin(major);
        plugin_dirs(files, major)
            .iter()
            .any(|dir| files.exists(&dir.join(kind).join(file)))
    };
    Coverage {
        qt5: finds(Major::Qt5),
        qt6: finds(Major::Qt6),
    }
}

/// Every look as installed on this system, in the order of [`QtTheme::ALL`].
///
/// # Blocking
///
/// Looks for the plugins in the plugin directories and for the programs in `PATH`.
pub fn installed_on_disk() -> Vec<Installed> {
    QtTheme::ALL
        .into_iter()
        .map(|theme| Installed {
            theme,
            coverage: coverage(&Disk, theme),
            tool: theme
                .tools()
                .iter()
                .copied()
                .find(|tool| tool.find().is_some()),
        })
        .collect()
}
