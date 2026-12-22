use std::cell::{Cell, RefCell};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;
use ksni::blocking::TrayMethods;
use notify_rust::{Notification, Timeout};

const GITHUB_URL: &str = "https://github.com/sokoltv/amneziawg-rust-gui";
// Путь относительно src/main.rs. Если переименуете папку/файл, обновите строку ниже:
const APP_ICON_BYTES: &[u8] = include_bytes!("assets/amneziawg-gui.png");

#[derive(Clone, Copy, Debug)]
enum TrayCommand {
    Show,
    Quit,
}

struct AmneziaTray {
    tx: async_channel::Sender<TrayCommand>,
    icons: Vec<ksni::Icon>,
}

impl ksni::Tray for AmneziaTray {
    fn id(&self) -> String {
        "amneziawg-gui".into()
    }

    fn title(&self) -> String {
        "AmneziaWG GUI".into()
    }

    fn icon_name(&self) -> String {
        if self.icons.is_empty() {
            "amneziawg-gui".into()
        } else {
            String::new()
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icons.clone()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send_blocking(TrayCommand::Show);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem {
                label: "Show".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send_blocking(TrayCommand::Show);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|this: &mut Self| {
                    let _ = this.tx.send_blocking(TrayCommand::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

struct AppState {
    window: gtk::ApplicationWindow,
    config_dir: PathBuf,
    current_conf: RefCell<Option<String>>,
    is_busy: Cell<bool>,

    tunnel_list: gtk::ListBox,
    import_btn: gtk::Button,
    edit_btn: gtk::Button,
    del_btn: gtk::Button,

    interface_group: gtk::Frame,
    lbl_status: gtk::Label,
    lbl_pubkey: gtk::Label,
    lbl_listen_port: gtk::Label,
    lbl_address: gtk::Label,
    lbl_dns: gtk::Label,
    btn_toggle: gtk::Button,
    btn_update_stats: gtk::Button,

    lbl_peer_pubkey: gtk::Label,
    lbl_allowed_ips: gtk::Label,
    lbl_endpoint: gtk::Label,
    lbl_keepalive: gtk::Label,
    lbl_latest_handshake: gtk::Label,
    lbl_transfer: gtk::Label,
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn get_config_dir() -> PathBuf {
    home_dir().join(".config").join("amneziawg-gui")
}

fn load_embedded_tray_icon() -> Option<ksni::Icon> {
    let img = image::load_from_memory(APP_ICON_BYTES).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    let rgba = img.into_raw();
    // StatusNotifierItem ожидает ARGB32 в network byte order (big-endian)
    let mut argb = Vec::with_capacity(rgba.len());
    for px in rgba.chunks_exact(4) {
        argb.extend_from_slice(&[px[3], px[0], px[1], px[2]]);
    }
    Some(ksni::Icon {
        width: width as i32,
        height: height as i32,
        data: argb,
    })
}

async fn run_blocking<F, R>(f: F) -> Option<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = tx.send_blocking(f());
    });
    rx.recv().await.ok()
}

fn show_warning(parent: &impl IsA<gtk::Window>, title: &str, message: &str) {
    let alert = gtk::AlertDialog::builder()
        .message(title)
        .detail(message)
        .modal(true)
        .build();
    alert.show(Some(parent));
}

fn make_value_label(initial: &str) -> gtk::Label {
    let lbl = gtk::Label::new(Some(initial));
    lbl.set_halign(gtk::Align::Start);
    lbl.set_valign(gtk::Align::Start);
    lbl.set_selectable(true);
    lbl.set_wrap(true);
    lbl.set_hexpand(true);
    lbl
}

fn add_form_row(grid: &gtk::Grid, row: i32, label_text: &str, widget: &impl IsA<gtk::Widget>) {
    let title = gtk::Label::new(Some(label_text));
    title.set_halign(gtk::Align::Start);
    title.set_valign(gtk::Align::Start);
    grid.attach(&title, 0, row, 1, 1);
    grid.attach(widget, 1, row, 1, 1);
}

fn row_tunnel_name(row: &gtk::ListBoxRow) -> Option<String> {
    row.child()
        .and_downcast::<gtk::Label>()
        .map(|l| l.text().to_string())
}

fn is_active(interface_name: &str) -> bool {
    Command::new("ip")
        .args(["link", "show", "dev", interface_name])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

fn format_bytes(size: u64) -> String {
    let mut val = size as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB"] {
        if val < 1024.0 {
            return format!("{val:.2} {unit}");
        }
        val /= 1024.0;
    }
    format!("{val:.2} PiB")
}

fn format_handshake(timestamp: u64) -> String {
    if timestamp == 0 {
        return "No handshake yet".to_string();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let diff = now.saturating_sub(timestamp);
    if diff < 60 {
        format!("{diff} seconds ago")
    } else if diff < 3600 {
        format!("{} minutes ago", diff / 60)
    } else {
        format!("{} hours ago", diff / 3600)
    }
}

fn reset_details_ui(state: &AppState) {
    state.interface_group.set_label(Some("Interface: none"));
    state.lbl_status.set_text("Inactive");
    state.lbl_pubkey.set_text("-");
    state.lbl_listen_port.set_text("-");
    state.lbl_address.set_text("-");
    state.lbl_dns.set_text("-");
    state.lbl_peer_pubkey.set_text("-");
    state.lbl_allowed_ips.set_text("-");
    state.lbl_endpoint.set_text("-");
    state.lbl_keepalive.set_text("-");
    state.lbl_latest_handshake.set_text("-");
    state.lbl_transfer.set_text("-");
}

fn parse_and_display(state: &AppState, conf_path: &Path) {
    let Ok(content) = fs::read_to_string(conf_path) else {
        return;
    };

    let mut address = "-";
    let mut dns = "-";
    let mut endpoint = "-";
    let mut allowed_ips = "-";
    let mut keepalive = "-";
    let mut peer_pubkey = "-";

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        match key.as_str() {
            "address" => address = val,
            "dns" => dns = val,
            "endpoint" => endpoint = val,
            "allowedips" => allowed_ips = val,
            "persistentkeepalive" => keepalive = val,
            "publickey" => peer_pubkey = val,
            _ => {}
        }
    }

    state.lbl_address.set_text(address);
    state.lbl_dns.set_text(dns);
    state.lbl_endpoint.set_text(endpoint);
    state.lbl_allowed_ips.set_text(allowed_ips);
    state.lbl_keepalive.set_text(keepalive);
    state.lbl_peer_pubkey.set_text(peer_pubkey);
}

fn refresh_tunnels(state: &AppState) {
    while let Some(child) = state.tunnel_list.first_child() {
        state.tunnel_list.remove(&child);
    }

    let Ok(entries) = fs::read_dir(&state.config_dir) else {
        return;
    };

    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let fname = entry.file_name().to_string_lossy().into_owned();
            fname.strip_suffix(".conf").map(str::to_string)
        })
        .collect();

    names.sort();

    for name in names {
        let lbl = gtk::Label::new(Some(&name));
        lbl.set_halign(gtk::Align::Start);
        lbl.set_margin_top(6);
        lbl.set_margin_bottom(6);
        lbl.set_margin_start(8);
        lbl.set_margin_end(8);

        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&lbl));
        state.tunnel_list.append(&row);
    }
}

