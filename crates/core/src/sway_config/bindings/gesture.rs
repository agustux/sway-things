// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! One `bindgesture` or `unbindgesture` line, as sway reads it (`sway/commands/gesture.c`,
//! `common/gesture.c`), and how it is written back.
//!
//! A gesture is a type (`hold`, `pinch`, `swipe`), a number of fingers (any if left out) and
//! directions joined with `+` (any if left out): `swipe:3:left`, `pinch:inward+up`, `hold:4`.
//! sway doesn't check that a direction fits the type; [`Direction::fits`] says which do.

use std::fmt;

use super::command::{BindCommand, CommandError};
use super::line::{DEFAULT_MODE, is_mode_name};
use crate::command::SwayCmd;
use crate::i18n::Text;
use crate::sway_config::line::strip_quotes;
use crate::{msg, msg_plural};

/// The type of a gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// Fingers resting on the touchpad.
    Hold,
    /// Fingers moving together or apart, or turning.
    Pinch,
    /// Fingers moving in one direction.
    Swipe,
}

impl Kind {
    /// Every type, in the order the page offers them.
    pub const ALL: [Self; 3] = [Self::Swipe, Self::Pinch, Self::Hold];

    /// sway's name of it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Hold => "hold",
            Self::Pinch => "pinch",
            Self::Swipe => "swipe",
        }
    }

    /// The type named `name`.
    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The numbers of fingers sway's manual gives for it; two-finger swipes are scrolling.
    pub fn fingers(self) -> std::ops::RangeInclusive<u8> {
        match self {
            Self::Hold => 1..=5,
            Self::Pinch => 2..=5,
            Self::Swipe => 3..=5,
        }
    }

    /// What it is called, to show.
    pub fn text(self) -> Text {
        match self {
            Self::Hold => msg!("Hold").into(),
            Self::Pinch => msg!("Pinch").into(),
            Self::Swipe => msg!("Swipe").into(),
        }
    }
}

/// A direction of a gesture, as sway's bits (`enum gesture_direction`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
    /// Fingers moving together.
    Inward,
    /// Fingers moving apart.
    Outward,
    /// Turning clockwise.
    Clockwise,
    /// Turning counterclockwise.
    Counterclockwise,
}

impl Direction {
    /// Every direction, in sway's order.
    pub const ALL: [Self; 8] = [
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::Inward,
        Self::Outward,
        Self::Clockwise,
        Self::Counterclockwise,
    ];

    /// sway's name of it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::Inward => "inward",
            Self::Outward => "outward",
            Self::Clockwise => "clockwise",
            Self::Counterclockwise => "counterclockwise",
        }
    }

    /// Its bit.
    fn bit(self) -> u8 {
        match self {
            Self::Up => 1,
            Self::Down => 1 << 1,
            Self::Left => 1 << 2,
            Self::Right => 1 << 3,
            Self::Inward => 1 << 4,
            Self::Outward => 1 << 5,
            Self::Clockwise => 1 << 6,
            Self::Counterclockwise => 1 << 7,
        }
    }

    /// Whether a gesture of `kind` can go this way: a swipe up, down, left or right, a pinch
    /// also in, out and turning, a hold nowhere.
    pub fn fits(self, kind: Kind) -> bool {
        match kind {
            Kind::Hold => false,
            Kind::Swipe => matches!(self, Self::Up | Self::Down | Self::Left | Self::Right),
            Kind::Pinch => true,
        }
    }

    /// The way it goes, to show after the type (_Swipe left_, _Pinch in_).
    pub fn text(self) -> Text {
        match self {
            Self::Up => msg!("up").into(),
            Self::Down => msg!("down").into(),
            Self::Left => msg!("left").into(),
            Self::Right => msg!("right").into(),
            Self::Inward => msg!("in").into(),
            Self::Outward => msg!("out").into(),
            Self::Clockwise => msg!("clockwise").into(),
            Self::Counterclockwise => msg!("counterclockwise").into(),
        }
    }
}

/// A gesture as sway compares them: the type, the fingers (0 for any number) and the
/// directions (none for any).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Gesture {
    /// The type.
    pub kind: Kind,
    /// The number of fingers, 0 for any.
    pub fingers: u8,
    /// The directions, sway's bits; 0 for any.
    directions: u8,
}

