//! GNOME GSettings system proxy manager running on an event-driven GLib MainLoop thread.

use std::sync::mpsc::{self, SyncSender};

use gio::prelude::*;
use glib::GString;
use tracing::{debug, info, warn};

use crate::error::InfraError;

const DEFAULT_IGNORE_HOSTS: &[&str] = &[
    "localhost",
    "127.0.0.0/8",
    "::1",
    "10.0.0.0/8",
    "172.16.0.0/12",
    "192.168.0.0/16",
    "*.local",
];

enum ProxyCommand {
    IsEnabled(SyncSender<bool>),
    Enable(String, u16, SyncSender<Result<(), String>>),
    Disable(SyncSender<Result<(), String>>),
    Connect(Box<dyn Fn(bool) + Send>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProxySnapshot {
    mode: String,
    use_same_proxy: bool,
    ignore_hosts: Vec<String>,
    http_host: String,
    http_port: i32,
    http_enabled: bool,
    https_host: String,
    https_port: i32,
    socks_host: String,
    socks_port: i32,
}

fn merge_ignore_hosts(existing: &[String]) -> Vec<String> {
    let mut merged = Vec::with_capacity(existing.len() + DEFAULT_IGNORE_HOSTS.len());
    for entry in existing {
        if !merged.iter().any(|item| item == entry) {
            merged.push(entry.clone());
        }
    }
    for &default in DEFAULT_IGNORE_HOSTS {
        if !merged.iter().any(|item| item == default) {
            merged.push(default.to_string());
        }
    }
    merged
}

fn should_capture_snapshot(snapshot: &ProxySnapshot, host: &str, port: u16) -> bool {
    !(snapshot.mode == "manual"
        && snapshot.http_enabled
        && snapshot.http_host == host
        && snapshot.http_port == port as i32)
}

pub struct SystemProxyManager {
    commands: async_channel::Sender<ProxyCommand>,
}

impl SystemProxyManager {
    pub fn new() -> Result<Self, InfraError> {
        let (commands, receiver) = async_channel::unbounded();
        std::thread::Builder::new()
            .name("gihomo-system-proxy".to_string())
            .spawn(move || run_proxy_worker(receiver))
            .map_err(InfraError::Io)?;
        Ok(Self { commands })
    }

    /// Check if GNOME system proxy mode is 'manual'
    pub fn is_enabled(&self) -> bool {
        let (reply, response) = mpsc::sync_channel(1);
        if self
            .commands
            .send_blocking(ProxyCommand::IsEnabled(reply))
            .is_err()
        {
            return false;
        }
        match response.recv() {
            Ok(enabled) => enabled,
            Err(error) => {
                warn!("System proxy worker did not respond: {}", error);
                false
            }
        }
    }

    /// Enable system proxy pointing to Mihomo's mixed port
    pub fn enable(&self, host: &str, port: u16) -> Result<(), InfraError> {
        info!("Enabling GNOME system proxy -> {}:{}", host, port);
        let (reply, response) = mpsc::sync_channel(1);
        self.commands
            .send_blocking(ProxyCommand::Enable(host.to_string(), port, reply))
            .map_err(|_| InfraError::GSettings("Proxy worker is unavailable".to_string()))?;
        response
            .recv()
            .map_err(|_| InfraError::GSettings("Proxy worker stopped unexpectedly".to_string()))?
            .map_err(InfraError::GSettings)
    }

    /// Disable system proxy, restoring the previous GNOME proxy snapshot when available.
    pub fn disable(&self) -> Result<(), InfraError> {
        info!("Disabling GNOME system proxy");
        let (reply, response) = mpsc::sync_channel(1);
        self.commands
            .send_blocking(ProxyCommand::Disable(reply))
            .map_err(|_| InfraError::GSettings("Proxy worker is unavailable".to_string()))?;
        response
            .recv()
            .map_err(|_| InfraError::GSettings("Proxy worker stopped unexpectedly".to_string()))?
            .map_err(InfraError::GSettings)
    }

    /// Connect to GNOME proxy mode change signal to update UI reactively
    pub fn connect_mode_changed<F: Fn(bool) + Send + 'static>(&self, callback: F) {
        let _ = self
            .commands
            .send_blocking(ProxyCommand::Connect(Box::new(callback)));
    }
}

struct GnomeProxySettings {
    proxy_settings: gio::Settings,
    http_settings: gio::Settings,
    https_settings: gio::Settings,
    socks_settings: gio::Settings,
    previous_snapshot: Option<ProxySnapshot>,
}

impl GnomeProxySettings {
    fn new() -> Self {
        Self {
            proxy_settings: gio::Settings::new("org.gnome.system.proxy"),
            http_settings: gio::Settings::new("org.gnome.system.proxy.http"),
            https_settings: gio::Settings::new("org.gnome.system.proxy.https"),
            socks_settings: gio::Settings::new("org.gnome.system.proxy.socks"),
            previous_snapshot: None,
        }
    }

