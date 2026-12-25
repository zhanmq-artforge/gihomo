//! Main entry point for the Gihomo GTK4 / Libadwaita desktop application.

use gio::prelude::{ApplicationExt, ApplicationExtManual};
use tracing::{info, warn};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

use gihomo_app::AppService;
use gihomo_ui::{ExitCode, GihomoApplication, APPLICATION_ID};

fn default_log_filter() -> &'static str {
    if cfg!(debug_assertions) {
        "gihomo=debug,gihomo_ui=debug,gihomo_app=debug,gihomo_infra=debug,info"
    } else {
        "gihomo=info,gihomo_ui=info,gihomo_app=info,gihomo_infra=info,warn"
    }
}

fn normalize_startup_ports(mixed_port: u16, controller_port: u16) -> (u16, u16) {
    let default_mixed = gihomo_ui::i18n::DEFAULT_MIXED_PORT;
    let default_controller = gihomo_ui::i18n::DEFAULT_CONTROLLER_PORT;

    let mixed = if mixed_port == 0 {
        warn!(
            "Configured mixed_port is 0; falling back to {}",
            default_mixed
        );
        default_mixed
    } else {
        mixed_port
    };
    let controller = if controller_port == 0 || controller_port == mixed {
        let fallback = if default_controller == mixed {
            default_controller.saturating_add(1)
        } else {
            default_controller
        };
        warn!(
            mixed_port = mixed,
            controller_port = controller_port,
            fallback = fallback,
            "Invalid controller_port configuration; falling back"
        );
        fallback
    } else {
        controller_port
    };
    (mixed, controller)
}

fn init_logging() {
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_log_filter()));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn main() -> ExitCode {
    let mut raw_args = std::env::args_os().skip(1);
    if let Some(first) = raw_args.next() {
        if first == gihomo_app::SUPERVISOR_FLAG {
            let Some(kernel_bin) = raw_args.next().map(std::path::PathBuf::from) else {
                eprintln!(
                    "Usage: gihomo {} <kernel-bin> [args...]",
                    gihomo_app::SUPERVISOR_FLAG
                );
                return ExitCode::FAILURE;
            };
            let kernel_args: Vec<std::ffi::OsString> = raw_args.collect();
            let rt = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("Failed to initialize supervisor runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            return match rt.block_on(gihomo_app::run_kernel_supervisor(kernel_bin, kernel_args)) {
                Ok(code) => ExitCode::from(code.clamp(0, u8::MAX as i32)),
                Err(e) => {
                    eprintln!("Kernel supervisor error: {e}");
                    ExitCode::FAILURE
                }
            };
        }
    }

    init_logging();

    info!(
        app_name = "Gihomo",
        app_id = APPLICATION_ID,
        version = env!("CARGO_PKG_VERSION"),
        "Starting Gihomo - Modern Native Mihomo Client"
    );

    // Initialize multi-threaded Tokio runtime with 2 worker threads to minimize OS thread
    // stack overhead and allocator arena fragmentation.
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("Failed to initialize Tokio runtime");
    let _guard = rt.enter();

    gihomo_ui::i18n::preload_config();
    let app = GihomoApplication::new();

    // Register with D-Bus to determine if we are the primary instance or a remote (secondary) instance
    if let Err(e) = app.register(gio::Cancellable::NONE) {
        warn!("Failed to register application on D-Bus: {}", e);
    }

    if app.is_remote() {
        info!("Running as secondary instance, forwarding activation to primary instance");
        return app.run();
    }

    // --- Below is ONLY executed by the Primary Instance ---

    let (mixed_port, controller_port) = normalize_startup_ports(
        gihomo_ui::i18n::mixed_port_config(),
        gihomo_ui::i18n::controller_port_config(),
    );
    let custom_kernel_path = {
        let raw = gihomo_ui::i18n::custom_kernel_path_config();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(std::path::PathBuf::from(trimmed))
        }
    };

    // Create a persistent local-only controller secret before starting background tasks.
    let service = rt
        .block_on(AppService::new_with_kernel_path(
            mixed_port,
            controller_port,
            custom_kernel_path,
        ))
        .expect("Failed to initialize application service");

    // Initialize environment & background tasks
    let svc_clone = service.clone();
    rt.block_on(async move {
        svc_clone.init().await;
    });

    app.set_service(service.clone());

    // Listen for Unix SIGINT (Ctrl+C) and SIGTERM to initiate graceful shutdown
    tokio::spawn(async move {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigint = signal(SignalKind::interrupt()).ok();
        let mut sigterm = signal(SignalKind::terminate()).ok();

        tokio::select! {
            _ = async {
                if let Some(s) = sigint.as_mut() {
                    s.recv().await
                } else {
                    std::future::pending().await
                }
            } => {
                info!("Received SIGINT (Ctrl+C), initiating graceful shutdown");
            }
            _ = async {
                if let Some(s) = sigterm.as_mut() {
                    s.recv().await
                } else {
                    std::future::pending().await
                }
            } => {
                info!("Received SIGTERM, initiating graceful shutdown");
            }
        }

        glib::idle_add_once(|| {
            if let Some(app) = gio::Application::default() {
                app.quit();
            }
        });
    });

    let status = app.run();
    info!(exit_code = ?status, "Gihomo primary instance terminated gracefully");
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_log_filter_matches_build_profile() {
        let filter = default_log_filter();
        if cfg!(debug_assertions) {
            assert!(filter.contains("gihomo=debug"));
        } else {
            assert!(filter.contains("gihomo=info"));
            assert!(!filter.contains("=debug"));
        }
    }

    #[test]
    fn test_normalize_startup_ports() {
        assert_eq!(normalize_startup_ports(7891, 9091), (7891, 9091));
        assert_eq!(
            normalize_startup_ports(0, 9090),
            (
                gihomo_ui::i18n::DEFAULT_MIXED_PORT,
                gihomo_ui::i18n::DEFAULT_CONTROLLER_PORT
            )
        );
        assert_eq!(
            normalize_startup_ports(7890, 0),
            (7890, gihomo_ui::i18n::DEFAULT_CONTROLLER_PORT)
        );
        assert_eq!(
            normalize_startup_ports(9090, 9090),
            (9090, gihomo_ui::i18n::DEFAULT_CONTROLLER_PORT + 1)
        );
    }
}
