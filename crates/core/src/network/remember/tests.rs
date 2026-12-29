// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn answer(key: &str, value: &str, chosen: bool) -> (String, String, bool) {
    (key.to_owned(), value.to_owned(), chosen)
}

#[test]
fn each_answer_is_kept_or_forgotten_as_chosen() {
    let keep = choose(
        [
            answer("Username", "ada", true),
            answer("Group", "", true),
            answer("Password", "secret", true),
            answer("Response", "123456", false),
        ],
        &[],
    );
    assert_eq!(
        keep.remember,
        [
            ("Username".to_owned(), "ada".to_owned()),
            ("Password".to_owned(), "secret".to_owned()),
        ]
    );
    assert_eq!(keep.forget, Vec::<String>::new());
    // An answer asked again (the first was refused) counts with its last answer; a remembered
    // one not chosen any more is forgotten, one never remembered isn't.
    let keep = choose(
        [
            answer("Username", "ada", true),
            answer("Password", "wrong", true),
            answer("Password", "pw", false),
            answer("Response", "1", false),
        ],
        &["Password".to_owned()],
    );
    assert_eq!(keep.remember, [("Username".to_owned(), "ada".to_owned())]);
    assert_eq!(keep.forget, ["Password"]);
    assert!(choose([], &[]).is_empty());
    // Something to remember or to forget is a change.
    let forget = Keep {
        remember: Vec::new(),
        forget: vec!["Password".to_owned()],
    };
    assert!(!forget.is_empty());
    let remember = Keep {
        remember: vec![("Username".to_owned(), "ada".to_owned())],
        forget: Vec::new(),
    };
    assert!(!remember.is_empty());
}

#[test]
fn names_and_the_first_password_may_be_remembered() {
    let field = |label: &str, secret: bool| super::super::VpnField {
        key: label.to_owned(),
        label: label.to_owned(),
        value: String::new(),
        secret,
        choices: Vec::new(),
    };
    let mut may_keep = MayKeep::default();
    let asked = [
        field("Username", false),
        field("Password", true),
        field("Password", true),
        field("Group", false),
        field("Response", true),
    ];
    let allowed: Vec<bool> = asked.iter().map(|f| may_keep.allows(f)).collect();
    assert_eq!(allowed, [true, true, true, true, false]);
}

#[test]
fn answers_are_kept_found_and_forgotten() {
    let mut data = map(&[
        ("gateway", "vpn.example.org"),
        ("cookie-flags", "2"),
        ("gwcert-flags", "2"),
    ]);
    let mut secrets = HashMap::new();
    assert!(!is_remembered(&data));
    let keep = Keep {
        remember: vec![
            (form_key("Username"), "ada".to_owned()),
            (form_key("Password"), "pw".to_owned()),
        ],
        forget: Vec::new(),
    };
    apply(&mut data, &mut secrets, &keep);
    assert!(is_remembered(&data));
    assert_eq!(data["form:sway-things:Username-flags"], "0");
    assert_eq!(
        kept_keys(&data),
        ["form:sway-things:Password", "form:sway-things:Username"]
    );
    let mut listed: Vec<(String, String)> = secrets.clone().into_iter().collect();
    listed.sort();
    assert_eq!(
        known_answers(&listed),
        [
            ("Password".to_owned(), "pw".to_owned()),
            ("Username".to_owned(), "ada".to_owned()),
        ]
    );
    // One field forgotten, the other kept.
    let keep = Keep {
        remember: Vec::new(),
        forget: vec![form_key("Password")],
    };
    apply(&mut data, &mut secrets, &keep);
    assert_eq!(kept_keys(&data), ["form:sway-things:Username"]);
    assert!(!secrets.contains_key("form:sway-things:Password"));
    forget(&mut data, &mut secrets);
    assert!(!is_remembered(&data) && secrets.is_empty());
    assert_eq!(data["cookie-flags"], "2");
    assert_eq!(data["gateway"], "vpn.example.org");

    // A plugin's password: kept under its key, then asked every time.
    let mut data = map(&[("remote", "vpn.example.org"), ("password-flags", "1")]);
    let mut secrets = HashMap::new();
    let keep = Keep {
        remember: vec![("password".to_owned(), "pw".to_owned())],
        forget: Vec::new(),
    };
    apply(&mut data, &mut secrets, &keep);
    assert!(is_remembered(&data));
    assert_eq!(secrets["password"], "pw");
    forget(&mut data, &mut secrets);
    assert_eq!(data["password-flags"], "2");
    assert!(!is_remembered(&data) && secrets.is_empty());
}

#[test]
fn forgetting_a_sign_in_leaves_the_other_secrets() {
    let form = format!("{FORM_PREFIX}Password");
    let mut data = map(&[
        (&format!("{form}-flags"), "0"),
        ("password-flags", "0"),
        ("gateway", "vpn.example.org"),
    ]);
    let mut secrets = map(&[
        (&form, "pw"),
        (&format!("{FORM_PREFIX}Username"), "ada"),
        ("password", "pw"),
        ("proxy-password", "other"),
    ]);
    forget(&mut data, &mut secrets);
    assert_eq!(secrets, map(&[("proxy-password", "other")]));
    assert!(!is_remembered(&data));
    assert_eq!(
        data.get("gateway").map(String::as_str),
        Some("vpn.example.org")
    );
}