fn select_tunnel_by_name(state: &AppState, target: &str) {
    let mut child = state.tunnel_list.first_child();
    while let Some(widget) = child {
        let next = widget.next_sibling();
        if let Ok(row) = widget.downcast::<gtk::ListBoxRow>()
            && row_tunnel_name(&row).as_deref() == Some(target)
        {
            state.tunnel_list.select_row(Some(&row));
            break;
        }
        child = next;
    }
}

fn on_tunnel_selected(state: &AppState, row: Option<&gtk::ListBoxRow>) {
    let Some(name) = row.and_then(row_tunnel_name) else {
        *state.current_conf.borrow_mut() = None;
        state.edit_btn.set_sensitive(false);
        state.del_btn.set_sensitive(false);
        state.btn_toggle.set_sensitive(false);
        state.btn_update_stats.set_sensitive(false);
        state.btn_toggle.set_label("Activate");
        reset_details_ui(state);
        return;
    };

    *state.current_conf.borrow_mut() = Some(name.clone());
    state
        .interface_group
        .set_label(Some(&format!("Interface: {name}")));

    let not_busy = !state.is_busy.get();
    state.edit_btn.set_sensitive(not_busy);
    state.del_btn.set_sensitive(not_busy);
    state.btn_toggle.set_sensitive(not_busy);

    state.lbl_pubkey.set_text("-");
    state.lbl_listen_port.set_text("-");
    state.lbl_latest_handshake.set_text("-");
    state.lbl_transfer.set_text("-");

    let conf_path = state.config_dir.join(format!("{name}.conf"));
    parse_and_display(state, &conf_path);

    if is_active(&name) {
        state
            .lbl_status
            .set_markup("<span foreground=\"green\">Active</span>");
        state.btn_toggle.set_label("Deactivate");
        state.btn_update_stats.set_sensitive(not_busy);
    } else {
        state.lbl_status.set_text("Inactive");
        state.btn_toggle.set_label("Activate");
        state.btn_update_stats.set_sensitive(false);
    }
}

