// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Adding a VPN on the Network page: the choice of its type, and the WireGuard form, empty or
//! filled from an imported `.conf` file.
//!
//! What an imported file holds is untrusted: it only goes into entries and label text, which GTK
//! shows as plain text, and from there, checked, to NetworkManager.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};
use sway_things_core::network::NetworkManager;
use sway_things_core::network::wireguard::{
    self, ALL_TRAFFIC, FieldError, Import, Peer, Routing, WireGuard,
};

use super::dialogs::Dialog;
use crate::i18n::{msg, tr, trf};
use crate::style;
use crate::widgets::message;

/// The largest `.conf` file read: real ones are a few hundred bytes.
const MAX_FILE: u64 = 1024 * 1024;

/// The kinds of VPN the page can add.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A WireGuard connection, typed in.
    WireGuard,
    /// A WireGuard connection from a `.conf` file.
    ImportWireGuard,
}

/// Asks which kind of VPN to add; `done` gets it, or `None`.
pub fn choose_kind(
    parent: Option<&gtk::Window>,
    done: impl FnOnce(Option<Kind>) + 'static,
) -> Dialog<Kind> {
    let (dialog, content) = Dialog::new(parent, tr(msg!("Add VPN")), done);
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let kinds = [
        (
            Kind::WireGuard,
            tr(msg!("WireGuard")),
            tr(msg!("Fill in the keys and addresses")),
        ),
        (
            Kind::ImportWireGuard,
            tr(msg!("Import WireGuard File…")),
            tr(msg!("A .conf file from whoever runs the server")),
        ),
    ];
    for (_, title, subtitle) in kinds {
        let title = gtk::Label::new(Some(title));
        title.set_xalign(0.0);
        let subtitle = gtk::Label::new(Some(subtitle));
        subtitle.set_xalign(0.0);
        subtitle.add_css_class(style::DIM);
        let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
        text.set_hexpand(true);
        text.append(&title);
        text.append(&subtitle);
        let arrow = gtk::Image::from_icon_name("go-next-symbolic");
        arrow.set_accessible_role(gtk::AccessibleRole::Presentation);
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        line.set_margin_top(10);
        line.set_margin_bottom(10);
        line.set_margin_start(12);
        line.set_margin_end(12);
        line.append(&text);
        line.append(&arrow);
        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&line));
        row.update_property(&[gtk::accessible::Property::Label(&title.text())]);
        list.append(&row);
    }
    let answer = dialog.clone();
    list.connect_row_activated(move |_, row| {
        let kind = usize::try_from(row.index())
            .ok()
            .and_then(|index| kinds.get(index))
            .map(|(kind, _, _)| *kind);
        answer.finish(kind);
    });
    content.append(&list);
    dialog.buttons(&content, None);
    dialog.window().present();
    if let Some(first) = list.row_at_index(0) {
        first.grab_focus();
    }
    dialog
}

/// Asks for a `.conf` file; `done` gets its path.
pub fn choose_file(parent: Option<&gtk::Window>, done: impl FnOnce(PathBuf) + 'static) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(tr(msg!("WireGuard files"))));
    filter.add_suffix("conf");
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    let chooser = gtk::FileDialog::builder()
        .title(tr(msg!("Import WireGuard File")))
        .modal(true)
        .filters(&filters)
        .accept_label(tr(msg!("Import")))
        .build();
    chooser.open(parent, gio::Cancellable::NONE, move |result| {
        if let Some(path) = result.ok().and_then(|file| file.path()) {
            done(path);
        }
    });
}

/// Reads the WireGuard file at `path` off the main loop: what it holds with the suggested name,
/// or the message why it can't be used.
pub async fn read_file(path: PathBuf) -> Result<Import, String> {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let read = gio::spawn_blocking(move || read_text(&path))
        .await
        .unwrap_or_else(|_| Err(tr(msg!("The file couldn't be read")).to_owned()))?;
    let mut import = wireguard::parse(&read).map_err(|error| {
        trf(
            msg!("“{file}” can't be imported: {error}"),
            &[("file", &file_name), ("error", &error.text().translated())],
        )
    })?;
    import.wireguard.name = wireguard::suggested_name(&file_name);
    Ok(import)
}

