// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What Sway Things may ask the user to install, and its package on each distribution. Every name
//! is from the distribution's package index; the Sway Reference has the sources. A package that is
//! only in Alpine's edge/testing or Gentoo's GURU counts as none, since a plain install doesn't
//! find it.

use super::{Name, Nix, Package};

/// What the distributions call the package if nothing else is said: by its own name.
const SAME: Package = Package {
    name: "",
    programs: &[],
    home: "",
    zypper: Name::Same,
    dnf: Name::Same,
    apt: Name::Same,
    pacman: Name::Same,
    xbps: Name::Same,
    apk: Name::Same,
    emerge: Name::Missing,
    nix: Nix::Same,
};

/// nm-connection-editor, the editor of NetworkManager's connections.
pub const NM_CONNECTION_EDITOR: Package = Package {
    name: "nm-connection-editor",
    programs: &["nm-connection-editor"],
    home: "https://gitlab.gnome.org/GNOME/network-manager-applet",
    zypper: Name::As("NetworkManager-connection-editor"),
    xbps: Name::As("network-manager-applet"),
    apk: Name::As("network-manager-applet"),
    emerge: Name::As("gnome-extra/nm-applet"),
    nix: Nix::Attribute("networkmanagerapplet"),
    ..SAME
};

/// Blueman, a manager for Bluetooth devices.
pub const BLUEMAN: Package = Package {
    name: "blueman",
    programs: &["blueman-manager"],
    home: "https://github.com/blueman-project/blueman",
    emerge: Name::As("net-wireless/blueman"),
    ..SAME
};

/// pwvucontrol, a mixer for PipeWire.
pub const PWVUCONTROL: Package = Package {
    name: "pwvucontrol",
    programs: &["pwvucontrol"],
    home: "https://github.com/saivert/pwvucontrol",
    zypper: Name::Missing,
    dnf: Name::Missing,
    apt: Name::Missing,
    pacman: Name::Aur,
    apk: Name::Missing,
    emerge: Name::As("media-sound/pwvucontrol"),
    ..SAME
};

/// pavucontrol, a mixer for PulseAudio.
pub const PAVUCONTROL: Package = Package {
    name: "pavucontrol",
    programs: &["pavucontrol"],
    home: "https://gitlab.freedesktop.org/pulseaudio/pavucontrol",
    emerge: Name::As("media-sound/pavucontrol"),
    ..SAME
};

/// system-config-printer, which sets up printers.
pub const SYSTEM_CONFIG_PRINTER: Package = Package {
    name: "system-config-printer",
    programs: &["system-config-printer"],
    home: "https://github.com/OpenPrinting/system-config-printer",
    emerge: Name::As("app-admin/system-config-printer"),
    ..SAME
};

/// grim, which takes screenshots.
pub const GRIM: Package = Package {
    name: "grim",
    programs: &["grim"],
    home: "https://gitlab.freedesktop.org/emersion/grim",
    emerge: Name::As("gui-apps/grim"),
    ..SAME
};

/// slurp, which selects a region.
pub const SLURP: Package = Package {
    name: "slurp",
    programs: &["slurp"],
    home: "https://gitlab.freedesktop.org/emersion/slurp",
    emerge: Name::As("gui-apps/slurp"),
    ..SAME
};

/// wl-clipboard, the clipboard on the command line.
pub const WL_CLIPBOARD: Package = Package {
    name: "wl-clipboard",
    programs: &["wl-copy", "wl-paste"],
    home: "https://github.com/bugaevc/wl-clipboard",
    emerge: Name::As("gui-apps/wl-clipboard"),
    ..SAME
};

/// cliphist, which keeps the clipboard history.
pub const CLIPHIST: Package = Package {
    name: "cliphist",
    programs: &["cliphist"],
    home: "https://github.com/sentriz/cliphist",
    apk: Name::Missing,
    ..SAME
};