    fn capture_snapshot(&self) -> ProxySnapshot {
        ProxySnapshot {
            mode: self.proxy_settings.string("mode").to_string(),
            use_same_proxy: self.proxy_settings.boolean("use-same-proxy"),
            ignore_hosts: self
                .proxy_settings
                .strv("ignore-hosts")
                .into_iter()
                .map(|s| s.to_string())
                .collect(),
            http_host: self.http_settings.string("host").to_string(),
            http_port: self.http_settings.int("port"),
            http_enabled: self.http_settings.boolean("enabled"),
            https_host: self.https_settings.string("host").to_string(),
            https_port: self.https_settings.int("port"),
            socks_host: self.socks_settings.string("host").to_string(),
            socks_port: self.socks_settings.int("port"),
        }
    }

    fn restore_snapshot(&self, snapshot: &ProxySnapshot) -> Result<(), String> {
        self.http_settings
            .set_string("host", &snapshot.http_host)
            .map_err(|e| format!("Failed to restore http host: {}", e))?;
        self.http_settings
            .set_int("port", snapshot.http_port)
            .map_err(|e| format!("Failed to restore http port: {}", e))?;
        self.http_settings
            .set_boolean("enabled", snapshot.http_enabled)
            .map_err(|e| format!("Failed to restore http enabled: {}", e))?;
        self.https_settings
            .set_string("host", &snapshot.https_host)
            .map_err(|e| format!("Failed to restore https host: {}", e))?;
        self.https_settings
            .set_int("port", snapshot.https_port)
            .map_err(|e| format!("Failed to restore https port: {}", e))?;
        self.socks_settings
            .set_string("host", &snapshot.socks_host)
            .map_err(|e| format!("Failed to restore socks host: {}", e))?;
        self.socks_settings
            .set_int("port", snapshot.socks_port)
            .map_err(|e| format!("Failed to restore socks port: {}", e))?;
        let ignore_refs: Vec<&str> = snapshot.ignore_hosts.iter().map(String::as_str).collect();
        self.proxy_settings
            .set_strv("ignore-hosts", ignore_refs)
            .map_err(|e| format!("Failed to restore ignore-hosts: {}", e))?;
        self.proxy_settings
            .set_boolean("use-same-proxy", snapshot.use_same_proxy)
            .map_err(|e| format!("Failed to restore use-same-proxy: {}", e))?;
        self.proxy_settings
            .set_string("mode", &snapshot.mode)
            .map_err(|e| format!("Failed to restore proxy mode: {}", e))?;
        gio::Settings::sync();
        Ok(())
    }

    fn is_enabled(&self) -> bool {
        let mode: GString = self.proxy_settings.string("mode");
        mode.as_str() == "manual"
    }

    fn enable(&mut self, host: &str, port: u16) -> Result<(), String> {
        let current = self.capture_snapshot();
        if self.previous_snapshot.is_none() && should_capture_snapshot(&current, host, port) {
            self.previous_snapshot = Some(current.clone());
        }

        let merged_ignore = merge_ignore_hosts(&current.ignore_hosts);
        let ignore_refs: Vec<&str> = merged_ignore.iter().map(String::as_str).collect();

        // Write protocol-specific entries explicitly with `use-same-proxy = false` so
        // GTK/GLib, Chromium, Qt, and CLI clients all route through Mihomo's mixed-port
        // cleanly without protocol mismatch between HTTP and SOCKS5.
        self.proxy_settings
            .set_boolean("use-same-proxy", false)
            .map_err(|e| format!("Failed to set use-same-proxy: {}", e))?;
        self.proxy_settings
            .set_strv("ignore-hosts", ignore_refs)
            .map_err(|e| format!("Failed to set ignore-hosts: {}", e))?;
        self.http_settings
            .set_string("host", host)
            .map_err(|e| format!("Failed to set http host: {}", e))?;
        self.http_settings
            .set_int("port", port as i32)
            .map_err(|e| format!("Failed to set http port: {}", e))?;
        self.http_settings
            .set_boolean("enabled", true)
            .map_err(|e| format!("Failed to enable http: {}", e))?;
        self.https_settings
            .set_string("host", host)
            .map_err(|e| format!("Failed to set https host: {}", e))?;
        self.https_settings
            .set_int("port", port as i32)
            .map_err(|e| format!("Failed to set https port: {}", e))?;
        self.socks_settings
            .set_string("host", host)
            .map_err(|e| format!("Failed to set socks host: {}", e))?;
        self.socks_settings
            .set_int("port", port as i32)
            .map_err(|e| format!("Failed to set socks port: {}", e))?;
        self.proxy_settings
            .set_string("mode", "manual")
            .map_err(|e| format!("Failed to set proxy mode to manual: {}", e))?;

        gio::Settings::sync();
        Ok(())
    }

