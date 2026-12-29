// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The entries of the catalog, in the order of the sidebar.

use super::{Entry, Helper, Job, Kind};
use crate::msg;
use crate::packages;
use crate::registry::{Page, capture, idle, night_light};

/// Every program Sway Things works with. A program it looks for and that isn't here fails a test.
pub const ENTRIES: &[Entry] = &[
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Sound mixer"),
        helpers: &[
            Helper {
                name: "pwvucontrol",
                programs: &["pwvucontrol"],
                package: &packages::PWVUCONTROL,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Advanced sound settings"),
                pages: &[Page::Sound],
                kind: Kind::Command,
            },
            Helper {
                name: "pavucontrol",
                programs: &["pavucontrol"],
                package: &packages::PAVUCONTROL,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Advanced sound settings"),
                pages: &[Page::Sound],
                kind: Kind::Command,
            },
        ],
    }),
    Entry::One(Helper {
        name: "nm-connection-editor",
        programs: &["nm-connection-editor"],
        package: &packages::NM_CONNECTION_EDITOR,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Advanced network settings"),
        pages: &[Page::Network],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "openconnect",
        programs: &["openconnect"],
        package: &packages::OPENCONNECT,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Signs in to a VPN of your work or school"),
        pages: &[Page::Network],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "blueman-manager",
        programs: &["blueman-manager"],
        package: &packages::BLUEMAN,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Advanced Bluetooth settings"),
        pages: &[Page::Bluetooth],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "system-config-printer",
        programs: &["system-config-printer"],
        package: &packages::SYSTEM_CONFIG_PRINTER,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Advanced printer settings"),
        pages: &[Page::PrintersScanners],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "scanimage",
        programs: &["scanimage"],
        package: &packages::SANE,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Finds scanners and scans"),
        pages: &[Page::PrintersScanners],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "ipp-usb",
        programs: &["ipp-usb"],
        package: &packages::IPP_USB,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Connects USB printers and scanners that need no driver"),
        pages: &[Page::PrintersScanners],
        kind: Kind::Server,
    }),
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Scan app"),
        helpers: &[
            Helper {
                name: "simple-scan",
                programs: &["simple-scan"],
                package: &packages::SIMPLE_SCAN,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Scans with more options"),
                pages: &[Page::PrintersScanners],
                kind: Kind::Command,
            },
            Helper {
                name: "skanpage",
                programs: &["skanpage"],
                package: &packages::SKANPAGE,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Scans with more options"),
                pages: &[Page::PrintersScanners],
                kind: Kind::Command,
            },
            Helper {
                name: "xsane",
                programs: &["xsane"],
                package: &packages::XSANE,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Scans with more options"),
                pages: &[Page::PrintersScanners],
                kind: Kind::Command,
            },
        ],
    }),
    Entry::One(Helper {
        name: "kanshi",
        programs: &["kanshi"],
        package: &packages::KANSHI,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Switches between display profiles"),
        pages: &[Page::Displays],
        kind: Kind::Server,
    }),
    Entry::One(Helper {
        name: "wl-mirror",
        programs: &["wl-mirror"],
        package: &packages::WL_MIRROR,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Mirrors a display"),
        pages: &[Page::Displays],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "swaybg",
        programs: &["swaybg"],
        package: &packages::SWAYBG,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Draws the wallpaper"),
        pages: &[Page::Wallpaper],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "curl",
        programs: &["curl"],
        package: &packages::CURL,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Downloads the wallpaper photos"),
        pages: &[Page::Wallpaper],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "ddcutil",
        programs: &["ddcutil"],
        package: &packages::DDCUTIL,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Changes the brightness of external displays"),
        pages: &[Page::BrightnessNightLight],
        kind: Kind::Command,
    }),
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Night light"),
        helpers: &[
            Helper {
                name: "wlsunset",
                programs: &["wlsunset"],
                package: &packages::WLSUNSET,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Makes the screen warmer in the evening"),
                pages: &[Page::BrightnessNightLight],
                kind: Kind::Started(night_light::ENABLED),
            },
            Helper {
                name: "gammastep",
                programs: &["gammastep"],
                package: &packages::GAMMASTEP,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Makes the screen warmer in the evening"),
                pages: &[Page::BrightnessNightLight],
                kind: Kind::Started(night_light::ENABLED),
            },
        ],
    }),
    Entry::One(Helper {
        name: "qt6ct",
        programs: &["qt6ct"],
        package: &packages::QT6CT,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Sets up the look of Qt 6 apps"),
        pages: &[Page::AppsLookFeel],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "qt5ct",
        programs: &["qt5ct"],
        package: &packages::QT5CT,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Sets up the look of Qt 5 apps"),
        pages: &[Page::AppsLookFeel],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "kvantummanager",
        programs: &["kvantummanager"],
        package: &packages::KVANTUM,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Picks the Kvantum theme of Qt apps"),
        pages: &[Page::AppsLookFeel],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "waybar",
        programs: &["waybar"],
        package: &packages::WAYBAR,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Shows a bar on your displays"),
        pages: &[Page::Bar],
        kind: Kind::Server,
    }),
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Notification daemon"),
        helpers: &[
            Helper {
                name: "swaync",
                programs: &["swaync", "swaync-client"],
                package: &packages::SWAYNC,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows notifications"),
                pages: &[Page::Notifications],
                kind: Kind::Server,
            },
            Helper {
                name: "mako",
                programs: &["mako", "makoctl"],
                package: &packages::MAKO,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows notifications"),
                pages: &[Page::Notifications],
                kind: Kind::Server,
            },
            Helper {
                name: "dunst",
                programs: &["dunst"],
                package: &packages::DUNST,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows notifications"),
                pages: &[Page::Notifications],
                kind: Kind::Server,
            },
        ],
    }),
    Entry::One(Helper {
        name: "swayosd",
        programs: &["swayosd-client", "swayosd-server"],
        package: &packages::SWAYOSD,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Shows the volume and brightness on the screen when you press a media key"),
        pages: &[Page::KeyboardShortcuts],
        kind: Kind::Server,
    }),
    Entry::One(Helper {
        name: "wpctl",
        programs: &["wpctl"],
        package: &packages::WIREPLUMBER,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Changes the volume with the media keys"),
        pages: &[Page::KeyboardShortcuts],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "brightnessctl",
        programs: &["brightnessctl"],
        package: &packages::BRIGHTNESSCTL,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Changes the brightness with the media keys"),
        pages: &[Page::KeyboardShortcuts],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "playerctl",
        programs: &["playerctl"],
        package: &packages::PLAYERCTL,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Controls media players with the media keys"),
        pages: &[Page::KeyboardShortcuts],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "dex",
        programs: &["dex"],
        package: &packages::DEX,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Starts the apps of the autostart folders"),
        pages: &[Page::AppsAutostart],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "grim",
        programs: &["grim"],
        package: &packages::GRIM,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Takes screenshots"),
        pages: &[Page::ScreenshotsClipboard, Page::LockScreen],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "slurp",
        programs: &["slurp"],
        package: &packages::SLURP,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Selects an area of the displays"),
        pages: &[Page::ScreenshotsClipboard, Page::Environment],
        kind: Kind::Command,
    }),
    Entry::One(Helper {
        name: "wl-clipboard",
        programs: &["wl-copy", "wl-paste"],
        package: &packages::WL_CLIPBOARD,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Copies to the clipboard"),
        pages: &[Page::ScreenshotsClipboard],
        kind: Kind::Command,
    }),
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Screenshot editor"),
        helpers: &[
            Helper {
                name: "swappy",
                programs: &["swappy"],
                package: &packages::SWAPPY,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Edits screenshots"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
            Helper {
                name: "satty",
                programs: &["satty"],
                package: &packages::SATTY,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Edits screenshots"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
        ],
    }),
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Screen recorder"),
        helpers: &[
            Helper {
                name: "wf-recorder",
                programs: &["wf-recorder"],
                package: &packages::WF_RECORDER,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Records the screen"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
            Helper {
                name: "wl-screenrec",
                programs: &["wl-screenrec"],
                package: &packages::WL_SCREENREC,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Records the screen"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
        ],
    }),
    Entry::One(Helper {
        name: "cliphist",
        programs: &["cliphist"],
        package: &packages::CLIPHIST,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Keeps the clipboard history"),
        pages: &[Page::ScreenshotsClipboard],
        kind: Kind::Started(capture::HISTORY),
    }),
    Entry::OneOf(Job {
        // TRANSLATORS: A job that one of several programs is enough for.
        title: msg!("Clipboard history menu"),
        helpers: &[
            Helper {
                name: "fuzzel",
                programs: &["fuzzel"],
                package: &packages::FUZZEL,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows the clipboard history to pick from"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
            Helper {
                name: "wofi",
                programs: &["wofi"],
                package: &packages::WOFI,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows the clipboard history to pick from"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
            Helper {
                name: "rofi",
                programs: &["rofi"],
                package: &packages::ROFI,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows the clipboard history to pick from"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
            Helper {
                name: "tofi",
                programs: &["tofi"],
                package: &packages::TOFI,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows the clipboard history to pick from"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
            Helper {
                name: "bemenu",
                programs: &["bemenu"],
                package: &packages::BEMENU,
                // TRANSLATORS: What a helper program is for.
                purpose: msg!("Shows the clipboard history to pick from"),
                pages: &[Page::ScreenshotsClipboard],
                kind: Kind::Command,
            },
        ],
    }),
    Entry::One(Helper {
        name: "swayidle",
        programs: &["swayidle"],
        package: &packages::SWAYIDLE,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Locks and turns off the screens when you are away"),
        pages: &[Page::LockScreen],
        kind: Kind::Started(idle::ENABLED),
    }),
    Entry::One(Helper {
        name: "swaylock",
        programs: &["swaylock"],
        package: &packages::SWAYLOCK,
        // TRANSLATORS: What a helper program is for.
        purpose: msg!("Locks the screen"),
        pages: &[Page::LockScreen],
        kind: Kind::Command,
    }),
];