/// swappy, an editor for screenshots.
pub const SWAPPY: Package = Package {
    name: "swappy",
    programs: &["swappy"],
    home: "https://github.com/jtheoof/swappy",
    apk: Name::Missing,
    emerge: Name::As("gui-apps/swappy"),
    ..SAME
};

/// satty, an editor for screenshots.
pub const SATTY: Package = Package {
    name: "satty",
    programs: &["satty"],
    home: "https://github.com/gabm/Satty",
    zypper: Name::Missing,
    dnf: Name::Missing,
    apt: Name::Missing,
    ..SAME
};

/// wf-recorder, which records the screen.
pub const WF_RECORDER: Package = Package {
    name: "wf-recorder",
    programs: &["wf-recorder"],
    home: "https://github.com/ammen99/wf-recorder",
    emerge: Name::As("gui-apps/wf-recorder"),
    ..SAME
};

/// wl-screenrec, which records the screen with the graphics card's encoder.
pub const WL_SCREENREC: Package = Package {
    name: "wl-screenrec",
    programs: &["wl-screenrec"],
    home: "https://github.com/russelltg/wl-screenrec",
    dnf: Name::Missing,
    apt: Name::Missing,
    pacman: Name::Aur,
    xbps: Name::Missing,
    apk: Name::Missing,
    ..SAME
};

/// fuzzel, a launcher.
pub const FUZZEL: Package = Package {
    name: "fuzzel",
    programs: &["fuzzel"],
    home: "https://codeberg.org/dnkl/fuzzel",
    ..SAME
};

/// wofi, a launcher.
pub const WOFI: Package = Package {
    name: "wofi",
    programs: &["wofi"],
    home: "https://hg.sr.ht/~scoopta/wofi",
    emerge: Name::As("gui-apps/wofi"),
    ..SAME
};

/// rofi, a launcher.
pub const ROFI: Package = Package {
    name: "rofi",
    programs: &["rofi"],
    home: "https://github.com/davatorium/rofi",
    emerge: Name::As("x11-misc/rofi"),
    ..SAME
};

/// tofi, a launcher.
pub const TOFI: Package = Package {
    name: "tofi",
    programs: &["tofi"],
    home: "https://github.com/philj56/tofi",
    dnf: Name::Missing,
    pacman: Name::Aur,
    ..SAME
};

/// bemenu, a launcher.
pub const BEMENU: Package = Package {
    name: "bemenu",
    programs: &["bemenu"],
    home: "https://github.com/Cloudef/bemenu",
    emerge: Name::As("dev-libs/bemenu"),
    ..SAME
};

/// wmenu, a launcher.
pub const WMENU: Package = Package {
    name: "wmenu",
    programs: &["wmenu"],
    home: "https://codeberg.org/adnano/wmenu",
    emerge: Name::As("gui-apps/wmenu"),
    ..SAME
};

/// swaylock, the lock screen.
pub const SWAYLOCK: Package = Package {
    name: "swaylock",
    programs: &["swaylock"],
    home: "https://github.com/swaywm/swaylock",
    emerge: Name::As("gui-apps/swaylock"),
    ..SAME
};

/// swayidle, which acts after a while without input.
pub const SWAYIDLE: Package = Package {
    name: "swayidle",
    programs: &["swayidle"],
    home: "https://github.com/swaywm/swayidle",
    emerge: Name::As("gui-apps/swayidle"),
    ..SAME
};

/// wlsunset, a night light.
pub const WLSUNSET: Package = Package {
    name: "wlsunset",
    programs: &["wlsunset"],
    home: "https://git.sr.ht/~kennylevinsen/wlsunset",
    ..SAME
};

/// ddcutil, which sets the brightness of external displays.
pub const DDCUTIL: Package = Package {
    name: "ddcutil",
    programs: &["ddcutil"],
    home: "https://www.ddcutil.com",
    emerge: Name::As("app-misc/ddcutil"),
    ..SAME
};

/// Waybar, a bar.
pub const WAYBAR: Package = Package {
    name: "waybar",
    programs: &["waybar"],
    home: "https://github.com/Alexays/Waybar",
    xbps: Name::As("Waybar"),
    emerge: Name::As("gui-apps/waybar"),
    ..SAME
};