    fn disable(&mut self) -> Result<(), String> {
        let current_mode: GString = self.proxy_settings.string("mode");
        let snapshot = self.previous_snapshot.take();

        // Respect external changes made outside Gihomo (e.g., user switched to 'auto' or 'none').
        if current_mode.as_str() != "manual" {
            debug!(
                mode = %current_mode,
                "System proxy mode was changed externally; skipping override on disable"
            );
            return Ok(());
        }

        if let Some(prev) = snapshot {
            self.restore_snapshot(&prev)
        } else {
            self.proxy_settings
                .set_string("mode", "none")
                .map_err(|e| format!("Failed to set proxy mode to none: {}", e))?;
            gio::Settings::sync();
            Ok(())
        }
    }

    fn connect_mode_changed<F: Fn(bool) + 'static>(&self, callback: F) {
        self.proxy_settings
            .connect_changed(Some("mode"), move |settings, _| {
                let mode: GString = settings.string("mode");
                let enabled = mode.as_str() == "manual";
                debug!("System proxy mode changed externally to: {}", mode);
                callback(enabled);
            });
    }
}

fn run_proxy_worker(receiver: async_channel::Receiver<ProxyCommand>) {
    let context = glib::MainContext::new();
    let result = context.with_thread_default(|| {
        let main_loop = glib::MainLoop::new(Some(&context), false);
        let loop_clone = main_loop.clone();

        context.spawn_local(async move {
            let mut settings = GnomeProxySettings::new();
            while let Ok(command) = receiver.recv().await {
                match command {
                    ProxyCommand::IsEnabled(reply) => {
                        let _ = reply.send(settings.is_enabled());
                    }
                    ProxyCommand::Enable(host, port, reply) => {
                        let _ = reply.send(settings.enable(&host, port));
                    }
                    ProxyCommand::Disable(reply) => {
                        let _ = reply.send(settings.disable());
                    }
                    ProxyCommand::Connect(callback) => settings.connect_mode_changed(callback),
                }
            }
            loop_clone.quit();
        });

        main_loop.run();
    });
    if let Err(error) = result {
        tracing::error!("Failed to initialize proxy worker context: {}", error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_ignore_hosts_preserves_custom_and_deduplicates() {
        let existing = vec![
            "corp.internal".to_string(),
            "localhost".to_string(),
            "192.168.0.0/16".to_string(),
            "corp.internal".to_string(),
        ];
        let merged = merge_ignore_hosts(&existing);

        assert_eq!(merged[0], "corp.internal");
        assert_eq!(
            merged
                .iter()
                .filter(|h| h.as_str() == "corp.internal")
                .count(),
            1
        );
        for &default in DEFAULT_IGNORE_HOSTS {
            assert_eq!(
                merged.iter().filter(|h| h.as_str() == default).count(),
                1,
                "expected single entry for {default}"
            );
        }
    }

    #[test]
    fn test_should_capture_snapshot_skips_matching_gihomo_proxy() {
        let own = ProxySnapshot {
            mode: "manual".to_string(),
            use_same_proxy: false,
            ignore_hosts: vec![],
            http_host: "127.0.0.1".to_string(),
            http_port: 7890,
            http_enabled: true,
            https_host: "127.0.0.1".to_string(),
            https_port: 7890,
            socks_host: "127.0.0.1".to_string(),
            socks_port: 7890,
        };
        assert!(!should_capture_snapshot(&own, "127.0.0.1", 7890));

        let mut other = own.clone();
        other.http_port = 8080;
        assert!(should_capture_snapshot(&other, "127.0.0.1", 7890));

        let mut pac = own;
        pac.mode = "auto".to_string();
        assert!(should_capture_snapshot(&pac, "127.0.0.1", 7890));
    }
}
