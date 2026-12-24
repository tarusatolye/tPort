pub mod detect;
mod login;
mod popup_boyut;
pub mod ports;
mod state;

use ports::{Failure, PortDto};
use state::Settings;
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use sysinfo::System;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager as _, State};


struct AppState {
    sys: Mutex<System>,
    failures: Mutex<BTreeMap<u16, Failure>>,
    settings: Mutex<Settings>,
    /// Tepsi simgesi dikdörtgeni (fiziksel px): x, y, w, h
    tray_rect: Mutex<Option<(f64, f64, f64, f64)>>,
    last_hidden: Mutex<Option<Instant>>,
}

/// Süreç taraması ve bekleme arayüzü dondurmasın.
async fn arka<T: Send + 'static>(app: AppHandle, f: impl FnOnce(&AppState) -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || f(&app.state::<AppState>()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_ports(app: AppHandle) -> Result<Vec<PortDto>, String> {
    arka(app, |st| {
        let mut liste = ports::list(&mut st.sys.lock().unwrap())?;
        let mut hatalar = st.failures.lock().unwrap();
        hatalar.retain(|port, _| !liste.iter().any(|p| p.port == *port));
        liste.extend(hatalar.values().map(|f| f.dto.clone()));
        liste.sort_by_key(|p| p.port);
        Ok(liste)
    })
    .await
}

#[tauri::command]
async fn stop_port(app: AppHandle, port: u16, pid: u32) -> Result<(), String> {
    arka(app, move |st| ports::stop(&mut st.sys.lock().unwrap(), port, pid)).await
}

#[tauri::command]
async fn restart_port(app: AppHandle, port: u16, pid: u32) -> Result<(), String> {
    arka(app, move |st| {
        let log_dir = state::data_dir().join("log");
        let onceki = st.failures.lock().unwrap().get(&port).cloned();
        let sonuc = match onceki {
            Some(f) => f.retry(&log_dir),
            None => ports::restart(port, pid, &log_dir)?,
        };
        let mut hatalar = st.failures.lock().unwrap();
        match sonuc {
            Ok(()) => hatalar.remove(&port),
            Err(f) => hatalar.insert(port, f),
        };
        Ok(())
    })
    .await
}

#[tauri::command]
fn open_port(port: u16) -> Result<(), String> {
    ac(&format!("http://localhost:{port}"))
}

/// Hakkında bağlantıları; yalnız github.com ve tarus.tr.
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !(url.starts_with("https://github.com/") || url == "https://tarus.tr" || url.starts_with("https://tarus.tr/")) {
        return Err("url-not-allowed".into());
    }
    ac(&url)
}

fn ac(url: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: String,
    platform: &'static str,
    config_path: String,
}

#[tauri::command]
fn get_app_info(app: AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        platform: std::env::consts::OS,
        config_path: state::data_dir().join("config.json").display().to_string(),
    }
}

#[tauri::command]
fn get_settings(st: State<AppState>) -> Settings {
    st.settings.lock().unwrap().clone()
}

#[tauri::command]
fn update_settings(app: AppHandle, st: State<AppState>, settings: Settings) -> Settings {
    let onceki = std::mem::replace(&mut *st.settings.lock().unwrap(), settings.clone());
    if settings.start_at_login != onceki.start_at_login {
        login::set(settings.start_at_login);
    }
    state::save(&settings);
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), build_menu(&app, &settings.language)) {
        let _ = tray.set_menu(Some(menu));
    }
    let _ = app.emit("config-changed", ());
    settings
}

#[tauri::command]
fn resize_popup(app: AppHandle, height: f64) {
    if let Some(w) = app.get_webview_window("main") {
        popup_boyut::iste(&w, height);
        if w.is_visible().unwrap_or(false) {
            position_popup(&app);
        }
    }
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_window(&app, Some("ayarlar"));
}