/// Why a gesture or a gesture line can't be read, or can't be written by Sway Things.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GestureError {
    /// It isn't `bindgesture` or `unbindgesture`.
    NotAGesture,
    /// The gesture is missing, or the command of a binding.
    Missing,
    /// Not `hold`, `pinch` or `swipe`.
    Kind(String),
    /// More than three parts, or fingers that aren't a digit from 1 to 9.
    Fingers(String),
    /// A word that isn't a direction.
    Direction(String),
    /// A device that can't be written without quotes.
    NotPlain,
    /// The command can't be written back exactly.
    Command(CommandError),
    /// The name of the binding mode can't be written.
    ModeName,
    /// A binding of a mode whose command has a `,` or `;` outside quotes can't be sent over
    /// IPC: it takes effect at the next reload of sway.
    NotLive,
}

/// What is wrong with a gesture line, without the details: for
/// [`ValueError`](crate::registry::ValueError), which is `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GestureErrorKind {
    /// See [`GestureError::NotAGesture`].
    NotAGesture,
    /// See [`GestureError::Missing`].
    Missing,
    /// The gesture can't be read.
    Gesture,
    /// See [`GestureError::NotPlain`].
    NotPlain,
    /// The command can't be written back exactly.
    Command,
    /// See [`GestureError::ModeName`].
    ModeName,
}

impl GestureErrorKind {
    /// What is wrong, to show.
    pub fn text(self) -> Text {
        match self {
            Self::NotAGesture => GestureError::NotAGesture.text(),
            Self::Missing => GestureError::Missing.text(),
            Self::Gesture => msg!("the gesture can't be read, like swipe:3:left").into(),
            Self::NotPlain => GestureError::NotPlain.text(),
            Self::ModeName => GestureError::ModeName.text(),
            Self::Command => msg!(
                "the command can't be empty, end with a brace or contain a backslash or line break"
            )
            .into(),
        }
    }
}

impl GestureError {
    /// What is wrong, without the details.
    pub fn kind(&self) -> GestureErrorKind {
        match self {
            Self::NotAGesture => GestureErrorKind::NotAGesture,
            Self::Missing => GestureErrorKind::Missing,
            Self::Kind(_) | Self::Fingers(_) | Self::Direction(_) => GestureErrorKind::Gesture,
            Self::NotPlain => GestureErrorKind::NotPlain,
            Self::Command(_) | Self::NotLive => GestureErrorKind::Command,
            Self::ModeName => GestureErrorKind::ModeName,
        }
    }

    /// What is wrong, to show.
    pub fn text(&self) -> Text {
        match self {
            Self::NotAGesture => msg!("must start with bindgesture or unbindgesture").into(),
            Self::Missing => msg!("the gesture or the command is missing").into(),
            Self::Kind(word) => {
                Text::new(msg!("“{word}” isn't hold, pinch or swipe")).arg("word", word)
            }
            Self::Fingers(word) => {
                Text::new(msg!("“{word}” isn't a number of fingers from 1 to 9")).arg("word", word)
            }
            Self::Direction(word) => {
                Text::new(msg!("“{word}” isn't a direction")).arg("word", word)
            }
            Self::NotPlain => {
                msg!("devices can only have letters, digits and _ : . -").into()
            }
            Self::Command(error) => error.text(),
            Self::ModeName => msg!(
                "a mode's name can't be empty, start with -- or contain a quote, backslash, $ or line break"
            )
            .into(),
            Self::NotLive => msg!(
                "a binding of a mode whose command has a comma or semicolon outside quotes takes effect after a reload of sway"
            )
            .into(),
        }
    }
}

impl fmt::Display for GestureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text().english())
    }
}

impl std::error::Error for GestureError {}

impl From<CommandError> for GestureError {
    fn from(error: CommandError) -> Self {
        Self::Command(error)
    }
}

impl Gesture {
    /// A gesture of `kind` with `fingers` (0 for any) in the `directions` (none for any).
    pub fn new(kind: Kind, fingers: u8, directions: &[Direction]) -> Self {
        Self {
            kind,
            fingers,
            directions: directions.iter().fold(0, |bits, d| bits | d.bit()),
        }
    }

