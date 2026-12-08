// Virtual Stream Deck: an OpenDeck device plugin that shows the deck in a native (Tauri) window.
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
        Mutex,
    },
};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const ID: &str = "vd-1";

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    monitor: usize,
    fullscreen: bool,
    rows: u8,
    columns: u8,
    infobars: u8,
    infobar_top: bool,
    gap: u32,
    radius: u32,
    background: String,
    opacity: u8, // background opacity in percent
    autostart: bool,
    square: bool,
    widget: bool,    // borderless deck box on a transparent fullscreen window
    align: String,   // top, top-right, right, bottom-right, bottom, bottom-left, left, top-left, center
    margin: u32,
    width: u32,      // widget width, % of monitor width
}
impl Default for Settings {
    fn default() -> Self {
        Self { monitor: 0, fullscreen: true, rows: 4, columns: 5, infobars: 0, infobar_top: false, gap: 20, radius: 10, background: "#241f31".into(), opacity: 50, square: false, widget: true, align: "right".into(), margin: 20, width: 40, autostart: true }
    }
}

#[derive(Clone, Serialize)]
struct Deck {
    settings: Settings,
    images: HashMap<u8, String>,
    infobar_images: HashMap<u8, String>,
    brightness: u8,
    visible: bool,
}

struct Shared {
    deck: Mutex<Deck>,
    tx: UnboundedSender<String>,
    uuid: String,
    registered: AtomicBool,
    n: AtomicUsize, // window label counter: a destroyed label may not be free yet
}
impl Shared {
    fn send(&self, v: Value) {
        let _ = self.tx.send(v.to_string());
    }
}

fn register_msg(s: &Settings) -> Value {
    json!({"event":"registerDevice","payload":{"id":ID,"name":"Virtual Deck","rows":s.rows,"columns":s.columns,"encoders":0,"touchpoints":(if s.infobars>0{2}else{0}),"infobars":s.infobars,"type":7}})
}

fn push(app: &AppHandle) {
    let d = app.state::<Shared>().deck.lock().unwrap().clone();
    let _ = app.emit("deck", d);
}

fn sync_window(app: &AppHandle) {
    let app = app.clone();
    let a = app.clone();
    let _ = a.run_on_main_thread(move || {
        let st = app.state::<Shared>();
        for (l, w) in app.webview_windows() {
            if l.starts_with("deck") {
                let _ = w.destroy();
            }
        }
        let d = st.deck.lock().unwrap().clone();
        if !d.visible {
            return;
        }
        let s = &d.settings;
        let label = format!("deck{}", st.n.fetch_add(1, SeqCst));
        let Ok(w) = WebviewWindowBuilder::new(&app, label, WebviewUrl::App("index.html".into()))
            .title(if s.fullscreen { "VirtualDeck" } else { "VirtualDeck (window)" })
            .decorations(!s.fullscreen)
            .always_on_top(s.fullscreen)
            .skip_taskbar(s.fullscreen)
            .transparent(true)
            .focusable(false) // the deck must never steal focus from the app being controlled
            .inner_size(1024., 600.)
            .build()
        else {
            return;
        };
        let x11 = std::env::var("GDK_BACKEND").is_ok_and(|v| v == "x11");
        if s.fullscreen && s.widget && x11 {
            // a fullscreen window is opaque/unredirected on GNOME; an undecorated monitor-sized one keeps its alpha
            if let Some(m) = app.available_monitors().ok().and_then(|v| v.into_iter().nth(s.monitor)) {
                let _ = w.set_position(*m.position());
                let _ = w.set_size(*m.size());
            }
        } else if s.fullscreen {
            use gtk::prelude::*;
            if let Ok(gw) = w.gtk_window() {
                if let Some(scr) = GtkWindowExt::screen(&gw) {
                    gw.fullscreen_on_monitor(&scr, s.monitor as i32);
                }
            }
        }
    });
}

fn show_settings(app: &AppHandle) {
    let app = app.clone();
    let a = app.clone();
    let _ = a.run_on_main_thread(move || {
        if let Some(w) = app.get_webview_window("settings") {
            let _ = w.set_focus();
        } else {
            let _ = WebviewWindowBuilder::new(&app, "settings", WebviewUrl::App("settings.html".into()))
                .title("Virtual Deck Settings")
                .inner_size(440., 620.)
                .build();
        }
    });
}