fn position_popup(app: &AppHandle) {
    let Some(win) = app.get_webview_window("main") else { return };
    let rect = *app.state::<AppState>().tray_rect.lock().unwrap();
    let Ok(size) = win.outer_size() else { return };
    let (w, h) = (size.width as f64, size.height as f64);
    let scale = win.scale_factor().unwrap_or(1.0);
    let gap = 6.0 * scale;
    let (cx, cy, ty, th) = match rect {
        Some((x, y, rw, rh)) => (x + rw / 2.0, y + rh / 2.0, y, rh),
        None => {
            // Tepsi konumu bilinmiyor: birincil ekranın sağ alt köşesi
            let Ok(Some(mon)) = app.primary_monitor() else { return };
            let (p, s) = (mon.position(), mon.size());
            let alt = p.y as f64 + s.height as f64;
            (p.x as f64 + s.width as f64 - w / 2.0 - 12.0 * scale, alt - 1.0, alt - 48.0 * scale, 48.0 * scale)
        }
    };
    let mon = app.monitor_from_point(cx, cy).ok().flatten().or_else(|| app.primary_monitor().ok().flatten());
    let (mx, my, mw, mh) = match &mon {
        Some(m) => (m.position().x as f64, m.position().y as f64, m.size().width as f64, m.size().height as f64),
        None => (0.0, 0.0, 1920.0, 1080.0),
    };
    let x = (cx - w / 2.0).clamp(mx + 8.0 * scale, (mx + mw - w - 8.0 * scale).max(mx));
    // Tepsi alt yarıdaysa (Windows) pencere yukarı, üstteyse (macOS) aşağı açılır.
    let y = if cy > my + mh / 2.0 { ty - h - gap } else { ty + th + gap };
    let _ = win.set_position(tauri::PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

fn show_popup(app: &AppHandle) {
    let Some(win) = app.get_webview_window("main") else { return };
    // Önce tepsinin olduğu ekrana taşı (ölçek oraya göre belirlenir), sonra boyutu uygula ve yeniden hizala.
    position_popup(app);
    popup_boyut::uygula(&win);
    position_popup(app);
    let _ = win.show();
    let _ = win.set_focus();
}

fn toggle_popup(app: &AppHandle) {
    let Some(win) = app.get_webview_window("main") else { return };
    if win.is_visible().unwrap_or(false) {
        let _ = win.hide();
        return;
    }
    // Odak kaybıyla az önce kapandıysa aynı tıklamada yeniden açma
    let recent = app.state::<AppState>().last_hidden.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(300));
    if !recent {
        show_popup(app);
    }
}

/// Ayarlar/Hakkında penceresi; açılır pencere kapanır.
fn show_window(app: &AppHandle, page: Option<&str>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(w) = app.get_webview_window("pencere") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        if let Some(p) = page {
            let _ = w.emit("navigate", p.to_string());
        }
    }
}

/// Tepside uygulama logosu değil sade, tek renk çizgi simgesi: koyu görev çubuğunda beyaz, açıkta koyu.
#[cfg(not(target_os = "macos"))]
fn tepsi_simgesi() -> tauri::image::Image<'static> {
    let beyaz = tauri::include_image!("icons/tray.png");
    if !gorev_cubugu_acik() {
        return beyaz;
    }
    let mut px = beyaz.rgba().to_vec();
    for p in px.chunks_mut(4) {
        p[..3].fill(20);
    }
    tauri::image::Image::new_owned(px, beyaz.width(), beyaz.height())
}

#[cfg(target_os = "windows")]
fn gorev_cubugu_acik() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let mut deger: u32 = 0;
    let mut boy = std::mem::size_of::<u32>() as u32;
    let sonuc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut deger).cast()),
            Some(&mut boy),
        )
    };
    sonuc.is_ok() && deger == 1
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn gorev_cubugu_acik() -> bool {
    false
}

fn build_menu(app: &AppHandle, lang: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let (open, settings, quit) = if lang == "en" { ("Open", "Settings…", "Quit") } else { ("Aç", "Ayarlar…", "Çık") };
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "open", open, true, None::<&str>)?,
            &MenuItem::with_id(app, "settings", settings, true, None::<&str>)?,
            &MenuItem::with_id(app, "quit", quit, true, None::<&str>)?,
        ],
    )
}

