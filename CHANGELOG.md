# Changelog

All notable changes to Sway Things, written for users. git-cliff drafts each section from the Conventional Commits.

## 0.15.0 (2026-12-29)

A page lists every program Sway Things works with and how to install it; settings whose program is missing are no longer
hidden; swaync's notification panel can slide in and out, on a page that shows how it looks; and a copy button no longer
crashes the app where no accessibility service runs.

### Pages

- **Helper Programs** is new: every program Sway Things works with, what it is for, the pages that use it and whether it
  is installed. A missing one comes with the command that installs it, ready to copy. Where one of several programs is
  enough, they share a row.
- **Settings whose program is missing** stay in view, locked, with the command that installs it. Before, some were
  hidden, such as the media keys. A switch that is already on can still be turned off.
- **Notifications**, for swaync:
  - A small desktop shows the panel with your colors, corners, position, width, widgets and buttons, and follows every
    change.
  - _Slides in and out_ lets the panel slide from the side it is on. A click beside it or Esc closes it. It is off by
    default and needs swaync 0.12.
  - More buttons: keep the computer awake, and a screenshot of an area or of the display. Those below _More controls_
    fold out in the panel.
  - _Your own stylesheet_ is read after the look, so its rules win. Importing your swaync config takes its `style.css`
    along and leaves the file as it is.
  - If a line in your sway config opens the panel past the slide, the page shows what to write instead.

### App

- Esc closes a window that was opened directly at a page, such as from the bar. The app started normally stays open.
- **How to install something** is said the same way everywhere, with the command for openSUSE, Fedora, Debian, Ubuntu,
  Arch, Void, Alpine and Gentoo, and the option on NixOS. On Arch it uses paru or yay for what is only in the AUR.
- The commands and config lines in the checkup can be copied.

### Command line

- `sway-things doctor` reports a setting that is on while its program is missing, covers every helper program, and
  prints what to run or write on a line of its own. `--json` lists it as `copy`.
- `sway-things hook panel` opens and closes swaync's panel with the slide, for a binding or a bar of your own.

### Bug reports

- A click on a copy button no longer crashes the app where no accessibility service runs, as in a sway session without
  at-spi2-core. The same happened with other messages for screen readers.
- The settings of the Notifications page reach swaync also where its systemd service or your sway config starts it with
  its own config. The page and `sway-things doctor` show how to hand it over, and a command that restarts it.
- With _Frosted glass_, the Do Not Disturb switch and the sliders in swaync's panel can be seen again, and your accent
  and corners reach all of the panel.
- The focus ring of a button at the bottom of a section is no longer cut off.

### Packages

- **D-Bus:** zbus 6.9 fixes a vulnerability (RUSTSEC-2026-0724). A message with an unknown header field could cut the
  app off from D-Bus.
- **From source:** building needs Rust 1.89 or newer.
- No new requirements.

## 0.14.0 (2026-12-28)

Sway Things has a look and motion of its own, the same on every desktop; Wallpaper shows pictures and collections in
rows, with a way back to the picture before; Bar keeps its preview in view and folds its groups; displays have numbers
you choose; and Qt apps get their look from Apps Look & Feel.

### A look of its own

- **A GTK theme and your `gtk.css` no longer change the app.** It follows your system font and text size, light or dark,
  and the wish for more contrast. The accent color stays sway's focus color, or a blue. Your settings stay as they are,
  and the look of your other apps doesn't change.
- **Motion:** sections unfold, pages fade in, and what you drag makes room. All of it can be interrupted, and none of it
  runs while animations are off.
- **Switches wait for the system.** Bluetooth, Wi-Fi, VPN, printers and the time service show a ring until the change is
  done. A second click cancels it or takes it back.
- **Errors show at the row they are about**, no longer at the top of the page.
- **_Reset Page_ acts at once** and offers _Undo_ for ten seconds. Notes with _Undo_ show over the bottom of the page.
- **Sliders** carry their value on the handle. A double click or a digit types an exact one.
- **Colors, fonts, dates, times and emoji** have pickers of their own. A color can be picked from the screen.
- **Arrow keys** only move the highlight in a list of choices. Enter picks.
- **Narrow windows** keep the icons of the sidebar beside the page. A click on one spreads out the whole list.

### Pages

- **Wallpaper:**
  - Folders and collections are rows of pictures that go on sideways. _Show All_ opens one of them.
  - A click on a picture of a collection shows it. The collection goes on taking turns from there.
  - A collection can be put in order, by dragging or with Alt and the arrow keys, and pictures can be left out of it
    without touching the files. Its settings are in _Options_, where _Change picture_ can also be _Never_.
  - _Previous Picture_ goes back, also in random order, and the page says when the next picture comes.
  - A collection says that it is in use, or has a _Use_ button. A new one gets its name in the menu of the + on a
    picture.
- **Bar:**
  - The preview stays in view while the page scrolls. Four sections take the place of six, and rows that change nothing
    for your bar are left out.
  - Lanes and groups fold, and stay folded the next time. _Find an Item_ opens the ones that hold what you look for.
