// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Adding a VPN of a NetworkManager plugin: an OpenConnect or OpenVPN connection typed into a
//! form, or a file of a plugin that can import it, handed to `nmcli connection import`.
//!
//! Only what is needed to reach the server is asked; the rest stays in nm-connection-editor.
//! Passwords aren't: they are asked when the VPN connects, and kept only if the user chooses
//! to (see [`Keep`](super::Keep)). A file to import is untrusted: it is only looked at to tell
//! which plugin it is for, and its path goes to nmcli as one argument.

use std::fmt;
use std::path::Path;

use crate::i18n::Text;
use crate::msg;

/// The VPN service of NetworkManager-openvpn.
pub const OPENVPN: &str = "org.freedesktop.NetworkManager.openvpn";
/// The VPN service of NetworkManager-openconnect.
pub const OPENCONNECT: &str = super::openconnect::SERVICE;
/// The flags of a secret asked for every time.
const NOT_SAVED: &str = "2";

/// The protocols NetworkManager-openconnect speaks, as the form offers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Protocol {
    /// Cisco's, which `ocserv` speaks too.
    #[default]
    AnyConnect,
    /// Palo Alto Networks'.
    GlobalProtect,
    /// Pulse Connect Secure, now Ivanti.
    Pulse,
    /// Fortinet.
    Fortinet,
    /// F5 BIG-IP.
    F5,
    /// Juniper Network Connect.
    Juniper,
    /// Array Networks.
    Array,
}

impl Protocol {
    /// Every protocol, in the order the form offers them.
    pub const ALL: [Self; 7] = [
        Self::AnyConnect,
        Self::GlobalProtect,
        Self::Pulse,
        Self::Fortinet,
        Self::F5,
        Self::Juniper,
        Self::Array,
    ];

    /// Its name in the profile, as openconnect's `--protocol` takes it.
    pub fn id(self) -> &'static str {
        match self {
            Self::AnyConnect => "anyconnect",
            Self::GlobalProtect => "gp",
            Self::Pulse => "pulse",
            Self::Fortinet => "fortinet",
            Self::F5 => "f5",
            Self::Juniper => "nc",
            Self::Array => "array",
        }
    }

    /// Its product name, which isn't translated.
    pub fn label(self) -> &'static str {
        match self {
            Self::AnyConnect => "Cisco AnyConnect",
            Self::GlobalProtect => "GlobalProtect",
            Self::Pulse => "Pulse Connect Secure (Ivanti)",
            Self::Fortinet => "Fortinet",
            Self::F5 => "F5",
            Self::Juniper => "Juniper Network Connect",
            Self::Array => "Array Networks",
        }
    }
}

/// An OpenConnect VPN: its server speaks one of the [`Protocol`]s and asks for the rest when it
/// connects.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenConnect {
    /// The connection's name.
    pub name: String,
    /// The server, a host name or a URL.
    pub server: String,
    /// What the server speaks.
    pub protocol: Protocol,
}

/// How an OpenVPN connection proves who the user is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Authentication {
    /// A user name and a password.
    #[default]
    Password,
    /// A certificate and its private key.
    Certificates,
    /// Both.
    PasswordAndCertificates,
}

impl Authentication {
    /// Every kind, in the order the form offers them.
    pub const ALL: [Self; 3] = [
        Self::Password,
        Self::Certificates,
        Self::PasswordAndCertificates,
    ];

    /// Its name in the profile (`connection-type`).
    fn id(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Certificates => "tls",
            Self::PasswordAndCertificates => "password-tls",
        }
    }

    /// What the form calls it.
    pub fn text(self) -> Text {
        match self {
            Self::Password => msg!("Password").into(),
            Self::Certificates => msg!("Certificates").into(),
            Self::PasswordAndCertificates => msg!("Password and certificates").into(),
        }
    }

    /// Whether it needs a user name (and asks for a password when the VPN connects).
    pub fn has_password(self) -> bool {
        matches!(self, Self::Password | Self::PasswordAndCertificates)
    }

    /// Whether it needs a certificate and its private key.
    pub fn has_certificates(self) -> bool {
        matches!(self, Self::Certificates | Self::PasswordAndCertificates)
    }
}

