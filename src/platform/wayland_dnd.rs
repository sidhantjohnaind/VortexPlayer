use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use eframe::egui;
use smithay_client_toolkit::data_device_manager::data_device::{DataDevice, DataDeviceHandler};
use smithay_client_toolkit::data_device_manager::data_offer::{DataOfferHandler, DragOffer};
use smithay_client_toolkit::data_device_manager::data_source::DataSourceHandler;
use smithay_client_toolkit::data_device_manager::{DataDeviceManagerState, WritePipe};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::{delegate_data_device, delegate_registry, delegate_seat, registry_handlers};
use wayland_client::backend::Backend;
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::wl_data_device::WlDataDevice;
use wayland_client::protocol::wl_data_device_manager::DndAction;
use wayland_client::protocol::wl_data_source::WlDataSource;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{Connection, QueueHandle};

static DROPPED_FILES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static STARTED: AtomicBool = AtomicBool::new(false);

/// Drain any file paths dropped onto the Wayland window since the last frame.
pub fn take_wayland_dropped_files() -> Vec<PathBuf> {
    if let Ok(mut q) = DROPPED_FILES.lock() {
        std::mem::take(&mut *q)
    } else {
        Vec::new()
    }
}

/// Start a background Wayland `wl_data_device` listener on the existing winit `wl_display`.
///
/// `winit 0.30` does not emit `WindowEvent::DroppedFile` on Wayland, so we attach
/// a `wl_data_device` to the foreign display to accept `text/uri-list` drops.
pub fn start_wayland_dnd(wl_display_ptr: usize, egui_ctx: egui::Context) {
    if wl_display_ptr == 0 {
        return;
    }
    if STARTED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    let spawn_res = std::thread::Builder::new()
        .name("vortex-wayland-dnd".to_string())
        .spawn(move || {
            let backend = unsafe { Backend::from_foreign_display(wl_display_ptr as *mut _) };
            let conn = Connection::from_backend(backend);
            let (globals, mut event_queue) = match registry_queue_init::<DndState>(&conn) {
                Ok(pair) => pair,
                Err(_) => {
                    STARTED.store(false, Ordering::SeqCst);
                    return;
                }
            };
            let qh = event_queue.handle();

            let data_device_manager = match DataDeviceManagerState::bind(&globals, &qh) {
                Ok(mgr) => mgr,
                Err(_) => {
                    STARTED.store(false, Ordering::SeqCst);
                    return;
                }
            };
            let seat_state = SeatState::new(&globals, &qh);

            let mut state = DndState {
                registry_state: RegistryState::new(&globals),
                seat_state,
                data_device_manager,
                data_devices: Vec::new(),
                active_offer: None,
                egui_ctx,
            };

            loop {
                if event_queue.blocking_dispatch(&mut state).is_err() {
                    STARTED.store(false, Ordering::SeqCst);
                    break;
                }
            }
        });
    if spawn_res.is_err() {
        STARTED.store(false, Ordering::SeqCst);
    }
}

struct DndState {
    registry_state: RegistryState,
    seat_state: SeatState,
    data_device_manager: DataDeviceManagerState,
    data_devices: Vec<(WlSeat, DataDevice)>,
    active_offer: Option<(DragOffer, String)>,
    egui_ctx: egui::Context,
}

impl DndState {
    fn find_drag_offer(&self, wl_dd: &WlDataDevice) -> Option<DragOffer> {
        self.data_devices
            .iter()
            .find(|(_, dd)| dd.inner() == wl_dd)
            .and_then(|(_, dd)| dd.data().drag_offer())
    }

    fn accept_offer(&mut self, wl_dd: &WlDataDevice) {
        let Some(offer) = self.find_drag_offer(wl_dd) else {
            return;
        };
        let chosen_mime = offer.with_mime_types(|mimes| {
            for preferred in ["text/uri-list", "text/plain;charset=utf-8", "text/plain"] {
                if mimes.iter().any(|m| m == preferred) {
                    return Some(preferred.to_string());
                }
            }
            None
        });
        offer.accept_mime_type(offer.serial, chosen_mime.clone());
        if chosen_mime.is_some() {
            offer.set_actions(DndAction::Copy | DndAction::Move, DndAction::Copy);
        } else {
            offer.set_actions(DndAction::empty(), DndAction::empty());
        }
        if let Some(mime) = chosen_mime {
            self.active_offer = Some((offer, mime));
        } else {
            self.active_offer = None;
        }
    }
}