- **Displays:** with two or more displays, each has a _Number_ you can choose, remembered for each combination of
  displays. An arrow beside it goes back to numbers from left to right. Tabs use short names, and the tiles stand out in
  light mode too.
- **Workspaces:**
  - The map shows the displays as screens with their workspaces on them. A click moves a workspace to the next display,
    and it can be dragged to any other. If that makes the placement _Fixed_, a note offers _Undo_.
  - _Order of the displays_ places the workspaces from left to right, from right to left or by number.
  - Keys for workspaces 11 to 20, and keys that move a workspace to another display. Both are off by default, and the
    page lists which of your own shortcuts they would replace.
- **Apps Look & Feel:** _Qt apps_ sets the look of Qt apps: like GTK apps, following the style, or with qt5ct, qt6ct or
  Kvantum. It marks what isn't installed, gives the command that installs it, and applies after the next login.
- **Sound:** the microphone of a Bluetooth headset has a _Test_ button, and the meter of a microphone shows only its
  sound, not a constant offset.
- **Windows:** the colors of all kinds of windows are in one section.
- **Environment:** a variable of yours that a setting can write now keeps working until you use that setting. Its line
  names the setting.

### App

- The search finds pages by more words, such as “monitor” or “resolution” for Displays and “volume” for Sound.
- **Gray rows say why**, and name a setting that is on the same page.
- The dialogs of a shortcut and a gesture point out errors only after something was entered.
- Rows with several values name them where they could be mixed up, such as “Above: 0 px · Below: 0 px”.
- **An older `sway-things` that is still installed** no longer goes unnoticed. While sway runs its hooks with it, the
  app and `sway-things doctor` name its version.

### Bug reports

- Several quick changes one after the other are all kept. Before, a later one could undo the first.
- waybar no longer runs twice where `waybar.service` is enabled. The service's waybar is the bar then, and the Bar page
  and `sway-things doctor` say how to turn the service off.
- Workspaces stand on the right displays after login also where the sway config starts kanshi again.
- A download of the Sway Things photos that hangs gives up after 30 seconds, and the page can be used again.
- The folder of the downloaded photos can't be taken out of its collection by accident.
- Keyboard Shortcuts no longer damages the name of a workspace when you change the keys that lead to it.
- One environment variable that isn't allowed no longer makes all the others disappear.
- Changing the unit of a collection's interval keeps the time. Before, 30 minutes became 30 hours.
- What a newer version remembered about the displays stays when an older one saves them. This works from 0.14.0 on.
- A sway config whose variables grow very long no longer keeps the app busy for many seconds.

### Packages

- No new requirements. qt5ct, qt6ct and Kvantum are optional.

## 0.13.0 (2026-12-17)

Wallpaper offers the Sway Things photos to download, on a calmer page; the focused window takes its color from the
wallpaper; saving no longer freezes the window; Ctrl+Q quits; and Arch Linux installs from a pacman repository, with
packages for more distributions besides.

### Pages

- **Wallpaper:**
  - The Sway Things photos are a collection to download. Its tile in _Collections_ says how many photos and megabytes
    come from github.com, and to which folder. After the download, the collection takes turns like any other, and a
    later release offers its new photos there. A photo names its title and photographer. Each photo is kept only if its
    checksum matches.
  - The page is calmer: the fits sit below the preview, each tab has one button beside the tabs, and pictures show as
    tiles without captions, more of them in a row.
  - The wallpaper folder is picked on the Pictures tab, no longer in About, and _Reset Page_ resets it too.
- **Windows:** _From the wallpaper_ offers up to five colors of the picture a display shows. A click gives the focused
  window that color, and the app's accent follows. With different pictures on the displays, a drop-down picks the
  display.

### Command line

- `sway-things wallpaper download` downloads the Sway Things photos. It asks first unless `--yes`, skips the photos that
  are there already and names each one that failed, with the reason.

### App

- Ctrl+Q quits and Ctrl+W closes the window. A risky change that waits to be kept is undone first.
- Saving a setting no longer freezes the window while the disk is busy. The files are written in the background, still
  synced to disk.
- Changing the text size or the theme is quick also after many pages were opened: only the page shown is restyled.
- Apps & Autostart and the app picker read the icon files of apps in the background.

### Bug reports

- The wallpaper preview keeps its height when you switch tabs.

### Packages

- **Arch Linux:** the openSUSE Build Service builds a pacman repository, and the install script adds it, after checking
  the key's fingerprint, then installs with `pacman -Syu`. The README shows the manual steps. `makepkg` with the release
  `PKGBUILD` stays the alternative.
- **New:** Fedora 45, Ubuntu 26.10, openSUSE Slowroll and Tumbleweed on aarch64. Fedora 43 has reached its end of life
  and gets no more packages. The install script also takes derivatives, such as Linux Mint, Pop!_OS, EndeavourOS,
  CachyOS and Manjaro, to the packages of their base.