fn set_actions_busy(state: &AppState, busy: bool) {
    state.is_busy.set(busy);
    let sensitive = !busy;
    state.import_btn.set_sensitive(sensitive);
    state.tunnel_list.set_sensitive(sensitive);
    if busy {
        state.edit_btn.set_sensitive(false);
        state.del_btn.set_sensitive(false);
        state.btn_toggle.set_sensitive(false);
        state.btn_update_stats.set_sensitive(false);
    } else {
        let selected = state.tunnel_list.selected_row();
        on_tunnel_selected(state, selected.as_ref());
    }
}

fn import_config(state: Rc<AppState>) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some("WireGuard Configs (*.conf)"));
    filter.add_pattern("*.conf");

    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);

    let dialog = gtk::FileDialog::builder()
        .title("Import Config")
        .modal(true)
        .build();
    dialog.set_filters(Some(&filters));
    dialog.set_default_filter(Some(&filter));

    glib::spawn_future_local(async move {
        match dialog.open_future(Some(&state.window)).await {
            Ok(file) => {
                let Some(src_path) = file.path() else {
                    return;
                };
                let Some(file_name) = src_path.file_name() else {
                    return;
                };
                let file_name_str = file_name.to_string_lossy().into_owned();
                let dest_path = state.config_dir.join(file_name);

                let result = fs::copy(&src_path, &dest_path).and_then(|_| {
                    fs::set_permissions(&dest_path, fs::Permissions::from_mode(0o600))
                });

                match result {
                    Ok(()) => {
                        refresh_tunnels(&state);
                        let tunnel_name = file_name_str
                            .strip_suffix(".conf")
                            .unwrap_or(&file_name_str);
                        select_tunnel_by_name(&state, tunnel_name);
                    }
                    Err(e) => {
                        show_warning(
                            &state.window,
                            "Error",
                            &format!("Failed to import config:\n{e}"),
                        );
                    }
                }
            }
            Err(e) => {
                if !e.matches(gtk::DialogError::Dismissed)
                    && !e.matches(gtk::DialogError::Cancelled)
                {
                    show_warning(
                        &state.window,
                        "Error",
                        &format!("Failed to open file dialog:\n{e}"),
                    );
                }
            }
        }
    });
}

fn open_edit_dialog(state: Rc<AppState>) {
    let Some(name) = state.current_conf.borrow().clone() else {
        return;
    };
    let conf_path = state.config_dir.join(format!("{name}.conf"));

    let dialog = gtk::Window::builder()
        .title(format!("Edit tunnel: {name}"))
        .default_width(500)
        .default_height(400)
        .modal(true)
        .transient_for(&state.window)
        .build();

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 8);
    vbox.set_margin_top(10);
    vbox.set_margin_bottom(10);
    vbox.set_margin_start(10);
    vbox.set_margin_end(10);

    let text_view = gtk::TextView::new();
    text_view.set_monospace(true);
    text_view.set_hexpand(true);
    text_view.set_vexpand(true);

    let buffer = text_view.buffer();
    match fs::read_to_string(&conf_path) {
        Ok(content) => buffer.set_text(&content),
        Err(e) => buffer.set_text(&format!("Error reading file: {e}")),
    }

    let scrolled = gtk::ScrolledWindow::new();
    scrolled.set_hexpand(true);
    scrolled.set_vexpand(true);
    scrolled.set_min_content_width(400);
    scrolled.set_min_content_height(300);
    scrolled.set_child(Some(&text_view));
    vbox.append(&scrolled);

    let btn_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    btn_box.set_halign(gtk::Align::End);

    let save_btn = gtk::Button::with_label("Save");
    let cancel_btn = gtk::Button::with_label("Cancel");
    btn_box.append(&save_btn);
    btn_box.append(&cancel_btn);
    vbox.append(&btn_box);

    dialog.set_child(Some(&vbox));

    {
        let dialog_weak = dialog.downgrade();
        cancel_btn.connect_clicked(move |_| {
            if let Some(d) = dialog_weak.upgrade() {
                d.close();
            }
        });
    }

    {
        let state_clone = state.clone();
        let dialog_weak = dialog.downgrade();
        let conf_path_clone = conf_path.clone();
        save_btn.connect_clicked(move |_| {
            let (start, end) = buffer.bounds();
            let new_text = buffer.text(&start, &end, false);
            let res = fs::write(&conf_path_clone, new_text.as_str()).and_then(|_| {
                fs::set_permissions(&conf_path_clone, fs::Permissions::from_mode(0o600))
            });
            match res {
                Ok(()) => {
                    let selected = state_clone.tunnel_list.selected_row();
                    on_tunnel_selected(&state_clone, selected.as_ref());
                    if let Some(d) = dialog_weak.upgrade() {
                        d.close();
                    }
                }
                Err(e) => {
                    if let Some(d) = dialog_weak.upgrade() {
                        show_warning(&d, "Error", &format!("Could not save file: {e}"));
                    }
                }
            }
        });
    }

    dialog.present();
}

