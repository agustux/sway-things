// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::registry::look::QT_THEMES;
use crate::sway_config::MemoryFiles;

#[test]
fn every_look_is_a_choice_of_the_setting() {
    let ids: Vec<&str> = QT_THEMES.iter().map(|choice| choice.id).collect();
    let looks: Vec<&str> = QtTheme::ALL.iter().map(|theme| theme.id()).collect();
    assert_eq!(ids, [["default"].as_slice(), looks.as_slice()].concat());
    for theme in QtTheme::ALL {
        assert_eq!(QtTheme::from_id(theme.id()), Some(theme));
    }
    assert_eq!(QtTheme::from_id("default"), None);
}

#[test]
fn plugins_are_found_where_the_distributions_keep_them() {
    let cases = [
        // Arch: Qt 5 in qt/, Qt 6 in qt6/.
        (
            "/usr/lib/qt/plugins/platformthemes/libqgtk3.so",
            QtTheme::Gtk,
            Coverage {
                qt5: true,
                qt6: false,
            },
        ),
        // Fedora and openSUSE.
        (
            "/usr/lib64/qt6/plugins/platformthemes/libqxdgdesktopportal.so",
            QtTheme::Portal,
            Coverage {
                qt5: false,
                qt6: true,
            },
        ),
        // Debian's multiarch directory.
        (
            "/usr/lib/aarch64-linux-gnu/qt6/plugins/styles/libkvantum.so",
            QtTheme::Kvantum,
            Coverage {
                qt5: false,
                qt6: true,
            },
        ),
        (
            "/usr/lib/qt5/plugins/platformthemes/libqt5ct.so",
            QtTheme::Qtct,
            Coverage {
                qt5: true,
                qt6: false,
            },
        ),
    ];
    for (path, theme, expected) in cases {
        let files = MemoryFiles::new().file(path, "");
        assert_eq!(coverage(&files, theme), expected, "{path}");
        for other in QtTheme::ALL.into_iter().filter(|other| *other != theme) {
            assert!(coverage(&files, other).none(), "{path} {other:?}");
        }
    }
}

#[test]
fn qt6ct_is_no_plugin_of_qt5() {
    let files = MemoryFiles::new().file("/usr/lib/qt5/plugins/platformthemes/libqt6ct.so", "");
    assert!(coverage(&files, QtTheme::Qtct).none());
}

#[test]
fn every_distribution_has_packages_for_each_look() {
    for theme in QtTheme::ALL {
        for manager in Manager::ALL {
            assert!(!theme.packages(manager).is_empty(), "{theme:?} {manager:?}");
        }
    }
    assert_eq!(
        QtTheme::Kvantum.packages(Manager::Zypper),
        ["kvantum-qt6", "kvantum-manager"]
    );
    assert_eq!(QtTheme::Qtct.tools(), [QT6CT, QT5CT]);
}