/// CUPS, the service that prints.
pub const CUPS: Package = Package {
    name: "cups",
    programs: &["cupsd"],
    home: "https://openprinting.github.io/cups",
    emerge: Name::As("net-print/cups"),
    nix: Nix::Option("services.printing.enable = true;"),
    ..SAME
};

/// SANE's scanimage, which finds and uses scanners.
pub const SANE: Package = Package {
    name: "scanimage",
    programs: &["scanimage"],
    home: "http://www.sane-project.org",
    zypper: Name::As("sane-backends"),
    dnf: Name::As("sane-backends"),
    apt: Name::As("sane-utils"),
    pacman: Name::As("sane"),
    xbps: Name::As("sane"),
    apk: Name::As("sane-utils"),
    emerge: Name::As("media-gfx/sane-backends"),
    nix: Nix::Option("hardware.sane.enable = true;"),
};

/// sane-airscan, SANE's driver for driverless scanners.
pub const SANE_AIRSCAN: Package = Package {
    name: "sane-airscan",
    programs: &[],
    home: "https://github.com/alexpevzner/sane-airscan",
    emerge: Name::As("media-gfx/sane-airscan"),
    nix: Nix::Option("hardware.sane.extraBackends = [ pkgs.sane-airscan ];"),
    ..SAME
};

/// ipp-usb, which makes driverless USB devices reachable.
pub const IPP_USB: Package = Package {
    name: "ipp-usb",
    programs: &["ipp-usb"],
    home: "https://github.com/OpenPrinting/ipp-usb",
    apk: Name::Missing,
    nix: Nix::Option("services.ipp-usb.enable = true;"),
    ..SAME
};

/// The desktop portal.
pub const PORTAL: Package = Package {
    name: "xdg-desktop-portal",
    programs: &[],
    home: "https://github.com/flatpak/xdg-desktop-portal",
    emerge: Name::As("sys-apps/xdg-desktop-portal"),
    nix: Nix::Option("xdg.portal.enable = true;"),
    ..SAME
};

/// The backend of the desktop portal that shares the screen.
pub const PORTAL_WLR: Package = Package {
    name: "xdg-desktop-portal-wlr",
    programs: &[],
    home: "https://github.com/emersion/xdg-desktop-portal-wlr",
    emerge: Name::As("gui-libs/xdg-desktop-portal-wlr"),
    nix: Nix::Option("xdg.portal.wlr.enable = true;"),
    ..SAME
};

/// The backend of the desktop portal that opens files.
pub const PORTAL_GTK: Package = Package {
    name: "xdg-desktop-portal-gtk",
    programs: &[],
    home: "https://github.com/flatpak/xdg-desktop-portal-gtk",
    emerge: Name::As("sys-apps/xdg-desktop-portal-gtk"),
    nix: Nix::Option("xdg.portal.extraPortals = [ pkgs.xdg-desktop-portal-gtk ];"),
    ..SAME
};

/// dconf, which keeps the values of GSettings.
pub const DCONF: Package = Package {
    name: "dconf",
    programs: &[],
    home: "https://gitlab.gnome.org/GNOME/dconf",
    apt: Name::As("dconf-gsettings-backend"),
    emerge: Name::As("gnome-base/dconf"),
    nix: Nix::Option("programs.dconf.enable = true;"),
    ..SAME
};

/// The GSettings schemas of the desktop.
pub const DESKTOP_SCHEMAS: Package = Package {
    name: "gsettings-desktop-schemas",
    programs: &[],
    home: "https://gitlab.gnome.org/GNOME/gsettings-desktop-schemas",
    emerge: Name::As("gnome-base/gsettings-desktop-schemas"),
    ..SAME
};

