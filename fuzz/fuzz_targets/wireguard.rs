// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Feeds the WireGuard `.conf` reader a file, and what it read to the form's checks, the routing
//! line and the interface name, as the Network page does with an imported file.

#![no_main]

use libfuzzer_sys::fuzz_target;
use sway_things_core::network::wireguard::{
    Field, MAX_INTERFACE, Routing, interface_name, parse, public_key, suggested_name,
};

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let name = suggested_name(&text);
    assert!(
        !name.chars().any(char::is_control),
        "a control character in the name"
    );
    assert!(interface_name(&name, &[]).len() <= MAX_INTERFACE);
    let Ok(import) = parse(&text) else {
        return;
    };
    for (index, key) in import.ignored.iter().enumerate() {
        assert!(!key.is_empty(), "an empty key");
        assert!(
            !import.ignored[..index]
                .iter()
                .any(|other| other.eq_ignore_ascii_case(key)),
            "a key listed twice"
        );
    }
    let mut wireguard = import.wireguard;
    // public_key and the checks agree on what a key is.
    "x".clone_into(&mut wireguard.name);
    let key_ok = public_key(&wireguard.private_key).is_ok();
    let key_refused = matches!(wireguard.check(), Err((Field::PrivateKey, _)));
    assert_ne!(
        key_ok, key_refused,
        "the checks and public_key disagree on the key"
    );
    for peer in &wireguard.peers {
        let routing = Routing::of(&peer.allowed_ips);
        assert_ne!(routing.text().english(), "");
    }
});