/// An OpenVPN connection, as the form has it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenVpn {
    /// The connection's name.
    pub name: String,
    /// The server: a host, optionally with a port (`vpn.example.org:1194`).
    pub server: String,
    /// The certificate of the authority that signed the server's: an absolute path.
    pub ca: String,
    /// How the user proves who they are.
    pub authentication: Authentication,
    /// The user name, for a password.
    pub username: String,
    /// The user's certificate, an absolute path, for certificates.
    pub certificate: String,
    /// The certificate's private key, an absolute path, for certificates. Its password, if it
    /// has one, is asked when the VPN connects.
    pub key: String,
}

/// What is wrong with a field of a new VPN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldError {
    /// The name is empty.
    EmptyName,
    /// The server is empty.
    EmptyServer,
    /// The server has a space or a control character.
    BadServer,
    /// A file is missing.
    NoFile,
    /// A file isn't given by an absolute path.
    RelativeFile,
    /// The user name is empty.
    EmptyUsername,
}

impl FieldError {
    /// What is wrong, to show at the field.
    pub fn text(&self) -> Text {
        match self {
            Self::EmptyName => msg!("The name is empty").into(),
            Self::EmptyServer => msg!("The server is empty").into(),
            Self::BadServer => msg!("A server has no spaces, like vpn.example.org").into(),
            Self::NoFile => msg!("Choose a file").into(),
            Self::RelativeFile => msg!("Choose the file again").into(),
            Self::EmptyUsername => msg!("The user name is empty").into(),
        }
    }
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text().english())
    }
}

impl std::error::Error for FieldError {}

/// A field of a new VPN, to say where an error is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The name.
    Name,
    /// The server.
    Server,
    /// The CA certificate.
    Ca,
    /// The user name.
    Username,
    /// The user's certificate.
    Certificate,
    /// The private key.
    Key,
}

/// Checks a connection's name.
///
/// # Errors
///
/// [`FieldError::EmptyName`].
pub fn check_name(name: &str) -> Result<(), FieldError> {
    if name.trim().is_empty() {
        return Err(FieldError::EmptyName);
    }
    Ok(())
}

/// Checks a server: a host, a URL or `host:port`, without spaces.
///
/// # Errors
///
/// [`FieldError::EmptyServer`] or [`FieldError::BadServer`].
pub fn check_server(server: &str) -> Result<(), FieldError> {
    let server = server.trim();
    if server.is_empty() {
        return Err(FieldError::EmptyServer);
    }
    if server.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(FieldError::BadServer);
    }
    Ok(())
}

/// Checks a file the VPN needs: given by an absolute path.
///
/// # Errors
///
/// [`FieldError::NoFile`] or [`FieldError::RelativeFile`].
pub fn check_file(path: &str) -> Result<(), FieldError> {
    if path.is_empty() {
        return Err(FieldError::NoFile);
    }
    if !Path::new(path).is_absolute() || path.chars().any(char::is_control) {
        return Err(FieldError::RelativeFile);
    }
    Ok(())
}

impl OpenConnect {
    /// Checks every field, as [`NetworkManager::add_vpn`](super::NetworkManager::add_vpn) does.
    ///
    /// # Errors
    ///
    /// The first field that is wrong, with why.
    pub fn check(&self) -> Result<(), (Field, FieldError)> {
        check_name(&self.name).map_err(|e| (Field::Name, e))?;
        check_server(&self.server).map_err(|e| (Field::Server, e))
    }