- A rebuild on the openSUSE Build Service now gets a file name of its own on Arch Linux, Debian and Ubuntu. Before, a
  mirror could keep serving the old package under the same name, which pacman refused.
- **From source:** the README names the packages to install on each distribution, and `just build` says which
  development files are missing before it starts.
- No new requirements. Downloading the photos needs curl.

## 0.12.0 (2026-12-14)

The lock screen shows the screen blurred, or pictures of a folder, with plain swaylock; one slider makes all windows
translucent; Keyboard Shortcuts asks what happens to a shortcut whose keys a new one takes and offers locking and the
notification panel as actions; every command to run comes with a copy button; and Arch Linux users install a release
with `makepkg`.

### Pages

- **Lock Screen:** _Background_ shows the screen blurred, with its blur strength and darkening, or deals the pictures of
  a folder to the displays. It works with plain swaylock, no swaylock-effects needed: grim takes the picture, and
  without grim a note gives the command that installs it. The pictures of the screen are readable only by you and gone
  once the screen is locked.
- **Windows:** _Opacity of all windows_ makes every window see-through. An app's own opacity still wins. While blur is
  on and nothing is translucent, a note says that blur needs it.
- **Keyboard Shortcuts:**
  - Saving a shortcut on keys another one has asks what happens to the old one: new keys for it, or replace it.
  - Locking the screen, the notification panel and Do Not Disturb are actions of the shortcut dialog. Lock Screen and
    Notifications show the keys of such a shortcut, your own included, and open the dialog from there.
  - The keys of the terminal, the launcher and the screenshots are set here only. Apps & Autostart and Screenshots &
    Clipboard show them and lead here. Choosing a terminal or launcher takes over the shortcut that opens it already.
- **Printers & Scanners:** tells a missing CUPS from a stopped one, each with its command to copy, and gives the
  commands for ipp-usb and the scanner group.
- **Bluetooth, Network, Sound and more:** every command to run is in a block with a copy button, after a sentence that
  says what it does.
- **Displays:** a command to copy adds the include line to the kanshi config, at the top, and takes an older one away.
  Sway Things still never writes that file.

### Bug reports

- The bar shows up at once at login, not after two seconds.
- Workspaces open on their display again after docking or another change of displays. To clear what sway kept from the
  displays before, the workspaces hook reloads sway once where needed, at most three times a minute.
- The battery icon of a Bluetooth device stays, with its bolt, while the device charges.
- A display turned upright gets as much blur on the lock screen as the others, and the preview looks like the lock.
- The page list on the website shows no gray blocks.

### Packages

- **Arch Linux:** every release publishes a `PKGBUILD`. Download it from the latest release and run `makepkg -si`, as
  the README shows. The AUR package follows once AUR registration reopens. The install script points Arch users there.
- Same distributions as 0.11 from the openSUSE Build Service: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and
  Ubuntu 26.04; Fedora Rawhide and Debian unstable on a best-effort basis. No new requirements. The blurred lock screen
  needs grim.

### Project

