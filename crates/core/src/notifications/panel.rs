// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! swaync's panel sliding in and out, for `sway-things hook panel`.
//!
//! swaync hides its panel at once, so only our stylesheet can move it. Sliding in is an animation
//! that runs whenever the panel shows. To slide out, [`close`] switches the animation in a small
//! stylesheet of its own ([`OUT`] in place of [`REST`]), has swaync read it, waits for it and then
//! has swaync hide the panel.
//!
//! swaync closes the panel at once on Escape and on a click beside it. So while the panel slides,
//! it doesn't cover the display (`layer-shell-cover-screen` in [`super::swaync::texts`]), and
//! [`open`] binds both in sway for as long as the panel is open. Each binding takes both away
//! before it runs `hook panel close`, so none is left behind even if the hook that bound them is
//! gone. [`open`] ends once the panel is closed, whoever closed it; nothing stays running.

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_lite::{StreamExt, future};

use super::bus::{Error, Notifications, Server};
use super::files::Files;
use super::{HEADER, starts};
use crate::command::{PanelAction, SwayCmd, Target};
use crate::ipc::types::{Event, EventType, WindowChange, WorkspaceChange};
use crate::ipc::{Client, Events};
use crate::sway_config::bindings::{Line, Modifiers};
use crate::{atomic, best_effort};

/// How long the panel takes to slide in, in milliseconds.
pub const SLIDE_IN: u32 = 250;
/// How long it takes to slide out.
pub const SLIDE_OUT: u32 = 200;
/// What waiting for the slide adds: swaync starts it with the next frame it draws.
const FIRST_FRAME: u32 = 30;

/// The name of the animation in our stylesheet that slides the panel out.
pub const OUT_ANIMATION: &str = "st-panel-out";

/// The stylesheet of the panel's motion while it isn't sliding out: no rules.
pub fn rest() -> String {
    format!("/* {HEADER}\n   While the panel slides out, this holds the animation. */\n")
}

/// The stylesheet of the panel's motion while it slides out. The class twice wins over the rule
/// that slides it in, and over one of the user's.
pub fn out() -> String {
    format!(
        "{}.control-center.control-center {{\n  animation: {OUT_ANIMATION} {SLIDE_OUT}ms ease-in \
         forwards;\n}}\n",
        rest()
    )
}

/// What the panel's hook works with.
#[derive(Debug)]
pub struct Panel<'a> {
    /// The session bus.
    pub bus: &'a Notifications,
    /// The daemon that runs.
    pub server: &'a Server,
    /// The stylesheet of the panel's motion ([`super::files::Files::swaync_motion`]), if swaync
    /// reads our stylesheets and they slide the panel.
    pub motion: Option<PathBuf>,
}

impl<'a> Panel<'a> {
    /// The panel of the daemon `server`, with the files of the user who runs this.
    pub async fn for_user(bus: &'a Notifications, server: &'a Server) -> Self {
        let pid = server.pid;
        let motion = blocking::unblock(move || {
            let files = Files::from_env()?;
            slides(&files, pid).then_some(files.swaync_motion)
        });
        Self {
            bus,
            server,
            motion: motion.await,
        }
    }

    /// Does what `hook panel` was asked for: `action`, or without one the panel opens or closes,
    /// the other way than it is. The bindings while it is open go to the sway of this session;
    /// without one it opens and closes all the same. A screenshot is up to the caller, once the
    /// panel is closed.
    ///
    /// # Errors
    ///
    /// If swaync doesn't answer.
    pub async fn run(&self, action: Option<PanelAction>) -> Result<(), Error> {
        match action {
            Some(
                PanelAction::Close | PanelAction::ScreenshotRegion | PanelAction::ScreenshotDisplay,
            ) => self.close().await,
            Some(PanelAction::Open) => self.open(Client::connect().await.ok()).await,
            None => self.toggle(Client::connect().await.ok()).await,
        }
    }

    /// Opens the panel or closes it, the other way than it is.
    ///
    /// # Errors
    ///
    /// If swaync doesn't answer.
    pub async fn toggle(&self, sway: Option<Client>) -> Result<(), Error> {
        if self.bus.panel_is_open(self.server).await? {
            self.close().await
        } else {
            self.open(sway).await
        }
    }

    /// Opens the panel. One that slides is watched until it is closed: a click beside it, Escape
    /// and a change of the focus in `sway` close it, sliding.
    ///
    /// # Errors
    ///
    /// If swaync doesn't answer.
    pub async fn open(&self, sway: Option<Client>) -> Result<(), Error> {
        if self.bus.panel_is_open(self.server).await? {
            return Ok(());
        }
        let Some(motion) = &self.motion else {
            return self.bus.open_panel(self.server).await;
        };
        // A hook that ended in the middle of a slide left the panel sliding out.
        if self.write(motion, rest()).await {
            self.bus.reload_style(self.server).await?;
        }
        let mut changes = self.bus.changes().await?;
        self.bus.open_panel(self.server).await?;
        let Some(mut sway) = sway else {
            return Ok(());
        };
        for command in bindings() {
            // Without them, the panel still closes with its shortcut.
            best_effort::repeated_later(sway.run(&command).await);
        }
        let events = sway
            .subscribe(&[EventType::Window, EventType::Workspace])
            .await
            .ok();
        let closed = async {
            while changes.next().await.is_some() {
                if !matches!(self.bus.panel_is_open(self.server).await, Ok(true)) {
                    return false;
                }
            }
            false
        };
        let left = async {
            focus_changed(events).await;
            true
        };
        let done = if future::or(closed, left).await {
            self.close().await
        } else {
            Ok(())
        };
        for command in unbindings() {
            // A binding that ran took both away already.
            best_effort::repeated_later(sway.run(&command).await);
        }
        done
    }