    /// The `vpn` setting's data. The secrets of the sign-in aren't saved (flags 2), as the
    /// plugin's editor writes them: NetworkManager drops secrets from an agent for keys it
    /// takes to be stored.
    fn data(&self) -> Vec<(String, String)> {
        let mut data = vec![
            ("gateway".to_owned(), self.server.trim().to_owned()),
            ("protocol".to_owned(), self.protocol.id().to_owned()),
        ];
        data.extend(
            super::openconnect::SECRETS
                .iter()
                .map(|secret| (format!("{secret}-flags"), NOT_SAVED.to_owned())),
        );
        data
    }
}

impl OpenVpn {
    /// Checks every field, as [`NetworkManager::add_vpn`](super::NetworkManager::add_vpn) does;
    /// those the authentication doesn't use aren't checked.
    ///
    /// # Errors
    ///
    /// The first field that is wrong, with why.
    pub fn check(&self) -> Result<(), (Field, FieldError)> {
        check_name(&self.name).map_err(|e| (Field::Name, e))?;
        check_server(&self.server).map_err(|e| (Field::Server, e))?;
        check_file(&self.ca).map_err(|e| (Field::Ca, e))?;
        if self.authentication.has_password() && self.username.trim().is_empty() {
            return Err((Field::Username, FieldError::EmptyUsername));
        }
        if self.authentication.has_certificates() {
            check_file(&self.certificate).map_err(|e| (Field::Certificate, e))?;
            check_file(&self.key).map_err(|e| (Field::Key, e))?;
        }
        Ok(())
    }

    /// The `vpn` setting's data. The password and the key's password are asked when the VPN
    /// connects (flags 2).
    fn data(&self) -> Vec<(String, String)> {
        let auth = self.authentication;
        let mut data = vec![
            ("remote".to_owned(), self.server.trim().to_owned()),
            ("connection-type".to_owned(), auth.id().to_owned()),
            ("ca".to_owned(), self.ca.clone()),
        ];
        if auth.has_password() {
            data.push(("username".to_owned(), self.username.trim().to_owned()));
            data.push(("password-flags".to_owned(), NOT_SAVED.to_owned()));
        }
        if auth.has_certificates() {
            data.push(("cert".to_owned(), self.certificate.clone()));
            data.push(("key".to_owned(), self.key.clone()));
            data.push(("cert-pass-flags".to_owned(), NOT_SAVED.to_owned()));
        }
        data
    }
}

/// A new VPN of a plugin, as [`NetworkManager::add_vpn`](super::NetworkManager::add_vpn) takes
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewVpn {
    /// An OpenConnect VPN.
    OpenConnect(OpenConnect),
    /// An OpenVPN connection.
    OpenVpn(OpenVpn),
}

impl NewVpn {
    /// Its name.
    pub fn name(&self) -> &str {
        match self {
            Self::OpenConnect(vpn) => vpn.name.trim(),
            Self::OpenVpn(vpn) => vpn.name.trim(),
        }
    }

    /// The plugin's VPN service.
    pub fn service(&self) -> &'static str {
        match self {
            Self::OpenConnect(_) => OPENCONNECT,
            Self::OpenVpn(_) => OPENVPN,
        }
    }

    /// Checks every field.
    ///
    /// # Errors
    ///
    /// The first field that is wrong, with why.
    pub fn check(&self) -> Result<(), (Field, FieldError)> {
        match self {
            Self::OpenConnect(vpn) => vpn.check(),
            Self::OpenVpn(vpn) => vpn.check(),
        }
    }

    /// The `vpn` setting's data, sorted by key.
    pub(super) fn data(&self) -> Vec<(String, String)> {
        let mut data = match self {
            Self::OpenConnect(vpn) => vpn.data(),
            Self::OpenVpn(vpn) => vpn.data(),
        };
        data.sort();
        data
    }
}

/// A plugin that can import files, as `nmcli connection import` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Importer {
    /// The VPN type nmcli takes (`openvpn`).
    pub kind: &'static str,
    /// Its VPN service.
    pub service: &'static str,
    /// Its product name, which isn't translated.
    pub label: &'static str,
}