impl SeatHandler for DndState {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _conn: &Connection, qh: &QueueHandle<Self>, seat: WlSeat) {
        let dd = self.data_device_manager.get_data_device(qh, &seat);
        self.data_devices.push((seat, dd));
    }

    fn new_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: WlSeat,
        _capability: Capability,
    ) {
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: WlSeat,
        _capability: Capability,
    ) {
    }

    fn remove_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, seat: WlSeat) {
        self.data_devices.retain(|(s, _)| s != &seat);
    }
}

impl DataDeviceHandler for DndState {
    fn enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        data_device: &WlDataDevice,
        _x: f64,
        _y: f64,
        _wl_surface: &WlSurface,
    ) {
        self.accept_offer(data_device);
    }

    fn leave(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _data_device: &WlDataDevice) {
        self.active_offer = None;
    }

    fn motion(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        data_device: &WlDataDevice,
        _x: f64,
        _y: f64,
    ) {
        self.accept_offer(data_device);
    }

    fn selection(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _data_device: &WlDataDevice) {}

    fn drop_performed(
        &mut self,
        conn: &Connection,
        _qh: &QueueHandle<Self>,
        _data_device: &WlDataDevice,
    ) {
        // Only accept offers whose MIME type was explicitly negotiated in accept_offer.
        let Some((offer, mime)) = self.active_offer.take() else {
            return;
        };

        let pipe = match offer.receive(mime) {
            Ok(p) => p,
            Err(_) => {
                offer.finish();
                offer.destroy();
                let _ = conn.flush();
                return;
            }
        };
        let _ = conn.flush();

        // Read the dropped URI payload on a helper thread with a bounded timeout,
        // while keeping all Wayland object calls (`finish`, `destroy`, `flush`)
        // strictly on this dedicated Wayland event-loop thread.
        let (tx, rx) = std::sync::mpsc::sync_channel::<Option<String>>(1);
        std::thread::spawn(move || {
            let mut pipe = pipe;
            let mut buf = String::new();
            let read_ok = pipe.by_ref().take(1024 * 1024).read_to_string(&mut buf).is_ok();
            let _ = tx.send(if read_ok { Some(buf) } else { None });
        });

        let maybe_buf = rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .ok()
            .flatten();
        offer.finish();
        offer.destroy();
        let _ = conn.flush();

        if let Some(buf) = maybe_buf {
            let paths = parse_uri_list(&buf);
            if !paths.is_empty() {
                if let Ok(mut q) = DROPPED_FILES.lock() {
                    q.extend(paths);
                }
                self.egui_ctx.request_repaint();
            }
        }
    }
}

impl DataSourceHandler for DndState {
    fn accept_mime(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &WlDataSource,
        _mime: Option<String>,
    ) {
    }

    fn send_request(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &WlDataSource,
        _mime: String,
        _write_pipe: WritePipe,
    ) {
    }

    fn cancelled(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _source: &WlDataSource) {}

    fn dnd_dropped(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _source: &WlDataSource) {}

    fn dnd_finished(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _source: &WlDataSource) {}

    fn action(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _source: &WlDataSource,
        _action: DndAction,
    ) {
    }
}

impl DataOfferHandler for DndState {
    fn source_actions(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _offer: &mut DragOffer,
        _actions: DndAction,
    ) {
    }

    fn selected_action(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _offer: &mut DragOffer,
        _actions: DndAction,
    ) {
    }
}

impl ProvidesRegistryState for DndState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![SeatState];
}

delegate_registry!(DndState);
delegate_seat!(DndState);
delegate_data_device!(DndState);

/// Parse a `text/uri-list` or newline-separated path payload into local `PathBuf`s.
pub fn parse_uri_list(raw: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(path) = uri_to_path(trimmed) {
            out.push(path);
        } else if trimmed.starts_with('/') {
            out.push(PathBuf::from(trimmed));
        }
    }
    out
}

fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let raw_path = if let Some(after_host) = rest.strip_prefix("localhost") {
        after_host
    } else if rest.starts_with('/') {
        rest
    } else {
        return None;
    };
    let bytes = percent_decode_bytes(raw_path)?;
    if bytes.is_empty() {
        return None;
    }
    #[cfg(unix)]
    {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;
        Some(PathBuf::from(OsString::from_vec(bytes)))
    }
    #[cfg(not(unix))]
    {
        Some(PathBuf::from(String::from_utf8_lossy(&bytes).into_owned()))
    }
}

fn percent_decode_bytes(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                let decoded = (h << 4) | l;
                if decoded == 0 {
                    return None;
                }
                out.push(decoded);
                i += 3;
                continue;
            }
        }
        if bytes[i] == 0 {
            return None;
        }
        out.push(bytes[i]);
        i += 1;
    }
    Some(out)
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