fn open_about_dialog(parent: &gtk::ApplicationWindow) {
    let dialog = gtk::Window::builder()
        .title("About AmneziaWG GUI")
        .default_width(360)
        .resizable(false)
        .modal(true)
        .transient_for(parent)
        .build();

    let vbox = gtk::Box::new(gtk::Orientation::Vertical, 10);
    vbox.set_margin_top(24);
    vbox.set_margin_bottom(20);
    vbox.set_margin_start(24);
    vbox.set_margin_end(24);
    vbox.set_halign(gtk::Align::Center);

    if let Ok(texture) = gtk::gdk::Texture::from_bytes(&glib::Bytes::from_static(APP_ICON_BYTES)) {
        let icon = gtk::Image::from_paintable(Some(&texture));
        icon.set_pixel_size(64);
        icon.set_halign(gtk::Align::Center);
        vbox.append(&icon);
    }

    let title_lbl = gtk::Label::new(None);
    title_lbl.set_markup("<b>AmneziaWG GUI</b>");
    title_lbl.set_halign(gtk::Align::Center);
    vbox.append(&title_lbl);

    let version_lbl = gtk::Label::new(Some(&format!("Version {}", env!("CARGO_PKG_VERSION"))));
    version_lbl.set_halign(gtk::Align::Center);
    vbox.append(&version_lbl);

    let github_link = gtk::LinkButton::new(GITHUB_URL);
    github_link.set_halign(gtk::Align::Center);
    vbox.append(&github_link);

    let close_btn = gtk::Button::with_label("Close");
    close_btn.set_halign(gtk::Align::Center);
    close_btn.set_margin_top(8);
    vbox.append(&close_btn);

    let dialog_weak = dialog.downgrade();
    close_btn.connect_clicked(move |_| {
        if let Some(d) = dialog_weak.upgrade() {
            d.close();
        }
    });

    dialog.set_child(Some(&vbox));
    dialog.present();
}

fn toggle_tunnel(state: Rc<AppState>) {
    if state.is_busy.get() {
        return;
    }
    let Some(name) = state.current_conf.borrow().clone() else {
        return;
    };
    let conf_path = state.config_dir.join(format!("{name}.conf"));
    let conf_path_str = conf_path.to_string_lossy().into_owned();
    let active = is_active(&name);

    set_actions_busy(&state, true);

    glib::spawn_future_local(async move {
        let res = run_blocking(move || {
            if active {
                Command::new("pkexec")
                    .args(["awg-quick", "down", &conf_path_str])
                    .status()
            } else {
                Command::new("pkexec")
                    .args([
                        "sh",
                        "-c",
                        "WG_QUICK_USERSPACE_IMPLEMENTATION=amneziawg-go exec awg-quick up \"$1\"",
                        "sh",
                        &conf_path_str,
                    ])
                    .status()
            }
        })
        .await;

        set_actions_busy(&state, false);

        if let Some(Err(e)) = res {
            show_warning(
                &state.window,
                "Error",
                &format!("Failed to execute pkexec:\n{e}"),
            );
        }
    });
}

