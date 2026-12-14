// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn gestures_are_read_as_sway_reads_them() {
    let swipe = Gesture::parse("swipe:3:left").unwrap();
    assert_eq!(swipe, Gesture::new(Kind::Swipe, 3, &[Direction::Left]));
    assert_eq!(swipe.text(), "swipe:3:left");
    // A lone digit is the fingers, anything else the directions; their order doesn't matter.
    assert_eq!(Gesture::parse("hold:4").unwrap().fingers, 4);
    assert_eq!(
        Gesture::parse("pinch:up+inward").unwrap(),
        Gesture::parse("pinch:inward+up").unwrap()
    );
    assert_eq!(
        Gesture::parse("pinch:up+inward").unwrap().text(),
        "pinch:up+inward"
    );
    // `any` adds nothing: `swipe` and `swipe:any` are the same gesture.
    assert_eq!(
        Gesture::parse("swipe:any").unwrap(),
        Gesture::parse("swipe").unwrap()
    );
    assert_eq!(Gesture::parse("swipe").unwrap().text(), "swipe");
    // Every direction has a bit of its own.
    for direction in Direction::ALL {
        let gesture = Gesture::new(Kind::Pinch, 2, &[direction]);
        assert_eq!(gesture.text(), format!("pinch:2:{}", direction.name()));
        assert_ne!(gesture, Gesture::new(Kind::Pinch, 2, &[]));
    }
    // sway doesn't check that a direction fits the type.
    assert!(Gesture::parse("swipe:inward").is_ok());
    assert!(!Direction::Inward.fits(Kind::Swipe));
    assert!(Direction::Up.fits(Kind::Pinch));
    assert!(!Direction::Up.fits(Kind::Hold));

    for (text, error) in [
        ("tap", GestureError::Kind("tap".to_owned())),
        ("swipe:0", GestureError::Direction("0".to_owned())),
        ("swipe:10", GestureError::Direction("10".to_owned())),
        ("swipe:x:left", GestureError::Fingers("x".to_owned())),
        (
            "swipe:3:left:up",
            GestureError::Fingers("swipe:3:left:up".to_owned()),
        ),
        (
            "swipe:3:sideways",
            GestureError::Direction("sideways".to_owned()),
        ),
    ] {
        assert_eq!(Gesture::parse(text), Err(error), "{text}");
    }
}

#[test]
fn gestures_say_what_they_are() {
    let label = |text: &str| Gesture::parse(text).unwrap().label().english();
    assert_eq!(label("swipe:3:left"), "Swipe left with 3 fingers");
    assert_eq!(label("swipe:right"), "Swipe right");
    assert_eq!(label("pinch:2:inward"), "Pinch in with 2 fingers");
    assert_eq!(label("pinch:inward+up"), "Pinch up + in");
    assert_eq!(label("hold:1"), "Hold with 1 finger");
    assert_eq!(label("hold"), "Hold");
}

#[test]
fn lines_are_read_and_written_back() {
    let line = GestureLine::read(
        "bindgesture",
        &args(&[
            "--exact",
            "--input-device=1267:12345:Touchpad",
            "swipe:3:left",
            "workspace",
            "next",
        ]),
    )
    .unwrap();
    assert!(line.exact && !line.unbind);
    assert_eq!(line.input.as_deref(), Some("1267:12345:Touchpad"));
    assert_eq!(line.command.as_deref(), Some("workspace next"));
    assert_eq!(
        line.config(false).unwrap(),
        "bindgesture --exact --input-device=1267:12345:Touchpad swipe:3:left workspace next"
    );
    assert_eq!(
        line.unbinding().config(true).unwrap(),
        "unbindgesture --exact --input-device=1267:12345:Touchpad swipe:3:left"
    );

    // The same binding for sway: the command and --no-warn don't count, --exact and the
    // device do, and `*` is every device.
    let read = |words: &[&str]| GestureLine::read("bindgesture", &args(words)).unwrap();
    assert_eq!(
        read(&["swipe:3:left", "kill"]).identity(),
        read(&["--no-warn", "--input-device=*", "swipe:3:left", "exit"]).identity()
    );
    assert_ne!(
        read(&["swipe:3:left", "kill"]).identity(),
        read(&["--exact", "swipe:3:left", "kill"]).identity()
    );
    assert_ne!(
        read(&["swipe:left", "kill"]).identity(),
        read(&["swipe:3:left", "kill"]).identity()
    );

    let mut moded = GestureLine::bind(Gesture::new(Kind::Pinch, 2, &[Direction::Outward]), "kill");
    moded.mode = "resize".to_owned();
    assert_eq!(
        moded.config(true).unwrap(),
        "mode \"resize\" bindgesture --no-warn pinch:2:outward kill"
    );

    assert_eq!(
        GestureLine::read("bindsym", &args(&["a", "kill"])),
        Err(GestureError::NotAGesture)
    );
    assert_eq!(
        GestureLine::read("bindgesture", &args(&["--exact", "swipe"])),
        Err(GestureError::Missing)
    );
    assert!(GestureLine::read("unbindgesture", &args(&["swipe:3:left"])).is_ok());
    // A device whose name needs quotes isn't written.
    for device in ["Touch pad", "\"Touchpad\"", ""] {
        let mut line = read(&["swipe:3:left", "kill"]);
        line.input = Some(device.to_owned());
        assert_eq!(line.config(false), Err(GestureError::NotPlain), "{device}");
    }
}