/// The Qt 6 platform theme that follows the desktop portal.
pub const QT_PORTAL: Package = Package {
    name: "qt6-platformtheme-xdgdesktopportal",
    programs: &[],
    home: "https://www.qt.io",
    dnf: Name::As("qt6-qtbase-gui"),
    apt: Name::As("qt6-xdgdesktopportal-platformtheme"),
    pacman: Name::As("qt6-base"),
    xbps: Name::As("qt6-gui"),
    apk: Name::As("qt6-qtbase-x11"),
    emerge: Name::As("dev-qt/qtbase"),
    nix: Nix::Attribute("qt6.qtbase"),
    ..SAME
};

/// The Qt 6 platform theme that follows the GTK theme.
pub const QT_GTK: Package = Package {
    name: "qt6-platformtheme-gtk3",
    programs: &[],
    home: "https://www.qt.io",
    dnf: Name::As("qt6-qtbase-gui"),
    apt: Name::As("qt6-gtk-platformtheme"),
    pacman: Name::As("qt6-base"),
    xbps: Name::As("qt6-gui"),
    apk: Name::Missing,
    emerge: Name::As("dev-qt/qtbase"),
    nix: Nix::Attribute("qt6.qtbase"),
    ..SAME
};

/// qt6ct, which sets up the look of Qt 6 apps.
pub const QT6CT: Package = Package {
    name: "qt6ct",
    programs: &["qt6ct"],
    home: "https://www.opencode.net/trialuser/qt6ct",
    apk: Name::Missing,
    emerge: Name::As("gui-apps/qt6ct"),
    nix: Nix::Attribute("qt6Packages.qt6ct"),
    ..SAME
};

/// Kvantum, a style for Qt apps, with its manager.
pub const KVANTUM: Package = Package {
    name: "kvantum",
    programs: &["kvantummanager"],
    home: "https://github.com/tsujan/Kvantum",
    zypper: Name::Several(&["kvantum-qt6", "kvantum-manager"]),
    apt: Name::As("qt-style-kvantum"),
    emerge: Name::As("x11-themes/kvantum"),
    nix: Nix::Attribute("qt6Packages.qtstyleplugin-kvantum"),
    ..SAME
};

/// Symbols Nerd Font, the icons of the Nerd Fonts; Fedora has only patched ones.
pub const NERD_FONT: Package = Package {
    name: "Symbols Nerd Font",
    programs: &[],
    home: "https://www.nerdfonts.com",
    zypper: Name::As("nerdfonts-symbolsonly-fonts"),
    dnf: Name::Missing,
    apt: Name::Missing,
    pacman: Name::As("ttf-nerd-fonts-symbols"),
    xbps: Name::As("nerd-fonts-symbols-ttf"),
    apk: Name::As("font-nerd-fonts-symbols"),
    emerge: Name::As("media-fonts/symbols-nerd-font"),
    nix: Nix::Font("nerd-fonts.symbols-only"),
};

/// Font Awesome, an icon font.
pub const FONT_AWESOME: Package = Package {
    name: "Font Awesome",
    programs: &[],
    home: "https://fontawesome.com",
    zypper: Name::As("fontawesome-fonts"),
    dnf: Name::As("fontawesome-fonts-all"),
    apt: Name::As("fonts-font-awesome"),
    pacman: Name::As("otf-font-awesome"),
    xbps: Name::As("font-awesome6"),
    apk: Name::As("font-awesome"),
    emerge: Name::As("media-fonts/fontawesome"),
    nix: Nix::Font("font-awesome"),
};

/// The Noto fonts, which have the characters of nearly every script.
pub const NOTO_FONTS: Package = Package {
    name: "Noto",
    programs: &[],
    home: "https://fonts.google.com/noto",
    zypper: Name::As("google-noto-fonts"),
    dnf: Name::As("google-noto-fonts-all"),
    apt: Name::As("fonts-noto-core"),
    pacman: Name::As("noto-fonts"),
    xbps: Name::As("noto-fonts-ttf"),
    apk: Name::As("font-noto-all"),
    emerge: Name::As("media-fonts/noto"),
    nix: Nix::Font("noto-fonts"),
};