pub fn run() {
    let settings = state::load();
    let lang = settings.language.clone();
    let start_at_login = settings.start_at_login;

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_popup(app)))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(AppState {
            sys: Mutex::new(System::new()),
            failures: Mutex::new(BTreeMap::new()),
            settings: Mutex::new(settings),
            tray_rect: Mutex::new(None),
            last_hidden: Mutex::new(None),
        })
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            // Güncelleme/yeniden kurulum Windows başlangıç kaydını silebiliyor: açılışta yeniden yaz.
            if cfg!(windows) && start_at_login {
                login::set(true);
            }

            #[cfg(target_os = "windows")]
            if let Some(w) = app.get_webview_window("main") {
                // Gölge kenarlıksız saydam pencerede beyaz çerçeve çiziyor; gölge kapanınca köşe
                // yuvarlaması da gittiği için DWM'den ayrıca istenir.
                let _ = w.set_shadow(false);
                if let Ok(hwnd) = w.hwnd() {
                    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
                    let kose = DWMWCP_ROUND;
                    unsafe {
                        let _ = DwmSetWindowAttribute(
                            windows::Win32::Foundation::HWND(hwnd.0 as _),
                            DWMWA_WINDOW_CORNER_PREFERENCE,
                            std::ptr::from_ref(&kose).cast(),
                            std::mem::size_of_val(&kose) as u32,
                        );
                    }
                }
            }

            if let Some(w) = app.get_webview_window("main") {
                #[cfg(target_os = "macos")]
                use tauri::window::EffectState;
                use tauri::window::{Effect, EffectsBuilder};
                #[cfg(target_os = "macos")]
                let _ = w.set_effects(EffectsBuilder::new().effect(Effect::Popover).state(EffectState::Active).radius(10.0).build());
                #[cfg(target_os = "windows")]
                if w.set_effects(EffectsBuilder::new().effect(Effect::Mica).build()).is_err() {
                    let _ = w.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).build());
                }
            }

            let menu = build_menu(app.handle(), &lang)?;
            let tray = TrayIconBuilder::with_id("main").menu(&menu).show_menu_on_left_click(false).tooltip("tPort");
            #[cfg(target_os = "macos")]
            let tray = tray.icon(tauri::include_image!("icons/tray.png")).icon_as_template(true);
            #[cfg(not(target_os = "macos"))]
            let tray = tray.icon(tepsi_simgesi());
            tray.on_menu_event(|app, event| match event.id.as_ref() {
                "open" => show_popup(app),
                "settings" => show_window(app, Some("ayarlar")),
                "quit" => app.exit(0),
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                let app = tray.app_handle();
                let scale = app.get_webview_window("main").and_then(|w| w.scale_factor().ok()).unwrap_or(1.0);
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                    let p = rect.position.to_physical::<f64>(scale);
                    let s = rect.size.to_physical::<f64>(scale);
                    *app.state::<AppState>().tray_rect.lock().unwrap() = Some((p.x, p.y, s.width, s.height));
                    toggle_popup(app);
                }
            })
            .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::Focused(false) if window.label() == "main" => {
                let _ = window.hide();
                *window.app_handle().state::<AppState>().last_hidden.lock().unwrap() = Some(Instant::now());
            }
            tauri::WindowEvent::ScaleFactorChanged { .. } if window.label() == "main" => {
                // Windows önerdiği boyutu bu olaydan sonra yazar: doğru boyut ardından, ayrı görevde uygulanır.
                let app = window.app_handle().clone();
                tauri::async_runtime::spawn(async move {
                    let Some(w) = app.get_webview_window("main") else { return };
                    popup_boyut::uygula(&w);
                    if w.is_visible().unwrap_or(false) {
                        position_popup(&app);
                    }
                });
            }
            tauri::WindowEvent::CloseRequested { api, .. } if window.label() == "pencere" => {
                api.prevent_close();
                let _ = window.hide();
                #[cfg(target_os = "macos")]
                let _ = window.app_handle().set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_ports, stop_port, restart_port, open_port, open_url, get_app_info, get_settings, update_settings,
            resize_popup, open_settings
        ])
        .build(tauri::generate_context!())
        .expect("error while building tPort");

    app.run(|_, _| {});
}