    /// Reads `text` as sway's `gesture_parse` does: the type, then fingers if the second of
    /// three parts (or a lone digit as the second of two), then the directions.
    ///
    /// # Errors
    ///
    /// The [`GestureError`] sway reports too.
    pub fn parse(text: &str) -> Result<Self, GestureError> {
        let parts: Vec<&str> = text.split(':').collect();
        if parts.len() > 3 {
            return Err(GestureError::Fingers(text.to_owned()));
        }
        let kind =
            Kind::from_name(parts[0]).ok_or_else(|| GestureError::Kind(parts[0].to_owned()))?;
        let mut rest = &parts[1..];
        let mut fingers = 0;
        if let Some(next) = rest.first() {
            match next.as_bytes() {
                [digit @ b'1'..=b'9'] => {
                    fingers = digit - b'0';
                    rest = &rest[1..];
                }
                _ if rest.len() == 2 => return Err(GestureError::Fingers((*next).to_owned())),
                _ => {}
            }
        }
        let mut directions = 0;
        if let Some(words) = rest.first() {
            for word in words.split('+') {
                if word == "any" {
                    continue;
                }
                let direction = Direction::ALL
                    .into_iter()
                    .find(|d| d.name() == word)
                    .ok_or_else(|| GestureError::Direction(word.to_owned()))?;
                directions |= direction.bit();
            }
        }
        Ok(Self {
            kind,
            fingers,
            directions,
        })
    }

    /// The directions, in sway's order.
    pub fn directions(&self) -> Vec<Direction> {
        Direction::ALL
            .into_iter()
            .filter(|d| self.directions & d.bit() != 0)
            .collect()
    }

    /// As written in a config line: `swipe:3:left`, `pinch:inward+up`, `hold`.
    pub fn text(&self) -> String {
        let mut text = self.kind.name().to_owned();
        if self.fingers > 0 {
            text.push(':');
            text.push_str(&self.fingers.to_string());
        }
        let directions = self.directions();
        if !directions.is_empty() {
            text.push(':');
            let names: Vec<&str> = directions.iter().map(|d| d.name()).collect();
            text.push_str(&names.join("+"));
        }
        text
    }

    /// What it is, as people say it: _Swipe left with 3 fingers_, _Pinch in_, _Hold with 4
    /// fingers_.
    pub fn label(&self) -> Text {
        let directions = self.directions();
        let what = if directions.is_empty() {
            self.kind.text()
        } else {
            // TRANSLATORS: A gesture and where it goes: "Swipe left", "Pinch in".
            Text::new(msg!("{gesture} {direction}"))
                .text("gesture", self.kind.text())
                .text(
                    "direction",
                    Text::join(directions.iter().map(|d| d.text()), " + "),
                )
        };
        if self.fingers == 0 {
            return what;
        }
        let fingers = usize::from(self.fingers);
        // TRANSLATORS: A gesture and its number of fingers: "Swipe left with 3 fingers".
        Text::new(msg!("{gesture} with {fingers}"))
            .text("gesture", what)
            .text(
                "fingers",
                Text::count(msg_plural!("{count} finger", "{count} fingers"), fingers)
                    .arg("count", fingers),
            )
    }
}

/// A gesture binding line: what to bind or unbind, and for a binding the command.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GestureLine {
    /// The binding mode, [`DEFAULT_MODE`] outside `mode` blocks.
    pub mode: String,
    /// `unbindgesture`.
    pub unbind: bool,
    /// `--exact`: only when the directions are exactly these.
    pub exact: bool,
    /// `--no-warn`: no warning when it replaces a binding of the same gesture.
    pub no_warn: bool,
    /// `--input-device=<identifier>`; `None` for every device.
    pub input: Option<String>,
    /// The gesture.
    pub gesture: Gesture,
    /// What runs; `None` for an unbind.
    pub command: Option<String>,
}

/// What makes two gesture bindings the same for sway (`binding_gesture_equal`): a later one
/// replaces an earlier one, an unbind removes it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GestureIdentity {
    /// The binding mode.
    pub mode: String,
    /// The input device, `*` for every one.
    pub input: String,
    /// The gesture.
    pub gesture: Gesture,
    /// `--exact`.
    pub exact: bool,
}

impl GestureLine {
    /// A binding of `gesture` to `command` in the default mode, for every device.
    pub fn bind(gesture: Gesture, command: &str) -> Self {
        Self {
            mode: DEFAULT_MODE.to_owned(),
            unbind: false,
            exact: false,
            no_warn: false,
            input: None,
            gesture,
            command: Some(command.to_owned()),
        }
    }

