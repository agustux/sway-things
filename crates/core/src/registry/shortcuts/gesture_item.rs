// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The items of `shortcuts.gestures`: one gesture line in sway's syntax, as for the keys
//! ([`super::item`]): `bindgesture swipe:3:left workspace next` adds one, `unbindgesture
//! swipe:3:left` removes one of the user's, and `unbindgesture swipe:3:left => bindgesture
//! swipe:3:left workspace prev` changes one of the user's. A line of a mode starts with `mode
//! "<name>"`.

use super::item::CHANGE;
use crate::sway_config::bindings::{
    BindCommand, CommandError, DEFAULT_MODE, GestureError, GestureLine, is_mode_name,
};
use crate::sway_config::line::{split_args, strip_quotes};

/// An item of `shortcuts.gestures`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GestureItem {
    /// One line: a binding of Sway Things, or an unbind of a binding of the user's.
    Line(GestureLine),
    /// A binding of the user's changed: `from` unbinds it, `to` binds what takes its place.
    Change {
        /// The unbind of the user's binding.
        from: GestureLine,
        /// The binding in its place.
        to: GestureLine,
    },
}

impl GestureItem {
    /// The binding it makes, if any.
    pub fn binding(&self) -> Option<&GestureLine> {
        match self {
            Self::Line(line) if !line.unbind => Some(line),
            Self::Line(_) => None,
            Self::Change { to, .. } => Some(to),
        }
    }

    /// The unbind it makes, if any.
    pub fn unbinding(&self) -> Option<&GestureLine> {
        match self {
            Self::Line(line) if line.unbind => Some(line),
            Self::Line(_) => None,
            Self::Change { from, .. } => Some(from),
        }
    }

    /// The text of the item, as [`parse_gesture`] reads it.
    pub fn text(&self) -> String {
        match self {
            Self::Line(line) => gesture_text(line),
            Self::Change { from, to } => {
                format!("{} {CHANGE} {}", gesture_text(from), gesture_text(to))
            }
        }
    }
}

/// Reads an item of `shortcuts.gestures`.
///
/// # Errors
///
/// A [`GestureError`] if it isn't a gesture line Sway Things can write.
pub fn parse_gesture(text: &str) -> Result<GestureItem, GestureError> {
    parse_as(text, false)
}

/// [`parse_gesture`], which also refuses a command sway doesn't know: for what the app and
/// `sway-things set` store.
///
/// # Errors
///
/// Those of [`parse_gesture`], and [`CommandError::UnknownCommand`].
pub fn parse_gesture_strict(text: &str) -> Result<GestureItem, GestureError> {
    parse_as(text, true)
}

fn parse_as(text: &str, strict: bool) -> Result<GestureItem, GestureError> {
    let separator = format!(" {CHANGE} ");
    if let Some((from, to)) = text.split_once(&separator) {
        if let Ok(from) = parse_line(from, strict)
            .map_err(|_| ())
            .and_then(|line| if line.unbind { Ok(line) } else { Err(()) })
        {
            let to = parse_line(to, strict)?;
            if to.unbind {
                return Err(GestureError::NotAGesture);
            }
            return Ok(GestureItem::Change { from, to });
        }
    }
    parse_line(text, strict).map(GestureItem::Line)
}

fn parse_line(text: &str, strict: bool) -> Result<GestureLine, GestureError> {
    if text.contains('\\') {
        return Err(GestureError::Command(CommandError::Backslash));
    }
    if text.chars().any(char::is_control) {
        return Err(GestureError::Command(CommandError::ControlCharacter));
    }
    let words: Vec<String> = split_args(text.as_bytes())
        .iter()
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect();
    let (mode, words) = match words.split_first() {
        Some((first, rest)) if first.eq_ignore_ascii_case("mode") => {
            let Some((name, rest)) = rest.split_first() else {
                return Err(GestureError::NotAGesture);
            };
            let name = String::from_utf8_lossy(&strip_quotes(name.as_bytes())).into_owned();
            if !is_mode_name(&name) {
                return Err(GestureError::ModeName);
            }
            (name, rest)
        }
        _ => (DEFAULT_MODE.to_owned(), words.as_slice()),
    };
    let Some((name, args)) = words.split_first() else {
        return Err(GestureError::NotAGesture);
    };
    let mut line = GestureLine {
        mode,
        ..GestureLine::read(name, args)?
    };
    line.config(false)?;
    if let Some(command) = &line.command {
        let command = if strict {
            BindCommand::checked(command)?
        } else {
            BindCommand::new(command)?
        };
        line.command = Some(command.as_str().to_owned());
    }
    Ok(line)
}

/// The text of a line of an item, as [`parse_gesture`] reads it.
pub fn gesture_text(line: &GestureLine) -> String {
    let mut words = Vec::new();
    if line.mode != DEFAULT_MODE {
        words.push(format!("mode \"{}\"", line.mode));
    }
    words.push(line.verb().to_owned());
    if line.exact {
        words.push("--exact".to_owned());
    }
    if line.no_warn && !line.unbind {
        words.push("--no-warn".to_owned());
    }
    if let Some(device) = &line.input {
        words.push(format!("--input-device={device}"));
    }
    words.push(line.gesture.text());
    if let Some(command) = &line.command {
        words.push(command.clone());
    }
    words.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_are_written_back_as_they_were_read() {
        for text in [
            "bindgesture swipe:3:left workspace next",
            "bindgesture --exact --no-warn --input-device=1267:12345:Touchpad pinch:2:inward kill",
            "mode \"resize\" unbindgesture hold:2",
            "unbindgesture swipe:4:up => bindgesture --no-warn swipe:4:up fullscreen",
        ] {
            assert_eq!(parse_gesture(text).unwrap().text(), text);
        }
        // An unbind has no `--no-warn`, even of a binding that had one.
        let GestureItem::Line(line) = parse_gesture("bindgesture --no-warn hold:3 kill").unwrap()
        else {
            panic!("not a line");
        };
        let unbind = GestureLine {
            unbind: true,
            command: None,
            ..line
        };
        assert_eq!(gesture_text(&unbind), "unbindgesture hold:3");
    }
}