    /// Closes the panel, sliding out if it slides.
    ///
    /// # Errors
    ///
    /// If swaync doesn't answer.
    pub async fn close(&self) -> Result<(), Error> {
        if !self.bus.panel_is_open(self.server).await? {
            return Ok(());
        }
        if let Some(motion) = &self.motion
            && self.write(motion, out()).await
        {
            let slid = match self.bus.reload_style(self.server).await {
                Ok(()) => {
                    let wait = Duration::from_millis(u64::from(SLIDE_OUT + FIRST_FRAME));
                    async_io::Timer::after(wait).await;
                    self.bus.close_panel(self.server).await
                }
                Err(error) => Err(error),
            };
            // Also after a failure: the panel must slide in the next time.
            self.write(motion, rest()).await;
            self.bus.reload_style(self.server).await?;
            return slid;
        }
        self.bus.close_panel(self.server).await
    }

    /// Writes `text` to the stylesheet of the motion. `false` if it couldn't be written or says
    /// that already.
    async fn write(&self, motion: &Path, text: String) -> bool {
        let motion = motion.to_owned();
        blocking::unblock(move || {
            std::fs::read_to_string(&motion).is_ok_and(|old| old != text && is_ours(&old))
                && atomic::write(&motion, &text).is_ok()
        })
        .await
    }
}

/// Whether the swaync with the process `pid` slides its panel: it was started with our stylesheet,
/// which slides it.
fn slides(files: &Files, pid: Option<u32>) -> bool {
    pid.and_then(starts::style_arg).as_deref() == Some(files.swaync_style.as_path())
        && std::fs::read_to_string(&files.swaync_theme)
            .is_ok_and(|theme| theme.contains(&format!("@keyframes {OUT_ANIMATION} ")))
}

/// Whether `text` is a stylesheet Sway Things wrote.
fn is_ours(text: &str) -> bool {
    text.starts_with(&format!("/* {HEADER}"))
}

/// Waits until another window or workspace gets the focus; forever without `events`.
async fn focus_changed(events: Option<Events>) {
    if let Some(mut events) = events {
        while let Some(event) = events.next().await {
            match event {
                Ok(Event::Window(event)) if event.change == WindowChange::Focus => return,
                Ok(Event::Workspace(event)) if event.change == WorkspaceChange::Focus => return,
                _ => {}
            }
        }
    }
    future::pending::<()>().await;
}

/// The left mouse button on a window or the desktop, and Escape, as sway's arguments.
const KEYS: [&[&str]; 2] = [&["--whole-window", "--border", "button1"], &["Escape"]];

/// What takes [`bindings`] away.
pub fn unbindings() -> Vec<SwayCmd> {
    KEYS.iter()
        .filter_map(|keys| line("unbindsym", keys, None))
        .collect()
}

/// The bindings while the panel is open. sway handles a click before the window under it, and only
/// one that isn't on a panel or a bar.
pub fn bindings() -> Vec<SwayCmd> {
    let mut steps: Vec<String> = unbindings()
        .iter()
        .filter_map(|command| command.render(Target::Ipc).ok())
        .collect();
    steps.push(format!("exec {}", PanelAction::Close.line()));
    let steps = steps.join("; ");
    KEYS.iter()
        .filter_map(|keys| line("bindsym", keys, Some(&steps)))
        .collect()
}

/// The line `verb keys command`, for a running sway.
fn line(verb: &str, keys: &[&str], command: Option<&str>) -> Option<SwayCmd> {
    let args: Vec<String> = keys
        .iter()
        .copied()
        .chain(command)
        .map(ToOwned::to_owned)
        .collect();
    // No key here is a modifier, so which one `$mod` is doesn't matter.
    let line = Line::read(verb, &args).ok()?;
    line.live_cmd(Modifiers::NONE, command.is_some()).ok()
}

#[cfg(test)]
mod tests {
    use super::{bindings, out, rest, unbindings};
    use crate::command::Target;

    #[test]
    fn a_binding_takes_both_away_before_it_closes_the_panel() {
        let all: Vec<String> = bindings()
            .iter()
            .map(|command| command.render(Target::Ipc).unwrap())
            .collect();
        let steps = "unbindsym --whole-window --border button1; unbindsym Escape; exec \
                     sway-things hook panel close";
        assert_eq!(
            all,
            [
                format!("bindsym --whole-window --border --no-warn button1 \"{steps}\""),
                format!("bindsym --no-warn Escape \"{steps}\"")
            ]
        );
        let gone: Vec<String> = unbindings()
            .iter()
            .map(|command| command.render(Target::Ipc).unwrap())
            .collect();
        assert_eq!(
            gone,
            [
                "unbindsym --whole-window --border button1",
                "unbindsym Escape"
            ]
        );
    }

    #[test]
    fn the_motion_is_ours_and_only_moves_while_the_panel_slides_out() {
        assert!(super::is_ours(&rest()) && super::is_ours(&out()));
        assert!(!rest().contains('{'));
        assert!(out().contains("animation: st-panel-out 200ms"));
    }
}