/// The plugins whose files the page can import, by what their files look like.
pub const IMPORTERS: [Importer; 3] = [
    Importer {
        kind: "openvpn",
        service: OPENVPN,
        label: "OpenVPN",
    },
    Importer {
        kind: "vpnc",
        service: "org.freedesktop.NetworkManager.vpnc",
        label: "Cisco VPN (vpnc)",
    },
    Importer {
        kind: "libreswan",
        service: "org.freedesktop.NetworkManager.libreswan",
        label: "IPsec (Libreswan)",
    },
];

/// What a VPN file is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A WireGuard `.conf` file, which the WireGuard form reads.
    WireGuard,
    /// A file a plugin imports.
    Plugin(Importer),
}

/// What the file named `file_name` with the `text` is for, if it is a VPN file the page knows:
/// a WireGuard file has an `[Interface]` section, a vpnc profile ends in `.pcf` or has a
/// `[main]` section, an OpenVPN file ends in `.ovpn` or has OpenVPN's directives, a Libreswan
/// file has a `conn` section.
pub fn file_kind(file_name: &str, text: &str) -> Option<FileKind> {
    let extension = Path::new(file_name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase());
    let lines = || {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with(['#', ';']))
    };
    let first_word = |line: &str| {
        line.split_whitespace()
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    let importer = |kind: &str| IMPORTERS.into_iter().find(|i| i.kind == kind);
    if lines().any(|line| line.eq_ignore_ascii_case("[interface]")) {
        return Some(FileKind::WireGuard);
    }
    if extension.as_deref() == Some("pcf")
        || lines().any(|line| line.eq_ignore_ascii_case("[main]"))
    {
        return importer("vpnc").map(FileKind::Plugin);
    }
    let openvpn = ["client", "remote", "dev", "proto", "<ca>", "auth-user-pass"];
    if extension.as_deref() == Some("ovpn")
        || lines().any(|line| openvpn.contains(&first_word(line).to_ascii_lowercase().as_str()))
    {
        return importer("openvpn").map(FileKind::Plugin);
    }
    if lines().any(|line| first_word(line) == "conn") {
        return importer("libreswan").map(FileKind::Plugin);
    }
    None
}

/// Where nmcli is looked for, in this order.
const NMCLI_DIRS: [&str; 3] = ["/usr/bin", "/bin", "/usr/local/bin"];
/// The most of nmcli's output that is read.
const MAX_OUTPUT: u64 = 64 * 1024;

/// Where nmcli is installed, if it is.
pub(super) fn find_nmcli() -> Option<std::path::PathBuf> {
    NMCLI_DIRS
        .iter()
        .map(|dir| Path::new(dir).join("nmcli"))
        .find(|path| super::vpn::is_executable(path))
}

/// Runs `program` (nmcli) to import the file at `path` with `importer`.
///
/// # Errors
///
/// [`Error::Failed`](super::Error::Failed) if nmcli can't be run, or with its message if it
/// fails.
pub(super) async fn import(
    program: &Path,
    importer: Importer,
    path: &Path,
) -> Result<(), super::Error> {
    use futures_lite::io::AsyncReadExt;

    let failed = || super::Error::Failed(msg!("nmcli couldn't be run").into());
    let mut child = async_process::Command::new(program)
        .args(["connection", "import", "type", importer.kind, "file"])
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| failed())?;
    let mut message = String::new();
    if let Some(stderr) = child.stderr.take() {
        // A message that isn't text is no message.
        let (Ok(_) | Err(_)) = stderr.take(MAX_OUTPUT).read_to_string(&mut message).await;
    }
    let status = child.status().await.map_err(|_| failed())?;
    if status.success() {
        return Ok(());
    }
    let message = super::clean(message.trim().trim_start_matches("Error:").trim());
    if message.is_empty() {
        return Err(super::Error::Failed(
            msg!("nmcli couldn't import the file").into(),
        ));
    }
    Err(super::Error::Failed(Text::data(message)))
}

#[cfg(test)]
mod tests;