/// The text of the file at `path`, if it is a regular file of at most [`MAX_FILE`] bytes.
///
/// # Blocking
///
/// Reads the file.
fn read_text(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let error = |error: std::io::Error| {
        trf(
            msg!("The file couldn't be read: {error}"),
            &[("error", &error)],
        )
    };
    // Before opening: opening a FIFO waits for a writer.
    let metadata = std::fs::metadata(path).map_err(error)?;
    if !metadata.is_file() || metadata.len() > MAX_FILE {
        return Err(tr(msg!("This isn't a WireGuard file")).to_owned());
    }
    let file = std::fs::File::open(path).map_err(error)?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE).read_to_end(&mut bytes).map_err(error)?;
    String::from_utf8(bytes).map_err(|_| tr(msg!("This isn't a WireGuard file")).to_owned())
}

/// What the form starts with.
#[derive(Debug, Clone, Default)]
pub struct Start {
    /// The connection to fill in.
    pub wireguard: WireGuard,
    /// The keys of an imported file that are left out.
    pub ignored: Vec<String>,
    /// Whether it comes from a file, which holds the private key.
    pub imported: bool,
}

impl Start {
    /// An empty form: one peer that takes all traffic.
    pub fn empty() -> Self {
        Self {
            wireguard: WireGuard {
                peers: vec![Peer {
                    allowed_ips: wireguard::list(ALL_TRAFFIC),
                    ..Peer::default()
                }],
                ..WireGuard::default()
            },
            ..Self::default()
        }
    }

    /// The form for the imported file `import`.
    pub fn imported(import: Import) -> Self {
        Self {
            wireguard: import.wireguard,
            ignored: import.ignored,
            imported: true,
        }
    }
}

/// A field of the form: its entry and the error below it.
#[derive(Clone)]
struct Input {
    entry: gtk::Editable,
    error: gtk::Label,
}

impl Input {
    /// The entry's text.
    fn text(&self) -> String {
        self.entry.text().trim().to_owned()
    }

    /// Shows `error` below the field, or nothing. An empty field shows none: it only keeps
    /// "Add" off.
    fn show(&self, error: Option<FieldError>) {
        let error = error.filter(|_| !self.text().is_empty());
        self.error.set_visible(error.is_some());
        if let Some(error) = error {
            self.error.set_text(&error.text().translated());
        }
    }
}

/// The fields of the form.
#[derive(Clone)]
struct Form {
    name: Input,
    private_key: Input,
    public_key: gtk::Label,
    public_key_line: gtk::Box,
    addresses: Input,
    dns: Input,
    peer_key: Input,
    endpoint: Input,
    allowed: Input,
    routing: gtk::Label,
    preshared: Input,
    keepalive: gtk::SpinButton,
    /// The connection as it started, for what the form doesn't show.
    start: Rc<WireGuard>,
}

impl Form {
    /// The connection as the fields have it.
    fn wireguard(&self) -> WireGuard {
        let optional = |input: &Input| Some(input.text()).filter(|text| !text.is_empty());
        let mut peers = vec![Peer {
            public_key: self.peer_key.text(),
            endpoint: optional(&self.endpoint),
            allowed_ips: wireguard::list(&self.allowed.text()),
            preshared_key: optional(&self.preshared),
            keepalive: u16::try_from(self.keepalive.value_as_int())
                .ok()
                .filter(|seconds| *seconds > 0),
        }];
        peers.extend(self.start.peers.iter().skip(1).cloned());
        WireGuard {
            name: self.name.text(),
            private_key: self.private_key.text(),
            addresses: wireguard::list(&self.addresses.text()),
            dns: wireguard::list(&self.dns.text()),
            listen_port: self.start.listen_port,
            mtu: self.start.mtu,
            peers,
        }
    }