    /// Reads the command `name` (any case) with the arguments `args` as sway's handler gets
    /// them. The line binds in the default mode; set [`GestureLine::mode`] for one in a `mode`
    /// block.
    ///
    /// # Errors
    ///
    /// [`GestureError::NotAGesture`] for another command, otherwise what sway rejects too.
    pub fn read(name: &str, args: &[String]) -> Result<Self, GestureError> {
        let unbind = match name.to_ascii_lowercase().as_str() {
            "bindgesture" => false,
            "unbindgesture" => true,
            _ => return Err(GestureError::NotAGesture),
        };
        let mut exact = false;
        let mut no_warn = false;
        let mut input = None;
        let mut rest = args;
        while let Some((word, after)) = rest.split_first() {
            if word == "--exact" {
                exact = true;
            } else if word == "--no-warn" {
                no_warn = true;
            } else if let Some(device) = word.strip_prefix("--input-device=") {
                let device = strip_quotes(device.as_bytes());
                input = Some(String::from_utf8_lossy(&device).into_owned());
            } else {
                break;
            }
            rest = after;
        }
        let Some((gesture, command)) = rest.split_first() else {
            return Err(GestureError::Missing);
        };
        if !unbind && command.is_empty() {
            return Err(GestureError::Missing);
        }
        Ok(Self {
            mode: DEFAULT_MODE.to_owned(),
            unbind,
            exact,
            no_warn,
            input: input.filter(|device| device != "*"),
            gesture: Gesture::parse(gesture)?,
            command: (!unbind).then(|| command.join(" ")),
        })
    }

    /// The command name: `bindgesture` or `unbindgesture`.
    pub fn verb(&self) -> &'static str {
        if self.unbind {
            "unbindgesture"
        } else {
            "bindgesture"
        }
    }

    /// What makes it the same binding as another, its mode included.
    pub fn identity(&self) -> GestureIdentity {
        GestureIdentity {
            mode: self.mode.clone(),
            input: self.input.clone().unwrap_or_else(|| "*".to_owned()),
            gesture: self.gesture,
            exact: self.exact,
        }
    }

    /// The unbind of this binding: the options that make it the same binding.
    #[must_use]
    pub fn unbinding(&self) -> Self {
        Self {
            unbind: true,
            no_warn: false,
            command: None,
            ..self.clone()
        }
    }

    /// The words before the command: the mode, the verb, the options and the gesture.
    fn head(&self, no_warn: bool) -> Result<Vec<String>, GestureError> {
        let mut words = Vec::new();
        if self.mode != DEFAULT_MODE {
            if !is_mode_name(&self.mode) {
                return Err(GestureError::ModeName);
            }
            words.push("mode".to_owned());
            words.push(format!("\"{}\"", self.mode));
        }
        words.push(self.verb().to_owned());
        if self.exact {
            words.push("--exact".to_owned());
        }
        if (self.no_warn || no_warn) && !self.unbind {
            words.push("--no-warn".to_owned());
        }
        if let Some(device) = &self.input {
            if !is_device(device) {
                return Err(GestureError::NotPlain);
            }
            words.push(format!("--input-device={device}"));
        }
        words.push(self.gesture.text());
        Ok(words)
    }

    /// The line for a generated config file; `no_warn` adds `--no-warn` to a binding.
    ///
    /// # Errors
    ///
    /// [`GestureError::NotPlain`] for a device that needs quotes, [`GestureError::Command`]
    /// for a command that can't be written back exactly.
    pub fn config(&self, no_warn: bool) -> Result<String, GestureError> {
        let mut words = self.head(no_warn)?;
        if let Some(command) = &self.command {
            words.push(BindCommand::new(command)?.config_text());
        }
        Ok(words.join(" "))
    }

    /// The IPC message that makes the same change in a running sway, like a key binding's
    /// ([`super::Line::ipc`]); `None` for a binding of a mode whose command has a `,` or `;`
    /// outside quotes, which takes effect at the next reload.
    ///
    /// # Errors
    ///
    /// Like [`GestureLine::config`].
    pub fn ipc(&self, no_warn: bool) -> Result<Option<String>, GestureError> {
        let mut words = self.head(no_warn)?;
        if let Some(command) = &self.command {
            let command = BindCommand::new(command)?;
            if self.mode == DEFAULT_MODE {
                words.push(command.ipc_text());
            } else if command.splits_unquoted() {
                return Ok(None);
            } else {
                words.push(command.config_text());
            }
        }
        Ok(Some(words.join(" ")))
    }

    /// The line as a command for a config file and, where it can, a running sway.
    ///
    /// # Errors
    ///
    /// Like [`GestureLine::config`].
    pub fn sway_cmd(&self, no_warn: bool) -> Result<SwayCmd, GestureError> {
        Ok(SwayCmd::rendered_binding(
            self.config(no_warn)?,
            self.ipc(no_warn)?,
        ))
    }
}

/// Whether `device` can follow `--input-device=` without quotes.
fn is_device(device: &str) -> bool {
    !device.is_empty()
        && device
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':' | b'.' | b'-'))
}

#[cfg(test)]
mod tests;
