//! Native desktop system tray integration powered by KSNI (StatusNotifierItem protocol).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use gio::prelude::ApplicationExt;
use glib::object::Cast;
use gtk4::prelude::{GtkApplicationExt, GtkWindowExt, WidgetExt};
use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, SubMenu};
use ksni::{Handle, ToolTip, Tray, TrayMethods};
use tracing::{error, info, warn};

use gihomo_app::{AppEvent, AppService};
use gihomo_core::Subscription;

const SNI_WATCHER_BUS_NAME: &str = "org.kde.StatusNotifierWatcher";
const APP_ICON_SVG: &str = "art.artforge.Gihomo.svg";
const SYSTEM_SCALABLE_ICON_DIR: &str = "/usr/share/icons/hicolor/scalable/apps";

static SNI_AVAILABLE: AtomicBool = AtomicBool::new(false);
static SNI_MONITOR_STARTED: AtomicBool = AtomicBool::new(false);

/// Returns whether a StatusNotifierItem host (`org.kde.StatusNotifierWatcher`) is currently active.
#[must_use]
pub fn is_tray_available() -> bool {
    SNI_AVAILABLE.load(Ordering::SeqCst)
}

/// Returns whether closing the main window should hide to tray instead of quitting.
#[must_use]
pub fn should_hide_on_close(close_to_tray: bool, tray_available: bool) -> bool {
    close_to_tray && tray_available
}

/// Watches `org.kde.StatusNotifierWatcher` on the session D-Bus to track real tray availability.
///
/// On stock GNOME Shell without an AppIndicator/SNI extension, this stays `false` so closing
/// the main window quits cleanly instead of hiding Gihomo with no visible recovery point.
pub fn start_sni_watcher_monitor() {
    if SNI_MONITOR_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let _watcher_id = gio::bus_watch_name(
        gio::BusType::Session,
        SNI_WATCHER_BUS_NAME,
        gio::BusNameWatcherFlags::NONE,
        |_conn, _name, owner| {
            info!(owner, "StatusNotifierWatcher appeared on session bus");
            SNI_AVAILABLE.store(true, Ordering::SeqCst);
        },
        |_conn, _name| {
            info!("StatusNotifierWatcher unavailable on session bus");
            SNI_AVAILABLE.store(false, Ordering::SeqCst);
        },
    );
}

fn candidate_scalable_icon_dirs(exe_path: Option<&Path>, data_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs_list = Vec::new();
    if let Some(exe_dir) = exe_path.and_then(Path::parent) {
        // Installed portable/tarball/AppImage layouts (`<prefix>/bin/gihomo` -> `<prefix>/share/...`)
        dirs_list.push(exe_dir.join("../share/icons/hicolor/scalable/apps"));
        // Cargo dev layout (`<repo>/target/{debug,release}/gihomo` -> `<repo>/data/...`)
        dirs_list.push(exe_dir.join("../../data/icons/hicolor/scalable/apps"));
    }
    if let Some(user_data) = data_dir {
        dirs_list.push(user_data.join("icons/hicolor/scalable/apps"));
    }
    dirs_list.push(PathBuf::from(SYSTEM_SCALABLE_ICON_DIR));
    dirs_list
}

/// Resolves GTK4 icon search paths relative to the executable and XDG data directories
/// rather than relying on the process current working directory.
#[must_use]
pub fn resolve_icon_search_paths() -> Vec<PathBuf> {
    let exe_path = std::env::current_exe().ok();
    let mut search_paths = Vec::new();
    if let Some(exe_dir) = exe_path.as_deref().and_then(Path::parent) {
        for candidate in [
            exe_dir.join("../../data/icons"),
            exe_dir.join("../../data/icons/hicolor/scalable/apps"),
            exe_dir.join("../share/icons"),
            exe_dir.join("../share/icons/hicolor/scalable/apps"),
        ] {
            if candidate.is_dir() {
                if let Ok(abs) = candidate.canonicalize() {
                    search_paths.push(abs);
                }
            }
        }
    }
    search_paths
}