fn update_stats_manual(state: Rc<AppState>) {
    if state.is_busy.get() {
        return;
    }
    let Some(name) = state.current_conf.borrow().clone() else {
        return;
    };
    if !is_active(&name) {
        return;
    }

    set_actions_busy(&state, true);

    glib::spawn_future_local(async move {
        let name_cmd = name.clone();
        let res = run_blocking(move || {
            Command::new("pkexec")
                .args(["awg", "show", &name_cmd, "dump"])
                .output()
        })
        .await;

        set_actions_busy(&state, false);

        match res {
            Some(Ok(output)) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let lines: Vec<&str> = stdout.trim().lines().collect();

                if let Some(first) = lines.first() {
                    let iface: Vec<&str> = first.split('\t').collect();
                    if iface.len() >= 2 && iface[1] != "(none)" {
                        state.lbl_pubkey.set_text(iface[1]);
                    }
                    if iface.len() >= 3 && iface[2] != "(none)" {
                        state.lbl_listen_port.set_text(iface[2]);
                    }
                }

                if let Some(second) = lines.get(1) {
                    let peer: Vec<&str> = second.split('\t').collect();
                    if peer.len() >= 8 {
                        let handshake = peer[4].parse::<u64>().unwrap_or(0);
                        let rx = peer[5].parse::<u64>().unwrap_or(0);
                        let tx = peer[6].parse::<u64>().unwrap_or(0);

                        state
                            .lbl_latest_handshake
                            .set_text(&format_handshake(handshake));
                        state.lbl_transfer.set_text(&format!(
                            "{} received, {} sent",
                            format_bytes(rx),
                            format_bytes(tx)
                        ));
                    }
                }
            }
            Some(Ok(_)) => {
                show_warning(
                    &state.window,
                    "Error",
                    "Could not fetch stats. Did you cancel the password prompt?",
                );
            }
            Some(Err(e)) => {
                show_warning(
                    &state.window,
                    "Error",
                    &format!("Failed to run command:\n{e}"),
                );
            }
            None => {
                show_warning(&state.window, "Error", "Stats worker failed unexpectedly.");
            }
        }
    });
}

fn del_tunnel(state: Rc<AppState>) {
    if state.is_busy.get() {
        return;
    }
    let Some(name) = state.current_conf.borrow().clone() else {
        return;
    };

    let alert = gtk::AlertDialog::builder()
        .message("Delete Tunnel")
        .detail(format!("Are you sure you want to delete tunnel '{name}'?"))
        .modal(true)
        .build();
    alert.set_buttons(&["No", "Yes"]);
    alert.set_default_button(0);
    alert.set_cancel_button(0);

    glib::spawn_future_local(async move {
        let Ok(1) = alert.choose_future(Some(&state.window)).await else {
            return;
        };

        let conf_path = state.config_dir.join(format!("{name}.conf"));
        if is_active(&name) {
            set_actions_busy(&state, true);
            let conf_path_str = conf_path.to_string_lossy().into_owned();
            let _ = run_blocking(move || {
                Command::new("pkexec")
                    .args(["awg-quick", "down", &conf_path_str])
                    .status()
            })
            .await;
            set_actions_busy(&state, false);
        }

        match fs::remove_file(&conf_path) {
            Ok(()) => {
                reset_details_ui(&state);
                refresh_tunnels(&state);
            }
            Err(e) => {
                show_warning(
                    &state.window,
                    "Error",
                    &format!("Failed to delete config:\n{e}"),
                );
            }
        }
    });
}

