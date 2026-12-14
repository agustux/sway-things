// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn pairs(data: &[(String, String)]) -> Vec<(&str, &str)> {
    data.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

#[test]
fn an_openconnect_vpn_keeps_its_sign_in_unsaved() {
    let vpn = NewVpn::OpenConnect(OpenConnect {
        name: " Uni ".to_owned(),
        server: " vpn.example.org ".to_owned(),
        protocol: Protocol::GlobalProtect,
    });
    assert_eq!(vpn.check(), Ok(()));
    assert_eq!((vpn.name(), vpn.service()), ("Uni", OPENCONNECT));
    assert_eq!(
        pairs(&vpn.data()),
        [
            ("cookie-flags", "2"),
            ("gateway", "vpn.example.org"),
            ("gateway-flags", "2"),
            ("gwcert-flags", "2"),
            ("protocol", "gp"),
            ("resolve-flags", "2"),
        ]
    );
    let ids: Vec<&str> = Protocol::ALL.iter().map(|p| p.id()).collect();
    assert_eq!(
        ids,
        ["anyconnect", "gp", "pulse", "fortinet", "f5", "nc", "array"]
    );
}

#[test]
fn an_openvpn_connection_has_what_its_authentication_needs() {
    let mut vpn = OpenVpn {
        name: "Office".to_owned(),
        server: "vpn.example.org:1194".to_owned(),
        ca: "/home/ada/ca.crt".to_owned(),
        username: "ada".to_owned(),
        ..OpenVpn::default()
    };
    assert_eq!(vpn.check(), Ok(()));
    assert_eq!(
        pairs(&NewVpn::OpenVpn(vpn.clone()).data()),
        [
            ("ca", "/home/ada/ca.crt"),
            ("connection-type", "password"),
            ("password-flags", "2"),
            ("remote", "vpn.example.org:1194"),
            ("username", "ada"),
        ]
    );
    vpn.authentication = Authentication::Certificates;
    assert_eq!(vpn.check(), Err((Field::Certificate, FieldError::NoFile)));
    vpn.certificate = "/home/ada/ada.crt".to_owned();
    vpn.key = "ada.key".to_owned();
    assert_eq!(vpn.check(), Err((Field::Key, FieldError::RelativeFile)));
    vpn.key = "/home/ada/ada.key".to_owned();
    assert_eq!(vpn.check(), Ok(()));
    assert_eq!(
        pairs(&NewVpn::OpenVpn(vpn.clone()).data()),
        [
            ("ca", "/home/ada/ca.crt"),
            ("cert", "/home/ada/ada.crt"),
            ("cert-pass-flags", "2"),
            ("connection-type", "tls"),
            ("key", "/home/ada/ada.key"),
            ("remote", "vpn.example.org:1194"),
        ]
    );
    vpn.authentication = Authentication::PasswordAndCertificates;
    vpn.username = " ".to_owned();
    assert_eq!(
        vpn.check(),
        Err((Field::Username, FieldError::EmptyUsername))
    );
}

#[test]
fn fields_are_checked() {
    assert_eq!(check_name("  "), Err(FieldError::EmptyName));
    assert_eq!(check_server(""), Err(FieldError::EmptyServer));
    assert_eq!(check_server("vpn example"), Err(FieldError::BadServer));
    assert_eq!(check_server("https://vpn.example.org/staff"), Ok(()));
    assert_eq!(check_file(""), Err(FieldError::NoFile));
    assert_eq!(check_file("/a\nb"), Err(FieldError::RelativeFile));
    // A new VPN checks the fields of its kind.
    let openconnect = OpenConnect {
        name: "Uni".to_owned(),
        server: "vpn example".to_owned(),
        ..OpenConnect::default()
    };
    assert_eq!(
        NewVpn::OpenConnect(openconnect).check(),
        Err((Field::Server, FieldError::BadServer))
    );
    assert_eq!(
        NewVpn::OpenVpn(OpenVpn::default()).check(),
        Err((Field::Name, FieldError::EmptyName))
    );
}

#[test]
fn a_file_tells_which_vpn_it_is_for() {
    let kind = |name: &str, text: &str| match file_kind(name, text) {
        Some(FileKind::WireGuard) => "wireguard",
        Some(FileKind::Plugin(importer)) => importer.kind,
        None => "none",
    };
    assert_eq!(
        kind("wg0.conf", "[Interface]\nPrivateKey = x\n"),
        "wireguard"
    );
    assert_eq!(
        kind(
            "office.conf",
            "# work\nclient\ndev tun\nremote vpn.example.org 1194\n"
        ),
        "openvpn"
    );
    assert_eq!(kind("office.ovpn", ""), "openvpn");
    assert_eq!(kind("cisco.PCF", ""), "vpnc");
    assert_eq!(kind("cisco.txt", "[main]\nHost=vpn.example.org\n"), "vpnc");
    assert_eq!(
        kind("ipsec.conf", "conn office\n  left=%defaultroute\n"),
        "libreswan"
    );
    assert_eq!(kind("notes.txt", "hello\n"), "none");
}