// Register the device once settings are known (or after a timeout if OpenDeck never answers).
fn ensure_registered(app: &AppHandle) {
    let st = app.state::<Shared>();
    if st.registered.swap(true, SeqCst) {
        return;
    }
    let mut d = st.deck.lock().unwrap();
    st.send(register_msg(&d.settings));
    d.visible = d.settings.autostart;
    drop(d);
    sync_window(app);
    push(app);
}

fn handle(app: &AppHandle, text: &str) {
    let Ok(m) = serde_json::from_str::<Value>(text) else { return };
    let st = app.state::<Shared>();
    match m["event"].as_str().unwrap_or("") {
        "didReceiveGlobalSettings" => {
            if let Ok(s) = serde_json::from_value::<Settings>(m["payload"]["settings"].clone()) {
                if m["payload"]["settings"].as_object().is_some_and(|o| !o.is_empty()) {
                    st.deck.lock().unwrap().settings = s;
                }
            }
            ensure_registered(app);
        }
        "setImage" => {
            let mut g = st.deck.lock().unwrap();
            let d = &mut *g;
            match (m["controller"].as_str(), m["position"].as_u64(), m["image"].as_str()) {
                (_, None, _) => {
                    d.images.clear();
                    d.infobar_images.clear();
                }
                (c, Some(p), img) => {
                    let map = match c {
                        Some("Keypad") => &mut d.images,
                        Some("Infobar") => &mut d.infobar_images,
                        _ => return, // encoders etc. are not shown
                    };
                    match img {
                        Some(i) => map.insert(p as u8, i.into()),
                        None => map.remove(&(p as u8)),
                    };
                }
            }
            drop(g);
            push(app);
        }
        "setBrightness" => {
            st.deck.lock().unwrap().brightness = m["brightness"].as_u64().unwrap_or(100) as u8;
            push(app);
        }
        "showSettingsInterface" => show_settings(app),
        _ => {}
    }
}

// Widget mode: only the deck rectangle takes input; the rest of the transparent window is click-through.
#[tauri::command]
fn set_input_rect(app: AppHandle, x: i32, y: i32, w: i32, h: i32) {
    let a = app.clone();
    let _ = a.run_on_main_thread(move || {
        use gtk::prelude::*;
        for (l, win) in app.webview_windows() {
            if !l.starts_with("deck") {
                continue;
            }
            if let Some(gdk) = win.gtk_window().ok().and_then(|g| g.window()) {
                let r = if w <= 0 { None } else { Some(gtk::cairo::Region::create_rectangle(&gtk::cairo::RectangleInt::new(x, y, w, h))) };
                gdk.input_shape_combine_region(r.as_ref().unwrap_or(&gtk::cairo::Region::create()), 0, 0);
                if r.is_none() { gdk.input_shape_combine_region(&gtk::cairo::Region::create_rectangle(&gtk::cairo::RectangleInt::new(0, 0, 100000, 100000)), 0, 0); }
            }
        }
    });
}

#[tauri::command]
fn get_state(st: State<Shared>) -> Deck {
    st.deck.lock().unwrap().clone()
}

#[tauri::command]
fn key(pos: u8, down: bool, st: State<Shared>) {
    let ev = if down { "keyDown" } else { "keyUp" };
    st.send(json!({"event":ev,"payload":{"device":ID,"position":pos}}));
}

#[tauri::command]
fn monitors(app: AppHandle) -> Vec<String> {
    let v = app.available_monitors().unwrap_or_default();
    v.iter().enumerate().map(|(i, m)| format!("{i}: {} ({}x{})", m.name().map_or("?", |s| s.as_str()), m.size().width, m.size().height)).collect()
}

#[tauri::command]
fn save_settings(app: AppHandle, s: Settings, st: State<Shared>) {
    let mut d = st.deck.lock().unwrap();
    let resized = (d.settings.rows, d.settings.columns, d.settings.infobars) != (s.rows, s.columns, s.infobars);
    d.settings = s.clone();
    if resized {
        d.images.clear();
        d.infobar_images.clear();
        st.send(json!({"event":"deregisterDevice","payload":ID}));
        st.send(register_msg(&s));
    }
    st.send(json!({"event":"setGlobalSettings","context":st.uuid,"payload":s}));
    drop(d);
    sync_window(&app);
    push(&app);
}