fn build_ui(app: &gtk::Application) {
    if let Some(win) = app.windows().into_iter().next() {
        win.set_visible(true);
        win.present();
        return;
    }

    let config_dir = get_config_dir();
    if let Err(e) = fs::create_dir_all(&config_dir) {
        eprintln!("Could not create config directory: {e}");
    }

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("AmneziaWG GUI for Linux")
        .default_width(700)
        .default_height(550)
        .build();
    window.set_icon_name(Some("amneziawg-gui"));

    let main_box = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    main_box.set_margin_top(12);
    main_box.set_margin_bottom(12);
    main_box.set_margin_start(12);
    main_box.set_margin_end(12);

    // --- Левая колонка ---
    let left_box = gtk::Box::new(gtk::Orientation::Vertical, 8);
    left_box.set_size_request(220, -1);

    let tunnels_label = gtk::Label::new(None);
    tunnels_label.set_markup("<b>Tunnels</b>");
    tunnels_label.set_halign(gtk::Align::Start);
    left_box.append(&tunnels_label);

    let tunnel_list = gtk::ListBox::new();
    tunnel_list.set_selection_mode(gtk::SelectionMode::Single);

    let list_scroll = gtk::ScrolledWindow::new();
    list_scroll.set_vexpand(true);
    list_scroll.set_hexpand(true);
    list_scroll.set_child(Some(&tunnel_list));

    let list_frame = gtk::Frame::new(None);
    list_frame.set_vexpand(true);
    list_frame.set_child(Some(&list_scroll));
    left_box.append(&list_frame);

    let left_btn_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    left_btn_box.set_homogeneous(true);

    let import_btn = gtk::Button::with_label("Import");
    let edit_btn = gtk::Button::with_label("Edit");
    edit_btn.set_sensitive(false);
    let del_btn = gtk::Button::with_label("Delete");
    del_btn.set_sensitive(false);

    left_btn_box.append(&import_btn);
    left_btn_box.append(&edit_btn);
    left_btn_box.append(&del_btn);
    left_box.append(&left_btn_box);

    main_box.append(&left_box);

    // --- Правая колонка ---
    let right_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
    right_box.set_hexpand(true);

    // Блок интерфейса
    let interface_group = gtk::Frame::new(Some("Interface: none"));
    let iface_grid = gtk::Grid::new();
    iface_grid.set_row_spacing(6);
    iface_grid.set_column_spacing(12);
    iface_grid.set_margin_top(10);
    iface_grid.set_margin_bottom(10);
    iface_grid.set_margin_start(10);
    iface_grid.set_margin_end(10);

    let lbl_status = make_value_label("Inactive");
    let lbl_pubkey = make_value_label("-");
    let lbl_listen_port = make_value_label("-");
    let lbl_address = make_value_label("-");
    let lbl_dns = make_value_label("-");

    add_form_row(&iface_grid, 0, "Status:", &lbl_status);
    add_form_row(&iface_grid, 1, "Public key:", &lbl_pubkey);
    add_form_row(&iface_grid, 2, "Listen port:", &lbl_listen_port);
    add_form_row(&iface_grid, 3, "Addresses:", &lbl_address);
    add_form_row(&iface_grid, 4, "DNS servers:", &lbl_dns);

    let btn_toggles_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let btn_toggle = gtk::Button::with_label("Activate");
    btn_toggle.set_sensitive(false);
    let btn_update_stats = gtk::Button::with_label("Update Stats");
    btn_update_stats.set_sensitive(false);
    btn_toggles_box.append(&btn_toggle);
    btn_toggles_box.append(&btn_update_stats);
    iface_grid.attach(&btn_toggles_box, 1, 5, 1, 1);

    interface_group.set_child(Some(&iface_grid));
    right_box.append(&interface_group);

    // Блок пира
    let peer_group = gtk::Frame::new(Some("Peer"));
    let peer_grid = gtk::Grid::new();
    peer_grid.set_row_spacing(6);
    peer_grid.set_column_spacing(12);
    peer_grid.set_margin_top(10);
    peer_grid.set_margin_bottom(10);
    peer_grid.set_margin_start(10);
    peer_grid.set_margin_end(10);

    let lbl_peer_pubkey = make_value_label("-");
    let lbl_allowed_ips = make_value_label("-");
    let lbl_endpoint = make_value_label("-");
    let lbl_keepalive = make_value_label("-");
    let lbl_latest_handshake = make_value_label("-");
    let lbl_transfer = make_value_label("-");

    add_form_row(&peer_grid, 0, "Public key:", &lbl_peer_pubkey);
    add_form_row(&peer_grid, 1, "Allowed IPs:", &lbl_allowed_ips);
    add_form_row(&peer_grid, 2, "Endpoint:", &lbl_endpoint);
    add_form_row(&peer_grid, 3, "Persistent keepalive:", &lbl_keepalive);
    add_form_row(&peer_grid, 4, "Latest handshake:", &lbl_latest_handshake);
    add_form_row(&peer_grid, 5, "Transfer:", &lbl_transfer);

    peer_group.set_child(Some(&peer_grid));
    right_box.append(&peer_group);

    // Распорка + кнопка About в правом нижнем углу
    let spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    right_box.append(&spacer);

    let bottom_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    bottom_box.set_halign(gtk::Align::End);
    let about_btn = gtk::Button::with_label("About");
    bottom_box.append(&about_btn);
    right_box.append(&bottom_box);

    main_box.append(&right_box);
    window.set_child(Some(&main_box));

    let state = Rc::new(AppState {
        window: window.clone(),
        config_dir,
        current_conf: RefCell::new(None),
        is_busy: Cell::new(false),
        tunnel_list: tunnel_list.clone(),
        import_btn: import_btn.clone(),
        edit_btn: edit_btn.clone(),
        del_btn: del_btn.clone(),
        interface_group,
        lbl_status,
        lbl_pubkey,
        lbl_listen_port,
        lbl_address,
        lbl_dns,
        btn_toggle: btn_toggle.clone(),
        btn_update_stats: btn_update_stats.clone(),
        lbl_peer_pubkey,
        lbl_allowed_ips,
        lbl_endpoint,
        lbl_keepalive,
        lbl_latest_handshake,
        lbl_transfer,
    });

    {
        let st = state.clone();
        tunnel_list.connect_row_selected(move |_, row| {
            on_tunnel_selected(&st, row);
        });
    }
    {
        let st = state.clone();
        import_btn.connect_clicked(move |_| import_config(st.clone()));
    }
    {
        let st = state.clone();
        edit_btn.connect_clicked(move |_| open_edit_dialog(st.clone()));
    }
    {
        let st = state.clone();
        del_btn.connect_clicked(move |_| del_tunnel(st.clone()));
    }
    {
        let st = state.clone();
        btn_toggle.connect_clicked(move |_| toggle_tunnel(st.clone()));
    }
    {
        let st = state.clone();
        btn_update_stats.connect_clicked(move |_| update_stats_manual(st.clone()));
    }
    {
        let win = window.clone();
        about_btn.connect_clicked(move |_| open_about_dialog(&win));
    }

    refresh_tunnels(&state);

    // --- Системный трей и фоновая работа ---
    let hold_guard = Rc::new(RefCell::new(Some(app.hold())));
    let (tray_tx, tray_rx) = async_channel::unbounded::<TrayCommand>();

    let tray_icons = load_embedded_tray_icon().into_iter().collect();
    let tray = AmneziaTray {
        tx: tray_tx,
        icons: tray_icons,
    };

    let tray_handle = match tray.spawn() {
        Ok(handle) => Rc::new(RefCell::new(Some(handle))),
        Err(e) => {
            eprintln!("Warning: tray icon unavailable ({e})");
            Rc::new(RefCell::new(None))
        }
    };

    {
        let app_clone = app.clone();
        let win_weak = window.downgrade();
        let hold_clone = hold_guard.clone();
        let tray_clone = tray_handle.clone();
        glib::spawn_future_local(async move {
            while let Ok(cmd) = tray_rx.recv().await {
                match cmd {
                    TrayCommand::Show => {
                        if let Some(win) = win_weak.upgrade() {
                            win.set_visible(true);
                            win.present();
                        }
                    }
                    TrayCommand::Quit => {
                        if let Some(handle) = tray_clone.borrow_mut().take() {
                            handle.shutdown().wait();
                        }
                        hold_clone.borrow_mut().take();
                        if let Some(win) = win_weak.upgrade() {
                            win.destroy();
                        }
                        app_clone.quit();
                        break;
                    }
                }
            }
        });
    }

    {
        let hold_clone = hold_guard.clone();
        let tray_clone = tray_handle.clone();

        window.connect_close_request(move |win| {
            if tray_clone.borrow().is_some() {
                win.set_visible(false);
                std::thread::spawn(move || {
                    let _ = Notification::new()
                        .summary("AmneziaWG")
                        .body("Application running in background")
                        .icon("amneziawg-gui")
                        .timeout(Timeout::Milliseconds(2000))
                        .show();
                });
                glib::Propagation::Stop
            } else {
                hold_clone.borrow_mut().take();
                glib::Propagation::Proceed
            }
        });
    }

    window.present();
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.amneziawg.gui")
        .build();
    app.connect_activate(build_ui);
    app.run()
}