    /// Checks every field and shows its error; whether the connection can be added.
    fn check(&self) -> bool {
        let wireguard = self.wireguard();
        self.private_key
            .show(wireguard::check_key(&wireguard.private_key).err());
        let public = wireguard::public_key(&wireguard.private_key).ok();
        self.public_key_line.set_visible(public.is_some());
        self.public_key
            .set_text(public.as_deref().unwrap_or_default());
        self.addresses
            .show(wireguard::check_addresses(&wireguard.addresses).err());
        self.dns.show(wireguard::check_dns(&wireguard.dns).err());
        if let Some(peer) = wireguard.peers.first() {
            self.peer_key
                .show(wireguard::check_key(&peer.public_key).err());
            self.endpoint.show(
                peer.endpoint
                    .as_deref()
                    .and_then(|endpoint| wireguard::check_endpoint(endpoint).err()),
            );
            self.allowed
                .show(wireguard::check_allowed_ips(&peer.allowed_ips).err());
            self.routing
                .set_text(&Routing::of(&peer.allowed_ips).text().translated());
            self.preshared.show(
                peer.preshared_key
                    .as_deref()
                    .and_then(|key| wireguard::check_key(key).err()),
            );
        }
        wireguard.check().is_ok()
    }

    /// Calls `check` whenever a field changes.
    fn on_change(&self, check: &(impl Fn() + Clone + 'static)) {
        for input in [
            &self.name,
            &self.private_key,
            &self.addresses,
            &self.dns,
            &self.peer_key,
            &self.endpoint,
            &self.allowed,
            &self.preshared,
        ] {
            let check = check.clone();
            input.entry.connect_changed(move |_| check());
        }
        let check = check.clone();
        self.keepalive.connect_value_changed(move |_| check());
    }
}

/// Makes `generate` put a new private key into `key`.
fn on_generate(generate: &gtk::Button, key: &Input) {
    let key = key.clone();
    generate.connect_clicked(move |_| match wireguard::generate_private_key() {
        Ok(new) => key.entry.set_text(&new),
        Err(error) => {
            key.error.set_text(&error.text().translated());
            key.error.set_visible(true);
        }
    });
}

/// Asks for a WireGuard connection, starting with `start`, and adds it through `nm`; `done`
/// gets `Some` once it is added, `None` if the form was closed.
pub fn form(
    parent: Option<&gtk::Window>,
    nm: NetworkManager,
    start: &Start,
    done: impl FnOnce(Option<()>) + 'static,
) -> Dialog<()> {
    let title = if start.imported {
        tr(msg!("Import WireGuard VPN"))
    } else {
        tr(msg!("Add WireGuard VPN"))
    };
    let (dialog, content) = Dialog::new(parent, title, done);
    dialog
        .window()
        .set_default_width(crate::widgets::dialog::Width::Medium.pixels());
    let fields = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(560)
        .child(&fields)
        .build();
    content.append(&scrolled);

    let (form, generate) = build_fields(&fields, start);

    let failure = gtk::Label::new(None);
    failure.set_visible(false);
    content.append(&message::wrap(message::Kind::Error, &failure));
    let add_label = if start.imported {
        tr(msg!("Import"))
    } else {
        tr(msg!("Add"))
    };
    let Some(accept) = dialog.buttons(&content, Some(add_label)) else {
        return dialog;
    };
    let saving = Rc::new(Cell::new(false));
    let check = {
        let form = form.clone();
        let accept = accept.clone();
        let saving = Rc::clone(&saving);
        move || {
            let ok = form.check();
            accept.set_sensitive(ok && !saving.get());
        }
    };
    check();
    form.on_change(&check);
    on_generate(&generate, &form.private_key);

    let answer = dialog.clone();
    let name_entry = form.name.entry.clone();
    accept.connect_clicked(move |accept| {
        let wireguard = form.wireguard();
        saving.set(true);
        accept.set_sensitive(false);
        accept.set_label(tr(msg!("Adding…")));
        failure.set_visible(false);
        let nm = nm.clone();
        let answer = answer.clone();
        let failure = failure.clone();
        let saving = Rc::clone(&saving);
        let accept = accept.clone();
        let check = check.clone();
        let label = add_label;
        glib::spawn_future_local(async move {
            match nm.add_wireguard(&wireguard).await {
                Ok(_) => answer.finish(Some(())),
                Err(error) => {
                    failure.set_text(&trf(
                        msg!("Couldn't add the VPN: {error}"),
                        &[("error", &error.text().translated())],
                    ));
                    failure.set_visible(true);
                    saving.set(false);
                    accept.set_label(label);
                    check();
                }
            }
        });
    });
    dialog.window().present();
    name_entry.grab_focus();
    dialog
}

/// The notes about an imported file: it holds the private key, and which of its lines are left
/// out.
fn import_notes(fields: &gtk::Box, start: &Start) {
    if start.imported {
        fields.append(&message::new(
            message::Kind::Info,
            tr(msg!(
                "The file holds your private key. You can delete it once the VPN works."
            )),
        ));
    }
    if !start.ignored.is_empty() {
        fields.append(&message::new(
            message::Kind::Warning,
            trf(
                msg!("These lines of the file are left out and never run: {keys}"),
                &[("keys", &start.ignored.join(", "))],
            ),
        ));
    }
}

/// Puts the fields of the form for `start` into `fields`: the notes about an imported file, the
/// interface, the first peer and the others. Returns the form and the button that generates a
/// key.
fn build_fields(fields: &gtk::Box, start: &Start) -> (Form, gtk::Button) {
    import_notes(fields, start);

    let wireguard = &start.wireguard;
    let first = wireguard.peers.first().cloned().unwrap_or_default();
    let name = input(
        fields,
        tr(msg!("Name")),
        named(entry(&wireguard.name), "name"),
        None,
    );
    let (private_key, public_key, public_key_line, generate) = key_fields(fields, wireguard);
    let addresses = input(
        fields,
        tr(msg!("Addresses")),
        named(entry(&wireguard.addresses.join(", ")), "addresses"),
        Some(tr(msg!("For example 10.0.0.2/24"))),
    );
    let dns = input(
        fields,
        tr(msg!("DNS Servers")),
        named(entry(&wireguard.dns.join(", ")), "dns"),
        Some(tr(msg!("Optional"))),
    );

    let peer_heading = gtk::Label::new(Some(tr(msg!("Server"))));
    peer_heading.set_xalign(0.0);
    peer_heading.add_css_class("heading");
    peer_heading.set_margin_top(8);
    fields.append(&peer_heading);
    let peer_key = input(
        fields,
        tr(msg!("Public Key")),
        named(entry(&first.public_key), "peer-key"),
        None,
    );
    let endpoint = input(
        fields,
        tr(msg!("Endpoint")),
        named(
            entry(first.endpoint.as_deref().unwrap_or_default()),
            "endpoint",
        ),
        Some(tr(msg!("For example vpn.example.org:51820"))),
    );
    let allowed = input(
        fields,
        tr(msg!("Allowed IPs")),
        named(entry(&first.allowed_ips.join(", ")), "allowed-ips"),
        None,
    );
    let routing = crate::widgets::text::wrapped(String::new());
    routing.set_widget_name("routing");
    routing.add_css_class(style::DIM);
    fields.append(&routing);
    let preshared = input(
        fields,
        tr(msg!("Preshared Key")),
        named(
            secret(first.preshared_key.as_deref().unwrap_or_default()),
            "preshared-key",
        ),
        Some(tr(msg!("Optional"))),
    );
    let keepalive = gtk::SpinButton::with_range(0.0, f64::from(u16::MAX), 1.0);
    keepalive.set_value(f64::from(first.keepalive.unwrap_or(0)));
    labeled(fields, tr(msg!("Keepalive in Seconds")), &keepalive);
    let keepalive_hint = gtk::Label::new(Some(tr(msg!("0 sends none"))));
    keepalive_hint.set_xalign(0.0);
    keepalive_hint.add_css_class(style::DIM);
    fields.append(&keepalive_hint);
    other_peers(fields, &wireguard.peers);

    let form = Form {
        name,
        private_key,
        public_key,
        public_key_line,
        addresses,
        dns,
        peer_key,
        endpoint,
        allowed,
        routing,
        preshared,
        keepalive,
        start: Rc::new(start.wireguard.clone()),
    };
    (form, generate)
}

/// The private key with its button that makes a new one, and the public key that goes with it,
/// to copy to the server; the field, the public key's label and line, and the button.
fn key_fields(
    fields: &gtk::Box,
    wireguard: &WireGuard,
) -> (Input, gtk::Label, gtk::Box, gtk::Button) {
    let key = named(secret(&wireguard.private_key), "private-key");
    let generate = gtk::Button::with_label(tr(msg!("Generate")));
    generate.set_tooltip_text(Some(tr(msg!("Make a new key pair"))));
    let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    key.set_hexpand(true);
    line.append(&key);
    line.append(&generate);
    let label = gtk::Label::new(Some(tr(msg!("Private Key"))));
    label.set_xalign(0.0);
    label.add_css_class(style::DIM);
    key.update_relation(&[gtk::accessible::Relation::LabelledBy(&[label.upcast_ref()])]);
    fields.append(&label);
    fields.append(&line);
    let error = error_label(fields);

    let public = gtk::Label::new(None);
    public.set_widget_name("public-key");
    public.set_selectable(true);
    public.set_xalign(0.0);
    public.set_hexpand(true);
    public.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    public.add_css_class("monospace");
    let public_name = gtk::Label::new(Some(tr(msg!("Public key"))));
    public_name.add_css_class(style::DIM);
    public.update_relation(&[gtk::accessible::Relation::LabelledBy(&[
        public_name.upcast_ref()
    ])]);
    let copy_source = public.clone();
    let copy = crate::widgets::code_view::copy_button(move || copy_source.text().to_string());
    copy.set_tooltip_text(Some(tr(msg!("Copy the public key for the server"))));
    let public_line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    public_line.append(&public_name);
    public_line.append(&public);
    public_line.append(&copy);
    fields.append(&public_line);
    (
        Input {
            entry: key.upcast(),
            error,
        },
        public,
        public_line,
        generate,
    )
}

/// The peers after the first, which the form saves as they are.
fn other_peers(fields: &gtk::Box, peers: &[Peer]) {
    let others = peers.get(1..).unwrap_or_default();
    if others.is_empty() {
        return;
    }
    let heading = gtk::Label::new(Some(&trf(
        msg!("Other Peers ({count})"),
        &[("count", &others.len())],
    )));
    heading.set_xalign(0.0);
    heading.add_css_class("heading");
    heading.set_margin_top(8);
    fields.append(&heading);
    fields.append(&message::new(
        message::Kind::Plain,
        tr(msg!(
            "They are saved as they are. Change them later with “Edit…”."
        )),
    ));
    for peer in others {
        let text = match &peer.endpoint {
            Some(endpoint) => format!("{} · {endpoint}", peer.public_key),
            None => peer.public_key.clone(),
        };
        let line = gtk::Label::new(Some(&text));
        line.set_xalign(0.0);
        line.set_selectable(true);
        line.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        line.add_css_class("monospace");
        fields.append(&line);
    }
}

/// `field` with the widget name `name`, by which tests find it.
fn named(field: gtk::Editable, name: &str) -> gtk::Editable {
    field.set_widget_name(name);
    field
}

/// An entry with `text`.
fn entry(text: &str) -> gtk::Editable {
    let entry = gtk::Entry::builder().activates_default(true).build();
    entry.set_text(text);
    entry.upcast()
}

/// A password entry with `text`, for a key.
fn secret(text: &str) -> gtk::Editable {
    let entry = gtk::PasswordEntry::builder()
        .show_peek_icon(true)
        .activates_default(true)
        .build();
    entry.set_text(text);
    entry.upcast()
}

/// Puts `field`, labeled `label`, with `hint` below it if given and room for its error, into
/// `fields`.
fn input(fields: &gtk::Box, label: &str, field: gtk::Editable, hint: Option<&str>) -> Input {
    labeled(fields, label, &field);
    if let Some(hint) = hint {
        let hint = gtk::Label::new(Some(hint));
        hint.set_xalign(0.0);
        hint.add_css_class(style::DIM);
        fields.append(&hint);
    }
    let error = error_label(fields);
    Input {
        entry: field,
        error,
    }
}

/// An error message below a field, hidden.
fn error_label(fields: &gtk::Box) -> gtk::Label {
    let error = gtk::Label::new(None);
    error.set_visible(false);
    fields.append(&message::wrap(message::Kind::Error, &error));
    error
}

/// Puts `label` above `field` in `fields`, labeling it for screen readers.
fn labeled(fields: &gtk::Box, label: &str, field: &impl IsA<gtk::Widget>) {
    let label = gtk::Label::new(Some(label));
    label.set_xalign(0.0);
    label.add_css_class(style::DIM);
    field
        .upcast_ref::<gtk::Widget>()
        .update_relation(&[gtk::accessible::Relation::LabelledBy(&[label.upcast_ref()])]);
    fields.append(&label);
    fields.append(field);
}