/// The Noto fonts for Chinese, Japanese and Korean, which are packages of their own.
pub const NOTO_CJK_FONTS: Package = Package {
    name: "Noto CJK",
    programs: &[],
    home: "https://github.com/notofonts/noto-cjk",
    zypper: Name::As("google-noto-sans-cjk-fonts"),
    dnf: Name::As("google-noto-sans-cjk-fonts"),
    apt: Name::As("fonts-noto-cjk"),
    pacman: Name::As("noto-fonts-cjk"),
    xbps: Name::As("noto-fonts-cjk"),
    apk: Name::As("font-noto-cjk"),
    emerge: Name::As("media-fonts/noto-cjk"),
    nix: Nix::Font("noto-fonts-cjk-sans"),
};

/// gammastep, a night light.
pub const GAMMASTEP: Package = Package {
    name: "gammastep",
    programs: &["gammastep"],
    home: "https://gitlab.com/chinstrap/gammastep",
    apk: Name::Missing,
    emerge: Name::As("x11-misc/gammastep"),
    ..SAME
};

/// swaybg, which draws the wallpaper.
pub const SWAYBG: Package = Package {
    name: "swaybg",
    programs: &["swaybg"],
    home: "https://github.com/swaywm/swaybg",
    emerge: Name::As("gui-apps/swaybg"),
    ..SAME
};

/// kanshi, which switches between display profiles.
pub const KANSHI: Package = Package {
    name: "kanshi",
    programs: &["kanshi"],
    home: "https://gitlab.freedesktop.org/emersion/kanshi",
    emerge: Name::As("gui-apps/kanshi"),
    ..SAME
};

/// wl-mirror, which shows a display on another one.
pub const WL_MIRROR: Package = Package {
    name: "wl-mirror",
    programs: &["wl-mirror"],
    home: "https://github.com/Ferdi265/wl-mirror",
    ..SAME
};

/// mako, a notification daemon.
pub const MAKO: Package = Package {
    name: "mako",
    programs: &["mako", "makoctl"],
    home: "https://github.com/emersion/mako",
    apt: Name::As("mako-notifier"),
    emerge: Name::As("gui-apps/mako"),
    ..SAME
};

/// `SwayNotificationCenter`, a notification daemon with a panel.
pub const SWAYNC: Package = Package {
    name: "swaync",
    programs: &["swaync", "swaync-client"],
    home: "https://github.com/ErikReider/SwayNotificationCenter",
    zypper: Name::As("SwayNotificationCenter"),
    dnf: Name::As("SwayNotificationCenter"),
    apt: Name::As("sway-notification-center"),
    xbps: Name::As("SwayNotificationCenter"),
    nix: Nix::Attribute("swaynotificationcenter"),
    ..SAME
};

/// dunst, a notification daemon.
pub const DUNST: Package = Package {
    name: "dunst",
    programs: &["dunst"],
    home: "https://dunst-project.org",
    emerge: Name::As("x11-misc/dunst"),
    ..SAME
};

/// SwayOSD, the on-screen display of the media keys.
pub const SWAYOSD: Package = Package {
    name: "swayosd",
    programs: &["swayosd-client", "swayosd-server"],
    home: "https://github.com/ErikReider/SwayOSD",
    zypper: Name::Missing,
    dnf: Name::Missing,
    xbps: Name::As("SwayOSD"),
    apk: Name::Missing,
    ..SAME
};

/// WirePlumber, whose wpctl sets the volume.
pub const WIREPLUMBER: Package = Package {
    name: "wireplumber",
    programs: &["wpctl"],
    home: "https://gitlab.freedesktop.org/pipewire/wireplumber",
    emerge: Name::As("media-video/wireplumber"),
    ..SAME
};

/// brightnessctl, which sets the brightness.
pub const BRIGHTNESSCTL: Package = Package {
    name: "brightnessctl",
    programs: &["brightnessctl"],
    home: "https://github.com/Hummer12007/brightnessctl",
    ..SAME
};