fn resolve_tray_icon_theme_path() -> String {
    let exe_path = std::env::current_exe().ok();
    let data_dir = dirs::data_dir();
    for dir in candidate_scalable_icon_dirs(exe_path.as_deref(), data_dir.as_deref()) {
        if dir.join(APP_ICON_SVG).is_file() {
            if let Ok(abs) = dir.canonicalize() {
                return abs.to_string_lossy().to_string();
            }
            return dir.to_string_lossy().to_string();
        }
    }
    SYSTEM_SCALABLE_ICON_DIR.to_string()
}

fn present_main_window() {
    glib::idle_add_once(|| {
        if let Some(app) = gio::Application::default() {
            if let Some(gtk_app) = app.downcast_ref::<gtk4::Application>() {
                if let Some(win) = gtk_app.windows().first() {
                    win.set_visible(true);
                    win.present();
                    if let Some(main_win) = win.downcast_ref::<crate::window::MainWindow>() {
                        main_win.resync_runtime_state();
                    }
                    return;
                }
            }
            app.activate();
        }
    });
}

pub struct GihomoTray {
    pub proxy_enabled: bool,
    pub tun_enabled: bool,
    pub proxy_mode: String,
    pub kernel_error: bool,
    pub subscriptions: Vec<Subscription>,
    pub active_sub_id: Option<String>,
    service: AppService,
}

/// Visual status of the application system tray icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[must_use]
pub enum TrayIconState {
    /// Idle / direct mode without active proxy or TUN.
    #[default]
    Idle,
    /// System proxy is enabled and active.
    ProxyActive,
    /// TUN virtual interface mode is active.
    TunActive,
    /// Mihomo kernel reported an error state.
    KernelError,
}

impl TrayIconState {
    /// Constructs a `TrayIconState` based on proxy, TUN, and kernel health flags.
    pub fn from_flags(proxy_enabled: bool, tun_enabled: bool, kernel_error: bool) -> Self {
        if kernel_error {
            Self::KernelError
        } else if tun_enabled {
            Self::TunActive
        } else if proxy_enabled {
            Self::ProxyActive
        } else {
            Self::Idle
        }
    }

    /// Resolves the desktop theme icon identifier corresponding to this state.
    #[must_use]
    pub fn icon_name(&self) -> &'static str {
        match self {
            Self::KernelError => "art.artforge.Gihomo-red",
            Self::TunActive => "art.artforge.Gihomo-green",
            Self::ProxyActive => "art.artforge.Gihomo-blue",
            Self::Idle => "art.artforge.Gihomo-gray",
        }
    }
}

impl GihomoTray {
    /// Resolves icon name based on active operational flags.
    #[must_use]
    pub fn resolve_icon_name(
        proxy_enabled: bool,
        tun_enabled: bool,
        kernel_error: bool,
    ) -> &'static str {
        TrayIconState::from_flags(proxy_enabled, tun_enabled, kernel_error).icon_name()
    }
}

impl Tray for GihomoTray {
    fn id(&self) -> String {
        "art.artforge.Gihomo".to_string()
    }

    fn title(&self) -> String {
        crate::i18n::tr("app_name").to_string()
    }

    fn icon_name(&self) -> String {
        Self::resolve_icon_name(self.proxy_enabled, self.tun_enabled, self.kernel_error).to_string()
    }

    fn icon_theme_path(&self) -> String {
        resolve_tray_icon_theme_path()
    }