- Questions go to [GitHub Discussions](https://github.com/mowi12/sway-things/discussions), and every release is
  announced there. Bugs and feature requests stay issues.
- The README shows the app in screenshots and is shorter to read.

## 0.11.0 (2026-12-13)

Network connects to WPA-Enterprise (802.1X) Wi-Fi and adds WireGuard, OpenConnect and OpenVPN connections, from a form
or a file; Keyboard Shortcuts binds touchpad gestures; a new Accessibility page switches high contrast, animations and
more; and the sidebar is regrouped, with every page built from the same components and texts reviewed against one
writing guide.

### Pages

- **Network:**
  - _Connect_ on a WPA-Enterprise (802.1X) network opens a dialog for the sign-in method (PEAP, TTLS or TLS), the user
    name, the password or certificate and key, and how the server is checked. A wrong password is asked for again.
  - _Add VPN…_ makes a WireGuard connection from a form, with a key pair generated for you and its public key to copy to
    the server, and an OpenConnect or OpenVPN connection when its NetworkManager plugin is installed.
  - _Import from File…_ fills the WireGuard form from a `.conf` file, leaving out the commands it never runs, and
    imports OpenVPN, vpnc and Libreswan files.
  - Signing in to a VPN offers to remember the user name, the group and the password, each with a box of its own;
    _Forget Sign-In_ in the VPN's menu forgets them, and _Remove…_ deletes the VPN.
- **Keyboard Shortcuts:** a _Touchpad Gestures_ section lists every swipe, pinch and hold with what it does, adds and
  changes them like shortcuts, and offers the three-finger swipes between workspaces in one click.
- **Accessibility:** a new page that switches high contrast, status shapes, animations, hidden scrollbars and the
  blinking text cursor of GTK apps, and links to the cursor size, text size and key repeat on their pages. A note says
  when no Settings portal passes them on to newer GTK apps.
- **Sidebar:** six groups, Devices, Connections, Screens, Appearance, Desktop and System. Power & Lock is split into
  Power & Battery (power mode, batteries, the lid and the power button) and Lock Screen (idle, locking and its style).
- **Every page:** messages, notes, steps, dialogs, cards, badges, tabs and lists look and behave the same everywhere; a
  row's reset and _This machine only_ sit beside its title. The texts follow one writing guide, and paths, commands and
  variable names show in a monospace font. The Wallpaper page fits a narrow window.

### Command line

- `sway-things open` takes `power-battery` and `lock-screen`; `power-lock` is gone.

### Bug reports

- The prompt of a command to copy is readable in the light theme.
- The checkup's findings end with a period again.

### Packages

- Same distributions as 0.10: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis. No new requirements. OpenConnect and OpenVPN
  connections need their NetworkManager plugin.

## 0.10.0 (2026-12-06)

Keyboard Shortcuts shows, adds and edits binding modes such as the resize mode and prints a cheat sheet; workspaces get
names and icons and gaps of their own; the Windows page sets an opacity per app and applies a color preset in one click;
and the Bar page names its lanes Start and End and warns about a missing icon font.

### Pages

- **Keyboard Shortcuts:**
  - Binding modes: the bindings of each mode, such as the resize mode, are listed in a group of their own. A binding's
    dialog has a _Mode_ field, _Add Mode…_ in the ⋮ menu makes a mode (starting from the resize mode if you like) with
    the keys that enter it, and _Remove Mode…_ on its group removes it with those keys. Changes take effect at once.
  - _Print…_ and _Export as PDF…_ in the ⋮ menu make a cheat sheet of every binding in effect, in the groups of the
    page.
- **Workspaces:** a name per workspace number, with an emoji as its icon. The number stays first, so the keys and the
  placement by number keep working; the bars show the name only. A waybar config of your own that shows numbers only is
  pointed out, with its file and line.
- **Windows:**
  - _Color presets_: Catppuccin (Latte, Frappé, Macchiato, Mocha), Nord, Gruvbox, Dracula and Solarized set every window
    color in one click, with Undo.
  - _Opacity per app_: pick an app with open windows, or type its app_id or class, and set its opacity.
  - Gaps per workspace: inner and outer gaps of their own for the workspaces you add.
- **Bar:** the lanes are named Start, Center and End and mirror in right-to-left languages, as Waybar's do. A warning
  below the preview names an icon font the bar needs that isn't installed, and how to install it.
- **Printers & Scanners:** the printers and jobs follow CUPS's events instead of being read every 2 seconds.

### Command line

- `get`, `set` and `reset` take `--workspace <name>` for the settings of one workspace and `--app <id>` for those of one
  app.
- `sway-things doctor` reports an icon font the bar needs that isn't installed.

### Bug reports

- A saved layout or a changed profile reaches kanshi again where kanshictl is missing (Debian 13).
- Resetting a workspace's gaps no longer removes it from the list.
- New windows get the app opacity set last, also after it was set back to an earlier value.
- Links to sway-things.org show the preview image.

### Packages

- Same distributions as 0.9: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis. No new requirements.

## 0.9.0 (2026-12-02)

A new look without new pages: Sway Things has a new logo and app icon, and the website is redesigned to match.

### App

- A new app icon, in your app menu, the window list and software centers.

### Website

- sway-things.org has a new design. The requirements are grouped by page, and the install command shows both ways to run
  the install script.

### Packages

- Same distributions as 0.8: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis. No new requirements.
- The Fedora package no longer runs out of memory while its tests build on aarch64.

## 0.8.0 (2026-12-01)

A new Power & Lock page locks the screen, turns it off and suspends after a while, sets the lock screen's look, switches
the power mode and shows the battery; the Displays page can turn the laptop's panel off when the lid closes at a desk;
and About & Maintenance checks your setup, shows the full system details and restores earlier settings.

### Pages

- **Power & Lock** (new):
  - _Lock and Turn Off_ starts swayidle: lock the screen, turn the screens off and suspend after a while, with separate
    times on battery and plugged in, and lock before sleep. Off by default. A swayidle of your own keeps running, and
    the page shows what it does and how to hand it over.
  - _Lock Screen_ sets swaylock's look: following the app's theme (each display's wallpaper, the window colors and the
    accent) or your own background, picture, indicator and colors, with blur and a clock when swaylock-effects is
    installed. A preview shows it, and _Lock Now to Try_ locks with it.
  - _Lid and Power Button_ shows what the system does when the lid closes (on battery, plugged in, with another display
    on) and when the power button is pressed. These are the system's settings: _Change…_ gives the command that changes
    them, to run in a terminal.
  - _Power Mode_ switches between power saver, balanced and performance (power-profiles-daemon or tuned-ppd), says why
    performance is reduced and which apps hold a mode, and can save power on battery by itself.
  - _Battery_ shows the charge, the time left and the battery's health, and limits charging to protect it where the
    computer supports it (through UPower, or a command to run for other limits).
- **Displays:** _Turn off the built-in display when the lid closes_ (off by default): with another display on, closing
  the lid turns the laptop's panel off and its workspaces move to the other display; opening it brings both back. Also
  on the lock screen, after a reload and with kanshi. With no other display on, the system decides as before.
- **About & Maintenance:**
  - _Checkup_ runs the checks of `sway-things doctor` each time the page shows and lists only what needs attention, each
    with what can be done: regenerate or overwrite a generated file, show how to add the include line, go to the setting
    or open your config at the line. _Reload sway_ and _Copy Report_ are there too.
  - _System Details…_ shows everything by group, with the hardware (graphics cards, displays, input devices) and, for a
    missing tool, the command that installs it on your distribution.
  - _Backup & Restore_ lists the earlier states of your settings with what differs from now, restores one, and exports
    or imports your settings as one file. A restore or import can be kept or reverted, like a risky change.
- **Brightness & Night Light:** a ThinkPad keyboard light in its automatic mode shows _Auto_ instead of full brightness.
- **Wallpaper:** a daily collection changes at local midnight (or at the first login of the day) instead of 24 hours
  after the last change.

### App

- Every command to run and every line to put into a file is shown the same way on every page: set off from the text,
  wrapping only between words, with its copy button inside.

### Command line

- New: `sway-things power-profile get|set`, `history` (with `restore`), `export` and `import`.
- `sway-things doctor` prints the system details by group with the hardware, `--json` adds them, and a missing tool
  comes with its install command. New checks: the lid bound by your config too, and the system also acting when the lid
  closes at a desk.

### Packages

- Same distributions as 0.7: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis. No new requirements: swayidle, swaylock (or
  swaylock-effects), power-profiles-daemon and UPower are optional, and a page says how to install what it needs.

## 0.7.0 (2026-11-30)

A maintenance release without new pages: the window no longer stalls while Sway Things reads files or waits for
programs, a change shows faster on the busiest pages, and the app and the command line now do everything in your session
through one shared core.

### App

- The window stays responsive while pages read their files, look for tools or ask services: Brightness & Night Light,
  Screenshots & Clipboard, Printers & Scanners, Environment, Apps & Autostart, Keyboard Shortcuts and Bar now do that
  work in the background, and so does the start of the app (the keyboard layouts, the themes, the installed apps and the
  watch of your sway config).
- A change shows faster: only the rows whose settings changed read them again, once per change, and the Bar page, the
  Wallpaper page and Keyboard Shortcuts rebuild their previews and lists only when what they show changed.
- The clipboard history's watcher, the night light's tool and the timers of wallpaper collections follow your settings
  the same way from the app and from the command line, also while their page isn't open, and once when the app starts. A
  change that doesn't affect when pictures change, such as a picture's fit, no longer restarts the timers, so the next
  picture isn't put off.
- With kanshi setting up the displays, a failure to note the workspaces a mirrored display gave away is reported.

### Command line

- `sway-things doctor` no longer stalls on large sway configs while it checks the bar.
- A `set` or `reset` of a display says once, not twice, `error:` when sway can't list its displays.

### Under the hood

- Only the core talks to sway; the app and the command line go through it, and architecture tests in CI keep it that
  way. The GUI tests now fail on a step of the main loop that blocks for more than a quarter of a second.

### Project

- The Code of Conduct names its own contact for reports: `conduct@sway-things.org`.

### Packages

- Same distributions as 0.6: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis. No new requirements.

## 0.6.0 (2026-11-27)

A new Bar page for waybar and swaybar, and three System pages: Brightness & Night Light, Region & Time and Environment.
Printers became Printers & Scanners and scans documents into files.

### Pages

- **Bar:** set up waybar, or swaybar as the alternative, from a preview of the bar over your wallpaper. Add items from a
  picker with search and a sample of each, drag them between the Left, Center and Right lanes (or move them with Alt and
  the arrow keys), and change each item's basic settings in plain words, with every option under _Advanced_. Group items
  into one pill, with a drawer that shows the others only on hover. Pick a look (Simple, GNOME-like, Floating islands,
  Minimal, Large & high contrast, Like your windows, Classic Waybar, Glass on SwayFX), the size and the position, and
  show the bar always or only while a key is held. Your own commands run as items with a test run, and templates cover a
  pomodoro timer with its phases, the camera, updates, a battery warning, VPN, system load, a power menu and the
  notification center. Your existing waybar config can be imported as a starting point. Sway Things' bar can take the
  place of the `bar { … }` block of your config without editing it, and _Switch Back to My Own Bar_ brings yours back.
- **Usage limits of Claude Code and Codex in the bar:** three templates in the picker's _Custom_ category show how much
  of their usage limits the two command line agents have used, each on its own or as one pill that always shows your
  main agent and the other one only at 80 % or at its limit; hovering shows the details and a click refreshes. These
  templates, and the check for updates, reach the network, so the page asks before it adds them and says what they send
  where and how often. Waybar runs them, never Sway Things. Each sends your login only to its own vendor and asks it at
  most every five minutes.
- **Brightness & Night Light:** the brightness of the screen, of external monitors through ddcutil and of the keyboard
  light, also as `sway-things brightness`; a night light with wlsunset or gammastep, from sunset to sunrise where you
  are, at fixed times or always on, also as `sway-things night-light`.
- **Region & Time:** the time zone, automatic time and the clock through systemd-timedated; a time zone that follows
  where the computer is, through geoclue and off by default; and the language and formats for you, with a preview, and
  for the whole system through systemd-localed.
- **Environment:** the Wayland variables for older Qt 5, SDL 2, Java and Electron apps, each falling back to X11; an
  editor for your environment variables in Sway Things' own `environment.d` file, with the variables of the other files
  shown read only; a check of the XDG desktop portals for screen sharing and file pickers, with fixes in Sway Things'
  own files; and the choice of how screen sharing picks a display.
- **Printers & Scanners:** the Printers page, redesigned after GNOME Settings, now lists the scanners SANE finds and the
  driverless ones on the network, says what is missing for the others (scanimage, sane-airscan, ipp-usb, access to a USB
  scanner), and scans into PNG, JPEG, TIFF or PDF, with a preview and every sheet of the document feeder in one PDF. A
  printer's queue opens from the jobs on its line, and new printers are added unshared. `sway-things open printers`
  still opens the page.

### Displays and Wallpaper

- The Wallpaper page shows the displays in the same arrangement and look as the Displays page.
- The Wallpaper page's tabs, and the text of rows beside their controls, get the width they need.

### Bluetooth and Network

- Bluetooth shows whether a device is charging, from UPower or the kernel, and its battery level no longer jumps after
  charging.
- A VPN that fails before it is connected says why.

### Screenshots & Clipboard

- Recording the screen works where ffmpeg has no libx264: wf-recorder is asked for a codec and falls back to the next.
- A second press of the record key while a region is being selected no longer starts a second recording.
- The window no longer freezes for up to three seconds after the clipboard history is switched.

### App and command line

- `sway-things doctor` checks the XDG desktop portals in an Environment section, names UPower in the system details, and
  reports what is missing for scanners.

### Packages

- Same distributions as 0.5: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis.
- The new pages use optional tools when installed and say what to install otherwise: waybar, curl and jq for the usage
  templates, ddcutil, wlsunset or gammastep, geoclue, systemd's timedated and localed, xdg-desktop-portal-wlr and
  xdg-desktop-portal-gtk, SANE's scanimage with sane-airscan and ipp-usb, and UPower.

## 0.5.0 (2026-11-23)

Five new pages for the desktop around your windows: Keyboard Shortcuts, Screenshots & Clipboard, Apps & Autostart,
Notifications and Printers. Every key binding in one place, the daily tools set up from the app, and the printers on the
network added in a click.

### Pages

- **Keyboard Shortcuts:** every key binding sway has, yours with the file and line they come from and those of Sway
  Things, in words grouped by what they do, and searchable by keys or command. Add, change or remove a binding by
  pressing the new keys; a binding of your own config is changed or removed in Sway Things' files, never in yours, and
  the row says so, with a way back. Two bindings on the same keys are shown as a conflict. Ready-made choices cover the
  media keys (volume, brightness, playback), with an on-screen display through SwayOSD, and the main modifier of the
  bindings Sway Things makes.
- **Screenshots & Clipboard:** keys for a screenshot of an area, a window, a display or all displays (grim and slurp),
  copied, saved to a folder with a name pattern of your choice, or opened in swappy or satty; a clipboard history with
  cliphist and a key that picks from it; and a key that starts and stops a screen recording (wf-recorder or
  wl-screenrec). The same works from the command line: `sway-things screenshot`, `record` and `clipboard pick`.
- **Apps & Autostart:** the terminal and the launcher, taken from the installed ones, with their keys; the default apps
  (web browser, file manager, mail, image viewer, PDF viewer, video and music player, text editor) in Sway Things' own
  `sway-mimeapps.list`, so your `mimeapps.list` stays as it is; and one list of everything that starts at login: the
  entries of Sway Things, the `exec` lines of your config, and the XDG autostart entries, with a note and the fix when
  nothing in your session starts the latter.
- **Notifications:** Do Not Disturb for mako, swaync and dunst, also as `sway-things notifications dnd` for a key or a
  bar. The page says which daemon runs and what starts it, can start one with sway, and sends a test notification. For
  mako and swaync it sets the position, timeout, size, font and colors (matching the windows or your own), swaync's
  panel with its widgets and buttons, and whether clicking a notification brings its app to the front; an existing
  swaync config can be imported. On SwayFX the notifications can be blurred behind.
- **Printers:** the printers of CUPS with their state, ink and toner levels and print queue; set the default, pause and
  resume, rename, share, print a test page, cancel jobs, and remove a printer. Driverless printers on the network or on
  USB are found and added in a click, or by their address. Changes work as a member of CUPS's administrator group or
  through cups-pk-helper; _Advanced…_ hands printers that need a driver to system-config-printer or CUPS's web
  interface.

### Bluetooth

- A connection or pairing that takes long can be canceled from the device's row.
- Turning Bluetooth off during a connection attempt cancels the attempt first, so the switch no longer hangs
  half-changed.

### App and command line

- Resetting a single setting brings back the value of your own config, not sway's default: gaps set in your config no
  longer drop to 0.
- `sway-things doctor` names CUPS and cups-pk-helper in the system details, reports the notification daemon that runs
  and what starts it, and says when nothing starts the XDG autostart entries.

### Packages

- Same distributions as 0.4: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis.
- The new pages use optional tools when installed and say what to install otherwise: grim, slurp, wl-clipboard,
  cliphist, swappy or satty, wf-recorder or wl-screenrec, SwayOSD, dex, mako, swaync or dunst, CUPS with cups-pk-helper
  and Avahi, and system-config-printer.

## 0.4.0 (2026-11-23)

A new Wallpaper page, VPN sign-ins inside the app, and displays that look after themselves: a mirror that comes back by
itself, one question when a projector is plugged in, and workspaces placed while your own kanshi profiles set up the
displays.

### Pages

- **Wallpaper:** a picture or a color for all displays or for each one, with a preview of the displays as they are
  arranged. Pick from your picture folder (the folder is a preference, `~/Pictures` by default) or any image, choose how
  it fits, or make a collection of pictures and folders that take turns at every login, daily or after a while. _Next
  Picture_ and `sway-things wallpaper next` move on at once. The _Default_ tile brings back the wallpaper of your own
  config. When your config starts a wallpaper tool such as swaybg, swww or wpaperd, the page names the line instead of
  fighting it, and `sway-things doctor` reports a `swaybg_command` that draws no wallpaper.

### Displays and Workspaces

- A mirrored display comes back by itself when wl-mirror crashed or its window was closed, and `sway-things hook mirror`
  can be bound to a key to bring it back at once.
- When a display Sway Things has never seen is plugged in, such as the projector at a meeting, a notification asks once
  whether it mirrors or extends the desktop, and the answer is remembered.
- The workspaces are placed on the displays even while your own kanshi profiles set them up: Sway Things follows your
  profiles instead of replacing them.

### Network

- A VPN that needs a password or other secrets to connect asks for them in a dialog of the app, with the fields its VPN
  plugin describes.
- OpenConnect VPNs sign in with openconnect itself, step by step in one dialog, including servers that ask for a
  one-time code and sign-ins in the browser.

### App and command line

- _Reset page…_ brings back the values of your own config at once, instead of sway's defaults until the next reload.
- `sway-things get` shows the value in effect, as the app does, and lists the values of one display under its name.
- The notices of every page look alike.
- Writing a file still works after Sway Things crashed while writing it, and the generated config that lands is exactly
  the one `sway --validate` checked.

### Packages

- Same distributions as 0.3: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis.
- The packages recommend the gdk-pixbuf loader for WebP wallpapers (webp-pixbuf-loader) where the distribution has it;
  the Wallpaper page warns when it is missing.

## 0.3.0 (2026-11-20)

Five new pages for the devices and the look of the desktop: Displays, Workspaces, Sound, Cursor & Tablet and Apps Look &
Feel. And one command installs Sway Things on every supported distribution.

### Pages

- **Displays:** arrange your displays by dragging them, with snapping, and set the resolution, refresh rate, scale and
  rotation of each, or switch one off. Changes apply live, a new mode or a display switched off reverts after 15 seconds
  unless you keep it, and the last display can't be switched off. _Identify_ shows each display's number on it. Every
  combination of displays is remembered on its own as a kanshi profile, without naming or picking profiles, and a
  display can mirror another with wl-mirror.
- **Workspaces:** place the numbered workspaces on your displays by a rule (sway's own, round robin, a block per
  display, all on the built-in one) or by hand on a map of the displays, remembered per combination. A workspace moves
  to the next display when its own is unplugged, and back when it returns. The settings for new workspaces moved here
  from Window Behavior.
- **Sound:** output and input devices, volume and mute, the microphone level with a meter, the volume of each app that
  plays or records, and device profiles (HDMI, Bluetooth headsets). _Advanced…_ opens pwvucontrol or pavucontrol, and a
  preference allows volumes up to 150 %.
- **Cursor & Tablet:** the cursor theme with a preview and its sizes, hiding the cursor while typing or after a while,
  and mapping a drawing tablet or touchscreen to one display, with absolute or relative mode.
- **Apps Look & Feel:** the GTK theme, the icon theme with a few of its icons, the interface, document and monospace
  fonts, dark or light, font rendering and the text size, for GTK apps through GSettings.

### Bluetooth and Network

- Searching for Bluetooth devices and Wi-Fi networks starts with _Search_, or automatically while the page is open, as a
  preference sets.
- The Bluetooth adapter can be renamed and made visible to other devices.
- A placeholder replaces the list while Bluetooth or Wi-Fi is off.

### App

- Every page fits a third of a laptop screen.
- Lines separate the groups of the sidebar, and the search field and the back button.
- Every message of the app and the command line is ready for translation.

### Packages

- One command finds your distribution, adds the repository after checking its signing key, and installs Sway Things:
  `curl -fsSL https://sway-things.org/install | sh`. `--dry-run` shows what it would do, `--uninstall` removes it all
  again.
- Same distributions as 0.2: openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build
  Service; Fedora Rawhide and Debian unstable on a best-effort basis.
- Now links gtk4-layer-shell and libpulse. The Sound page uses the PulseAudio API (pipewire-pulse or PulseAudio); kanshi
  and wl-mirror are optional, for display profiles and mirroring.

## 0.2.1 (2026-11-15)

A packaging fix: the openSUSE Build Service couldn't download the 0.2.0 sources and built no packages. The app is the
same as in 0.2.0.

## 0.2.0 (2026-11-15)

Bluetooth and Wi-Fi join the app: two new pages that talk to BlueZ and NetworkManager directly, and system details for
bug reports in the app and in `sway-things doctor`.

### Pages

- **Bluetooth:** turn the radio on and off, see your devices with their state and battery level, and find new ones while
  the page is open. _Connect_ on a new device pairs, trusts and connects it in one step, with dialogs for comparing or
  typing a code. Devices can be renamed and forgotten, a soft block of the radio is lifted for you, and a computer with
  two adapters gets a choice between them.
- **Network:** Wi-Fi on and off, your known networks (also those out of range) and the other networks nearby with signal
  and security, connecting with a password dialog, hidden networks, and a note with a login button behind a captive
  portal. Wired connections and VPNs (also WireGuard) each get a switch, and the ⋮ menu shows a connection's details or
  forgets it.
- What these pages don't cover opens in the specialist tool: blueman for Bluetooth, nm-connection-editor for Network
  (802.1X networks, VPN settings, IP settings).

### Bug reports

- About & Maintenance lists the system details: the versions of Sway Things, the compositor, GTK, the distribution,
  NetworkManager and the kernel, and whether blueman and nm-connection-editor are installed. _Copy System Details_
  copies them as text.
- `sway-things doctor` starts its report with the same block (also in `--json`), and the bug form now just asks for its
  output.
- About & Maintenance also links the website, the source code and the issue tracker.

### Website

- Sway Things has a home at [sway-things.org](https://sway-things.org), with screenshots of every released page in light
  and dark.

### Packages

- openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build Service; Fedora Rawhide and
  Debian unstable on a best-effort basis.
- Requires sway 1.10 or newer, or SwayFX 0.5 or newer, and GTK 4.18 or newer. The Bluetooth page uses BlueZ, the Network
  page NetworkManager.

## 0.1.0 (2026-11-14)

The first release: a settings app for sway and SwayFX that never edits your hand-written config. It writes sway config
files of its own, which your config includes with one line, and applies every change live.

### Pages

- **Mouse & Touchpad:** pointer speed and acceleration profile, natural scrolling, scroll speed and method, left-handed
  buttons, middle-click emulation; for touchpads also tap to click, tap and drag, drag lock, disable while typing and
  the click method. Settings apply to all devices of a type or to one device, and a device can be turned off.
- **Keyboard:** layouts and variants in a reorderable list, keyboard model, XKB options (such as Caps Lock as Escape),
  key repeat delay and rate, Num Lock and Caps Lock at start, and switching the active layout.
- **Windows:** the colors of focused, unfocused, urgent and tabbed windows, borders, gaps, title bars and font. On
  SwayFX also rounded corners, blur, shadows, dimming of inactive windows and animations.
- **Window Behavior:** focus follows mouse, mouse warping, focus wrapping, workspace layout and orientation, the
  floating modifier, tiling drag, behavior in fullscreen, and Xwayland.

### Safe and transparent

- Sway Things stays read-only and shows the line to add until your config includes its files.
- Risky changes (keyboard layouts, turning off a device) revert after 15 seconds unless you keep them, and the last
  pointer or keyboard can't be turned off.
- Lines of your own config that override a setting are shown with file and line, and open in your editor.
- Every generated file can be viewed before it is written, and every setting can be reset to its default.
- Values can be stored for one machine only, next to the settings you share through your dotfiles.

### App and command line

- A searchable sidebar, keyboard navigation, a narrow mode for half-screen windows, light and dark, and the sway focus
  color as the accent.
- `sway-things get`, `set`, `reset`, `show-generated`, `doctor` and `open`, with man pages and completions for bash, zsh
  and fish.

### Packages

- openSUSE Tumbleweed, Fedora 43 and 44, Debian 13 and Ubuntu 26.04 from the openSUSE Build Service; Fedora Rawhide and
  Debian unstable on a best-effort basis.
- Requires sway 1.10 or newer, or SwayFX 0.5 or newer, and GTK 4.18 or newer.