#[tauri::command]
fn set_visible(app: AppHandle, visible: bool, st: State<Shared>) {
    st.deck.lock().unwrap().visible = visible;
    sync_window(&app);
    push(&app);
}

// KDE Wayland ignores GTK "accept focus", so the fullscreen deck needs a KWin rule (matched by its exact title)
// to avoid stealing keyboard focus. Idempotent; silently does nothing without KDE tools.
fn install_kwin_rule() {
    use std::process::Command;
    let rc = |g: &str, k: &str, v: Option<&str>| {
        let mut cmd = Command::new(if v.is_some() { "kwriteconfig6" } else { "kreadconfig6" });
        cmd.args(["--file", "kwinrulesrc", "--group", g, "--key", k]);
        if let Some(v) = v {
            cmd.arg(v);
        }
        cmd.output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
    };
    const R: &str = "virtualdeck-rule";
    for (k, v) in [("title", "VirtualDeck"), ("titlematch", "2"), ("acceptfocus", "false"), ("acceptfocusrule", "2"), ("above", "true"), ("aboverule", "2"), ("skiptaskbar", "true"), ("skiptaskbarrule", "2"), ("Description", "Virtual Deck")] {
        rc(R, k, Some(v));
    }
    let order = rc("General", "Order", None);
    if !order.split(',').any(|x| x == R) {
        rc("General", "Order", Some(&if order.is_empty() { R.to_string() } else { format!("{order},{R}") }));
    }
    let _ = Command::new("qdbus6").args(["org.kde.KWin", "/KWin", "reconfigure"]).status();
}

fn main() {
    // OpenDeck exports these WebKit workarounds to its plugins; with them a transparent window stops repainting
    // everything except the last-updated tile (the clock), so the grid vanishes.
    std::env::remove_var("WEBKIT_DISABLE_COMPOSITING_MODE");
    std::env::remove_var("WEBKIT_DISABLE_DMABUF_RENDERER");
    // GNOME/Wayland has no always-on-top, window positioning or reliable click-through for clients: run on XWayland.
    if std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("GNOME")) && std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11");
    }
    install_kwin_rule();
    let args: Vec<String> = std::env::args().collect();
    let arg = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned().unwrap_or_default();
    let (port, uuid, reg) = (arg("-port"), arg("-pluginUUID"), arg("-registerEvent"));
    let (tx, mut rx) = unbounded_channel::<String>();
    let shared = Shared {
        deck: Mutex::new(Deck { settings: Settings::default(), images: HashMap::new(), infobar_images: HashMap::new(), brightness: 100, visible: false }),
        tx,
        uuid: uuid.clone(),
        registered: AtomicBool::new(false),
        n: AtomicUsize::new(0),
    };
    tauri::Builder::default()
        .manage(shared)
        .invoke_handler(tauri::generate_handler![set_input_rect, get_state, key, monitors, save_settings, set_visible])
        .setup(move |app| {
            let h = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let Ok((ws, _)) = connect_async(format!("ws://127.0.0.1:{port}")).await else { return h.exit(1) };
                let (mut w, mut r) = ws.split();
                let st = h.state::<Shared>();
                st.send(json!({"event":reg,"uuid":uuid}));
                st.send(json!({"event":"getGlobalSettings","context":uuid}));
                tauri::async_runtime::spawn(async move {
                    while let Some(m) = rx.recv().await {
                        if w.send(Message::text(m)).await.is_err() {
                            break;
                        }
                    }
                });
                let h2 = h.clone();
                tauri::async_runtime::spawn(async move {
                    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                    ensure_registered(&h2);
                    // OpenDeck's UI may not be listening yet on a slow start (GNOME) and misses the first register.
                    // ponytail: fixed delay, raise it if the device still doesn't show.
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    let st = h2.state::<Shared>();
                    let s = st.deck.lock().unwrap().settings.clone();
                    st.send(register_msg(&s));
                });
                while let Some(Ok(m)) = r.next().await {
                    match m {
                        Message::Text(t) => handle(&h, t.as_str()),
                        Message::Close(_) => break,
                        _ => {} // ping/pong handled by tungstenite
                    }
                }
                h.exit(0); // OpenDeck went away
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("build")
        .run(|_, e| {
            if let RunEvent::ExitRequested { api, code: None, .. } = e {
                api.prevent_exit(); // windows come and go; only exit() ends the plugin
            }
        });
}