/// playerctl, which controls media players.
pub const PLAYERCTL: Package = Package {
    name: "playerctl",
    programs: &["playerctl"],
    home: "https://github.com/altdesktop/playerctl",
    emerge: Name::As("media-sound/playerctl"),
    ..SAME
};

/// dex, which starts the XDG autostart entries.
pub const DEX: Package = Package {
    name: "dex",
    programs: &["dex"],
    home: "https://github.com/jceb/dex",
    dnf: Name::As("dex-autostart"),
    emerge: Name::As("x11-misc/dex"),
    ..SAME
};

/// Document Scanner, GNOME's scan app.
pub const SIMPLE_SCAN: Package = Package {
    name: "simple-scan",
    programs: &["simple-scan"],
    home: "https://gitlab.gnome.org/GNOME/simple-scan",
    emerge: Name::As("media-gfx/simple-scan"),
    ..SAME
};

/// Skanpage, KDE's scan app.
pub const SKANPAGE: Package = Package {
    name: "skanpage",
    programs: &["skanpage"],
    home: "https://apps.kde.org/skanpage",
    apk: Name::Missing,
    nix: Nix::Attribute("kdePackages.skanpage"),
    ..SAME
};

/// `XSane`, a scan app.
pub const XSANE: Package = Package {
    name: "xsane",
    programs: &["xsane"],
    home: "http://www.sane-project.org",
    pacman: Name::Missing,
    apk: Name::Missing,
    emerge: Name::As("media-gfx/xsane"),
    ..SAME
};

/// OpenConnect, which signs in to VPNs in the browser.
pub const OPENCONNECT: Package = Package {
    name: "openconnect",
    programs: &["openconnect"],
    home: "https://www.infradead.org/openconnect",
    emerge: Name::As("net-vpn/openconnect"),
    ..SAME
};

/// curl, which downloads files.
pub const CURL: Package = Package {
    name: "curl",
    programs: &["curl"],
    home: "https://curl.se",
    emerge: Name::As("net-misc/curl"),
    ..SAME
};

/// qt5ct, which sets up the look of Qt 5 apps.
pub const QT5CT: Package = Package {
    name: "qt5ct",
    programs: &["qt5ct"],
    home: "https://www.opencode.net/trialuser/qt5ct",
    apk: Name::Missing,
    nix: Nix::Attribute("libsForQt5.qt5ct"),
    ..SAME
};

/// Everything in the table.
pub const ALL: &[Package] = &[
    NM_CONNECTION_EDITOR,
    BLUEMAN,
    PWVUCONTROL,
    PAVUCONTROL,
    SYSTEM_CONFIG_PRINTER,
    GRIM,
    SLURP,
    WL_CLIPBOARD,
    CLIPHIST,
    SWAPPY,
    SATTY,
    WF_RECORDER,
    WL_SCREENREC,
    FUZZEL,
    WOFI,
    ROFI,
    TOFI,
    BEMENU,
    WMENU,
    SWAYLOCK,
    SWAYIDLE,
    WLSUNSET,
    DDCUTIL,
    WAYBAR,
    CUPS,
    SANE,
    SANE_AIRSCAN,
    IPP_USB,
    PORTAL,
    PORTAL_WLR,
    PORTAL_GTK,
    DCONF,
    DESKTOP_SCHEMAS,
    QT_PORTAL,
    QT_GTK,
    QT6CT,
    KVANTUM,
    NERD_FONT,
    FONT_AWESOME,
    NOTO_FONTS,
    NOTO_CJK_FONTS,
    GAMMASTEP,
    SWAYBG,
    KANSHI,
    WL_MIRROR,
    MAKO,
    SWAYNC,
    DUNST,
    SWAYOSD,
    WIREPLUMBER,
    BRIGHTNESSCTL,
    PLAYERCTL,
    DEX,
    SIMPLE_SCAN,
    SKANPAGE,
    XSANE,
    OPENCONNECT,
    CURL,
    QT5CT,
];