    fn tool_tip(&self) -> ToolTip {
        let proxy_status = if self.proxy_enabled {
            crate::i18n::tr("kernel_running")
        } else {
            crate::i18n::tr("kernel_stopped")
        };
        let tun_status = if self.tun_enabled {
            crate::i18n::tr("kernel_running")
        } else {
            crate::i18n::tr("kernel_stopped")
        };
        let active_sub_name = self
            .subscriptions
            .iter()
            .find(|s| self.active_sub_id.as_deref() == Some(&s.id) || s.is_active)
            .map(|s| s.name.as_str())
            .unwrap_or("-");
        let desc = format!(
            "{}: {} | {}: {} | {}: {} | {}: {}",
            crate::i18n::tr("tray_system_proxy"),
            proxy_status,
            crate::i18n::tr("tray_tun_mode"),
            tun_status,
            crate::i18n::tr("tray_proxy_mode"),
            self.proxy_mode,
            crate::i18n::tr("tray_active_subscription"),
            active_sub_name
        );
        ToolTip {
            title: crate::i18n::tr("app_name").to_string(),
            description: desc,
            icon_name: self.icon_name(),
            icon_pixmap: Vec::new(),
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        present_main_window();
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items = Vec::new();

        // 1. Show Main Window
        items.push(
            StandardItem::<Self> {
                label: crate::i18n::tr("tray_show_window").to_string(),
                activate: Box::new(|_| present_main_window()),
                ..Default::default()
            }
            .into(),
        );

        items.push(MenuItem::Separator);

        // 2. System Proxy Toggle (state updates reactively via AppEvent::ProxyStatusChanged)
        let current_proxy = self.proxy_enabled;
        items.push(
            CheckmarkItem::<Self> {
                label: crate::i18n::tr("tray_system_proxy").to_string(),
                checked: current_proxy,
                activate: Box::new(move |tray: &mut Self| {
                    let next = !current_proxy;
                    let svc = tray.service.clone();
                    tokio::task::spawn_blocking(move || {
                        if let Err(err) = svc.toggle_proxy(next) {
                            warn!("Tray toggle_proxy failed: {}", err);
                            svc.emit_event(AppEvent::ErrorOccurred(err.to_string()));
                        }
                    });
                }),
                ..Default::default()
            }
            .into(),
        );

        // 3. TUN Mode Toggle (state updates reactively via AppEvent::TunStatusChanged)
        let current_tun = self.tun_enabled;
        items.push(
            CheckmarkItem::<Self> {
                label: crate::i18n::tr("tray_tun_mode").to_string(),
                checked: current_tun,
                activate: Box::new(move |tray: &mut Self| {
                    let next = !current_tun;
                    let svc = tray.service.clone();
                    tokio::spawn(async move {
                        if let Err(err) = svc.set_tun(next).await {
                            warn!("Tray set_tun failed: {}", err);
                            svc.emit_event(AppEvent::ErrorOccurred(err.to_string()));
                        }
                    });
                }),
                ..Default::default()
            }
            .into(),
        );

        // 4. Proxy Mode Submenu (state updates reactively via AppEvent::ProxyModeChanged)
        let current_mode = self.proxy_mode.to_lowercase();
        let modes = [
            ("rule", "tray_mode_rule"),
            ("global", "tray_mode_global"),
            ("direct", "tray_mode_direct"),
        ];

        let mode_items: Vec<MenuItem<Self>> = modes
            .iter()
            .map(|(mode_val, label_key)| {
                let m = mode_val.to_string();
                let is_selected = current_mode == *mode_val;
                CheckmarkItem::<Self> {
                    label: crate::i18n::tr(label_key).to_string(),
                    checked: is_selected,
                    activate: Box::new(move |tray: &mut Self| {
                        let svc = tray.service.clone();
                        let target = m.clone();
                        tokio::spawn(async move {
                            if let Err(err) = svc.set_proxy_mode(&target).await {
                                warn!("Tray set_proxy_mode failed: {}", err);
                                svc.emit_event(AppEvent::ErrorOccurred(err.to_string()));
                            }
                        });
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect();

        items.push(
            SubMenu::<Self> {
                label: crate::i18n::tr("tray_proxy_mode").to_string(),
                submenu: mode_items,
                ..Default::default()
            }
            .into(),
        );

        // 5. Subscription Switch Submenu (state updates reactively via AppEvent::ActiveSubscriptionChanged)
        let active_id = self.active_sub_id.clone();
        let sub_items: Vec<MenuItem<Self>> = if self.subscriptions.is_empty() {
            vec![StandardItem::<Self> {
                label: crate::i18n::tr("tray_no_subscriptions").to_string(),
                enabled: false,
                ..Default::default()
            }
            .into()]
        } else {
            self.subscriptions
                .iter()
                .map(|sub| {
                    let sub_id = sub.id.clone();
                    let is_active = active_id.as_deref() == Some(&sub.id) || sub.is_active;
                    CheckmarkItem::<Self> {
                        label: sub.name.clone(),
                        checked: is_active,
                        activate: Box::new(move |tray: &mut Self| {
                            let target_id = sub_id.clone();
                            let svc = tray.service.clone();
                            tokio::spawn(async move {
                                if let Err(err) = svc.activate_subscription(&target_id).await {
                                    warn!("Tray activate_subscription failed: {}", err);
                                    svc.emit_event(AppEvent::ErrorOccurred(err.to_string()));
                                }
                            });
                        }),
                        ..Default::default()
                    }
                    .into()
                })
                .collect()
        };

        items.push(
            SubMenu::<Self> {
                label: crate::i18n::tr("tray_subscriptions").to_string(),
                submenu: sub_items,
                ..Default::default()
            }
            .into(),
        );

        items.push(MenuItem::Separator);

        // 6. Quit
        items.push(
            StandardItem::<Self> {
                label: crate::i18n::tr("tray_quit").to_string(),
                activate: Box::new(|_| {
                    glib::idle_add_once(|| {
                        if let Some(app) = gio::Application::default() {
                            use gio::prelude::*;
                            app.quit();
                        }
                    });
                }),
                ..Default::default()
            }
            .into(),
        );

        items
    }
}

pub async fn start_tray(service: AppService) -> Option<Handle<GihomoTray>> {
    let proxy_enabled = service.is_proxy_enabled();
    let tun_enabled = service.is_tun_enabled();
    let proxy_mode = service
        .proxy_mode()
        .await
        .unwrap_or_else(|_| "rule".to_string());

    let subscriptions = service.subscriptions().await.unwrap_or_default();
    let active_sub_id = service.active_subscription().await.map(|s| s.id);

    let tray = GihomoTray {
        proxy_enabled,
        tun_enabled,
        proxy_mode,
        kernel_error: false,
        subscriptions,
        active_sub_id,
        service: service.clone(),
    };

    match tray.assume_sni_available(true).spawn().await {
        Ok(handle) => {
            info!("System tray service registered successfully via D-Bus SNI");

            // Background event sync for Proxy/TUN/Mode/Kernel/Subscription changes
            let mut rx = service.event_receiver();
            let handle_clone = handle.clone();
            tokio::spawn(async move {
                loop {
                    match rx.recv().await {
                        Ok(event) => match event {
                            AppEvent::ProxyStatusChanged(enabled) => {
                                let _ = handle_clone
                                    .update(|t| {
                                        t.proxy_enabled = enabled;
                                    })
                                    .await;
                            }
                            AppEvent::TunStatusChanged(enabled) => {
                                let _ = handle_clone
                                    .update(|t| {
                                        t.tun_enabled = enabled;
                                    })
                                    .await;
                            }
                            AppEvent::ProxyModeChanged(mode) => {
                                let _ = handle_clone.update(|t| t.proxy_mode = mode).await;
                            }
                            AppEvent::KernelStatusChanged(status) => {
                                let is_err = matches!(status, gihomo_core::KernelStatus::Error(_));
                                let _ = handle_clone.update(|t| t.kernel_error = is_err).await;
                            }
                            AppEvent::SubscriptionsChanged(subs) => {
                                let _ = handle_clone
                                    .update(|t| {
                                        t.subscriptions = subs;
                                    })
                                    .await;
                            }
                            AppEvent::ActiveSubscriptionChanged(sub_opt) => {
                                let id = sub_opt.map(|s| s.id);
                                let _ = handle_clone
                                    .update(|t| {
                                        t.active_sub_id = id;
                                    })
                                    .await;
                            }
                            _ => {}
                        },
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    }
                }
            });

            // Re-render tray menu when application language changes
            let mut lang_rx = crate::i18n::language_change_receiver();
            let handle_for_lang = handle.clone();
            tokio::spawn(async move {
                while let Ok(()) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) =
                    lang_rx.recv().await
                {
                    let _ = handle_for_lang.update(|_| ()).await;
                }
            });

            Some(handle)
        }
        Err(e) => {
            error!("Failed to initialize system tray: {}", e);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tray_icon_name_resolution() {
        // 1. Idle / Off / Direct -> Gray
        assert_eq!(
            GihomoTray::resolve_icon_name(false, false, false),
            "art.artforge.Gihomo-gray"
        );

        // 2. System Proxy only -> Blue
        assert_eq!(
            GihomoTray::resolve_icon_name(true, false, false),
            "art.artforge.Gihomo-blue"
        );

        // 3. TUN Mode only -> Green
        assert_eq!(
            GihomoTray::resolve_icon_name(false, true, false),
            "art.artforge.Gihomo-green"
        );

        // 4. Both Proxy & TUN active -> Green (TUN takes precedence)
        assert_eq!(
            GihomoTray::resolve_icon_name(true, true, false),
            "art.artforge.Gihomo-green"
        );

        // 5. Error occurred -> Red (Highest priority)
        assert_eq!(
            GihomoTray::resolve_icon_name(true, true, true),
            "art.artforge.Gihomo-red"
        );
        assert_eq!(
            GihomoTray::resolve_icon_name(false, false, true),
            "art.artforge.Gihomo-red"
        );
    }

    #[test]
    fn test_should_hide_on_close_requires_available_tray() {
        assert!(should_hide_on_close(true, true));
        assert!(!should_hide_on_close(true, false));
        assert!(!should_hide_on_close(false, true));
        assert!(!should_hide_on_close(false, false));
    }

    #[test]
    fn test_candidate_scalable_icon_dirs_are_exe_relative_not_cwd() {
        let candidates = candidate_scalable_icon_dirs(
            Some(Path::new("/opt/gihomo/bin/gihomo")),
            Some(Path::new("/home/alice/.local/share")),
        );
        assert!(candidates
            .iter()
            .any(|p| p == Path::new("/opt/gihomo/bin/../share/icons/hicolor/scalable/apps")));
        assert!(candidates
            .iter()
            .any(|p| p == Path::new("/opt/gihomo/bin/../../data/icons/hicolor/scalable/apps")));
        assert!(candidates
            .iter()
            .any(|p| p == Path::new("/home/alice/.local/share/icons/hicolor/scalable/apps")));
        assert!(candidates
            .iter()
            .any(|p| p == Path::new("/usr/share/icons/hicolor/scalable/apps")));
        assert!(candidates.iter().all(|p| p.is_absolute()));
    }

    #[test]
    fn test_tray_icon_assets_exist() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let icon_dir = manifest_dir.join("../../data/icons/hicolor/scalable/apps");

        let expected_icons = [
            "art.artforge.Gihomo.svg",
            "art.artforge.Gihomo-blue.svg",
            "art.artforge.Gihomo-gray.svg",
            "art.artforge.Gihomo-green.svg",
            "art.artforge.Gihomo-red.svg",
        ];

        for icon in expected_icons {
            let path = icon_dir.join(icon);
            assert!(
                path.exists(),
                "Required tray icon asset does not exist: {:?}",
                path
            );
        }
    }
}
