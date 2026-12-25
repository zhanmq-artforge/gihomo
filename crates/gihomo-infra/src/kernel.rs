//! Mihomo kernel lifecycle management, process discovery, capabilities verification, and supervision.

use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use tokio::fs;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tracing::{debug, info, warn};

use gihomo_core::KernelStatus;

use crate::error::InfraError;
use crate::storage::{read_tail_lines, StorageManager};

pub const SUPERVISOR_FLAG: &str = "--supervise-kernel";
const TUN_HELPER_PATH: &str = "/usr/lib/gihomo/gihomo-tun-helper";
const TUN_CAPABILITIES: &str = "cap_net_admin,cap_net_bind_service=+ep";
const TAIL_LOG_MAX_CHUNK_BYTES: u64 = 64 * 1024;

static SUPERVISOR_STDIN_GUARD: LazyLock<Mutex<Option<tokio::process::ChildStdin>>> =
    LazyLock::new(|| Mutex::new(None));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PidRecord {
    pid: u32,
    starttime: Option<u64>,
}

impl PidRecord {
    fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let (pid_str, starttime) = match trimmed.split_once(':') {
            Some((p, s)) => (p.trim(), s.trim().parse::<u64>().ok()),
            None => (trimmed, None),
        };
        let pid = pid_str.parse::<u32>().ok()?;
        if pid == 0 || pid > i32::MAX as u32 {
            return None;
        }
        Some(Self { pid, starttime })
    }

    fn format(self) -> String {
        match self.starttime {
            Some(ts) => format!("{}:{}", self.pid, ts),
            None => self.pid.to_string(),
        }
    }
}

fn parse_proc_stat_starttime(stat_content: &str) -> Option<u64> {
    // `/proc/<pid>/stat` wraps `comm` in parentheses and `comm` itself may contain spaces or `)`.
    let after_comm = stat_content.rfind(')')?.checked_add(1)?;
    // Field 3 (`state`) is index 0 after `)`; field 22 (`starttime`) is index 19.
    stat_content
        .get(after_comm..)?
        .split_whitespace()
        .nth(19)?
        .parse()
        .ok()
}

fn read_proc_starttime(pid: u32) -> Option<u64> {
    let stat_path = format!("/proc/{pid}/stat");
    let content = std::fs::read_to_string(stat_path).ok()?;
    parse_proc_stat_starttime(&content)
}

fn is_expected_cmdline(cmdline_bytes: &[u8]) -> bool {
    cmdline_bytes
        .split(|&b| b == 0)
        .filter(|part| !part.is_empty())
        .any(|arg| {
            let text = String::from_utf8_lossy(arg);
            if text == SUPERVISOR_FLAG {
                return true;
            }
            Path::new(text.as_ref())
                .file_name()
                .and_then(|name| name.to_str())
                == Some("mihomo")
        })
}

fn verify_managed_process(pid: u32, expected_starttime: Option<u64>) -> bool {
    if pid == 0 || pid > i32::MAX as u32 {
        return false;
    }

    let proc_dir = PathBuf::from(format!("/proc/{pid}"));
    if !proc_dir.exists() {
        return false;
    }

    if let Some(expected) = expected_starttime {
        match read_proc_starttime(pid) {
            Some(actual) if actual == expected => {}
            _ => return false,
        }
    }

    if let Ok(cmdline) = std::fs::read(proc_dir.join("cmdline")) {
        if !cmdline.is_empty() {
            return is_expected_cmdline(&cmdline);
        }
    }

    // Fallback when cmdline is empty/unreadable (e.g. restricted procfs environments).
    if let Ok(exe) = std::fs::read_link(proc_dir.join("exe")) {
        if let Some(name) = exe.file_name().and_then(|n| n.to_str()) {
            let cleaned = name.strip_suffix(" (deleted)").unwrap_or(name);
            return cleaned == "mihomo";
        }
    }

    false
}

fn resolve_setcap_binary() -> PathBuf {
    for candidate in ["/usr/sbin/setcap", "/sbin/setcap", "/usr/bin/setcap"] {
        let path = Path::new(candidate);
        if path.is_file() {
            return path.to_path_buf();
        }
    }
    PathBuf::from("setcap")
}

/// Builds a shell-free `pkexec` command using direct argv execution.
fn build_tun_permission_command(canonical_kernel_path: &Path, helper_path: &Path) -> Command {
    let mut cmd = Command::new("pkexec");
    if helper_path.is_file() {
        cmd.arg(helper_path).arg(canonical_kernel_path);
    } else {
        cmd.arg(resolve_setcap_binary())
            .arg(TUN_CAPABILITIES)
            .arg(canonical_kernel_path);
    }
    cmd
}

fn send_signal_if_verified(record: PidRecord, signal: libc::c_int) -> bool {
    if !verify_managed_process(record.pid, record.starttime) {
        return false;
    }
    #[cfg(unix)]
    // SAFETY: `verify_managed_process` guaranteed `1 <= record.pid <= i32::MAX` and matched
    // the recorded `/proc/<pid>/stat` start time and process command line/executable.
    unsafe {
        libc::kill(record.pid as libc::pid_t, signal) == 0
    }
    #[cfg(not(unix))]
    {
        false
    }
}

fn store_supervisor_guard(stdin: Option<tokio::process::ChildStdin>) {
    let mut guard = SUPERVISOR_STDIN_GUARD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = stdin;
}

fn drop_supervisor_guard() {
    let mut guard = SUPERVISOR_STDIN_GUARD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = None;
}

fn current_supervisor_executable() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let name = exe.file_name()?.to_str()?;
    // Avoid recursively invoking a `cargo test` harness binary as the supervisor.
    if name == "gihomo" {
        Some(exe)
    } else {
        None
    }
}

async fn terminate_child(child: &mut tokio::process::Child) {
    #[cfg(unix)]
    if let Some(pid) = child.id() {
        if pid > 0 && pid <= i32::MAX as u32 {
            // SAFETY: `pid` belongs to the live, un-reaped child owned by `child`,
            // and is validated to be in the positive `pid_t` range.
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGTERM);
            }
        }
    }

    if tokio::time::timeout(Duration::from_secs(2), child.wait())
        .await
        .is_err()
    {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }
}

async fn wait_for_stdin_eof() {
    let mut stdin = tokio::io::stdin();
    let mut buf = [0u8; 32];
    loop {
        match stdin.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(_) => continue,
        }
    }
}

#[cfg(unix)]
async fn wait_for_shutdown_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    let mut sigterm = signal(SignalKind::terminate()).ok();
    let mut sigint = signal(SignalKind::interrupt()).ok();

    tokio::select! {
        _ = async {
            if let Some(s) = sigterm.as_mut() {
                s.recv().await;
            } else {
                std::future::pending::<()>().await;
            }
        } => {}
        _ = async {
            if let Some(s) = sigint.as_mut() {
                s.recv().await;
            } else {
                std::future::pending::<()>().await;
            }
        } => {}
    }
}

#[cfg(not(unix))]
async fn wait_for_shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

/// Supervises a Mihomo child process via parent-pipe EOF instead of `PR_SET_PDEATHSIG`.
///
/// This stays reliable even when `mihomo` carries Linux file capabilities (`cap_net_admin=+ep`),
/// which cause the kernel to clear `PR_SET_PDEATHSIG` on `execve`, and avoids tying child
/// lifetime to a single Tokio worker thread.
pub async fn run_supervisor(kernel_bin: PathBuf, args: Vec<OsString>) -> Result<i32, InfraError> {
    run_supervisor_with_triggers(
        kernel_bin,
        args,
        wait_for_stdin_eof(),
        wait_for_shutdown_signal(),
    )
    .await
}

async fn run_supervisor_with_triggers<P, S>(
    kernel_bin: PathBuf,
    args: Vec<OsString>,
    parent_eof: P,
    shutdown_signal: S,
) -> Result<i32, InfraError>
where
    P: Future<Output = ()>,
    S: Future<Output = ()>,
{
    let mut child = Command::new(&kernel_bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| InfraError::Kernel(format!("监督进程启动内核失败: {}", e)))?;

    tokio::select! {
        status = child.wait() => {
            let exit_status = status.map_err(InfraError::Io)?;
            Ok(exit_status.code().unwrap_or(1))
        }
        _ = parent_eof => {
            terminate_child(&mut child).await;
            Ok(0)
        }
        _ = shutdown_signal => {
            terminate_child(&mut child).await;
            Ok(0)
        }
    }
}

pub struct KernelManager;

impl KernelManager {
    /// Search for the Mihomo kernel executable, preferring `custom_kernel_path` if provided and present.
    pub fn find_kernel_binary(
        storage: &StorageManager,
        custom_kernel_path: Option<&Path>,
    ) -> Option<PathBuf> {
        if let Some(custom) = custom_kernel_path {
            if !custom.as_os_str().is_empty() {
                if custom.is_file() {
                    debug!("Using custom Mihomo kernel at {:?}", custom);
                    return Some(custom.to_path_buf());
                }
                warn!(
                    "Configured custom Mihomo kernel path {:?} not found; falling back to default search paths",
                    custom
                );
            }
        }

        let candidates = [
            PathBuf::from("/usr/lib/gihomo/bin/mihomo"),
            PathBuf::from("/usr/lib/gihomo/mihomo"),
            storage.default_kernel_path(),
            PathBuf::from("/usr/local/bin/mihomo"),
            PathBuf::from("/usr/bin/mihomo"),
        ];

        for path in &candidates {
            if path.is_file() {
                debug!("Found Mihomo kernel at {:?}", path);
                return Some(path.clone());
            }
        }

        // Try discovering via PATH
        if let Some(paths) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&paths) {
                let candidate = dir.join("mihomo");
                if candidate.is_file() {
                    debug!("Found Mihomo kernel in PATH at {:?}", candidate);
                    return Some(candidate);
                }
            }
        }

        None
    }

    /// Check if the kernel binary has CAP_NET_ADMIN and CAP_NET_BIND_SERVICE capabilities
    pub async fn check_tun_capabilities(kernel_path: &Path) -> bool {
        let output = match Command::new("getcap").arg(kernel_path).output().await {
            Ok(out) => out,
            Err(_) => return false,
        };

        if !output.status.success() {
            return false;
        }

        let cap_str = String::from_utf8_lossy(&output.stdout);
        cap_str.contains("cap_net_admin")
    }

    /// Request TUN capabilities via Polkit (`pkexec`) using direct argv execution (no shell).
    pub async fn request_tun_permissions(kernel_path: &Path) -> Result<(), InfraError> {
        let canonical = fs::canonicalize(kernel_path).await.map_err(|e| {
            InfraError::Kernel(format!("无法解析内核路径 {:?}: {}", kernel_path, e))
        })?;

        if !canonical.is_file() {
            return Err(InfraError::Kernel(format!(
                "内核路径不是普通文件: {:?}",
                canonical
            )));
        }

        let basename = canonical.file_name().and_then(|n| n.to_str());
        if basename != Some("mihomo") {
            return Err(InfraError::Kernel(format!(
                "拒绝为非 mihomo 文件授予网络权限: {:?}",
                canonical
            )));
        }

        info!("Requesting TUN capabilities for {:?}", canonical);

        let mut cmd = build_tun_permission_command(&canonical, Path::new(TUN_HELPER_PATH));
        let output = cmd
            .output()
            .await
            .map_err(|e| InfraError::Kernel(format!("执行 pkexec 提权失败: {}", e)))?;

        if !output.status.success() {
            let code = output.status.code().unwrap_or(-1);
            let stderr = String::from_utf8_lossy(&output.stderr);
            let detail = stderr.trim();
            if code == 126 || code == 127 {
                let msg = if detail.is_empty() {
                    "已取消管理员授权或系统未配置 Polkit".to_string()
                } else {
                    format!("已取消授权或认证失败: {}", detail)
                };
                return Err(InfraError::Kernel(msg));
            }
            return Err(InfraError::Kernel(format!("授权失败: {}", detail)));
        }

        Ok(())
    }

    /// Reads Mihomo kernel version string.
    pub async fn kernel_version(kernel_path: &Path) -> Option<String> {
        let output = Command::new(kernel_path).arg("-v").output().await.ok()?;
        if output.status.success() {
            let version = String::from_utf8_lossy(&output.stdout);
            Some(version.lines().next().unwrap_or("").trim().to_string())
        } else {
            None
        }
    }

    /// Fast health probe to verify if Mihomo external controller is responsive
    pub async fn is_running_via_api(controller_port: u16, secret: &str) -> bool {
        let url = format!("http://127.0.0.1:{}/version", controller_port);
        let client = reqwest::Client::builder()
            .timeout(Duration::from_millis(500))
            .build();

        if let Ok(client) = client {
            let mut req = client.get(&url);
            if !secret.is_empty() {
                req = req.header("Authorization", format!("Bearer {}", secret));
            }
            if let Ok(resp) = req.send().await {
                return resp.status().is_success();
            }
        }
        false
    }

    /// Inspect current kernel status (Running, Stopped, NotFound, Error)
    pub async fn check_status(
        storage: &StorageManager,
        controller_port: u16,
        secret: &str,
        custom_kernel_path: Option<&Path>,
    ) -> Result<KernelStatus, InfraError> {
        let kernel_bin = Self::find_kernel_binary(storage, custom_kernel_path);
        if kernel_bin.is_none() {
            return Ok(KernelStatus::NotFound);
        }

        // 1. If API is responding, kernel is definitively running
        if Self::is_running_via_api(controller_port, secret).await {
            return Ok(KernelStatus::Running);
        }

        // 2. Check PID file with process identity verification if API is not yet ready or dead
        let pid_path = storage.pid_file_path();
        if pid_path.exists() {
            if let Ok(content) = fs::read_to_string(&pid_path).await {
                if let Some(record) = PidRecord::parse(&content) {
                    if verify_managed_process(record.pid, record.starttime) {
                        return Ok(KernelStatus::Running);
                    }
                }
                // Stale or invalid PID file
                let _ = fs::remove_file(pid_path).await;
            }
        }

        Ok(KernelStatus::Stopped)
    }

    /// Launch the native Mihomo kernel process
    pub async fn start(
        storage: &StorageManager,
        mixed_port: u16,
        controller_port: u16,
        secret: &str,
        custom_kernel_path: Option<&Path>,
    ) -> Result<(), InfraError> {
        let kernel_bin =
            Self::find_kernel_binary(storage, custom_kernel_path).ok_or_else(|| {
                InfraError::Kernel(
                    "未找到 Mihomo 内核文件，请将其放置于 bin 目录或安装到系统".to_string(),
                )
            })?;

        if Self::is_running_via_api(controller_port, secret).await {
            info!("Mihomo kernel is already running");
            return Ok(());
        }

        info!("Starting native Mihomo kernel from {:?}", kernel_bin);

        // Ensure active config exists and always enforce local-only controller access.
        let config_path = storage.active_config_path();
        let existing_config = if config_path.exists() {
            Some(fs::read_to_string(&config_path).await?)
        } else {
            warn!(
                "Active config does not exist at {:?}, generating base config",
                config_path
            );
            None
        };
        let secured_config = build_active_config_yaml(
            existing_config.as_deref(),
            mixed_port,
            controller_port,
            secret,
        )?;
        storage.write_active_config(&secured_config).await?;

        // Prepare log redirection
        let log_path = storage.kernel_log_path();
        if let Ok(meta) = std::fs::metadata(&log_path) {
            const SAFETY_CAP_BYTES: u64 = 50 * 1024 * 1024;
            if meta.len() >= SAFETY_CAP_BYTES {
                let timestamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let archive_path = storage.logs_dir().join(format!("mihomo-{}.log", timestamp));
                let _ = std::fs::rename(&log_path, archive_path);
            }
        }

        let log_file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .map_err(|e| InfraError::Kernel(format!("无法打开日志文件 {:?}: {}", log_path, e)))?;
        let err_file = log_file
            .try_clone()
            .map_err(|e| InfraError::Kernel(format!("无法克隆日志文件句柄: {}", e)))?;

        // Prefer spawning via an unprivileged pipe-EOF supervisor so parent crashes/SIGKILL
        // still stop capability-bearing `mihomo` binaries reliably.
        let mut cmd = if let Some(supervisor_exe) = current_supervisor_executable() {
            let mut c = Command::new(supervisor_exe);
            c.arg(SUPERVISOR_FLAG)
                .arg(&kernel_bin)
                .arg("-d")
                .arg(storage.mihomo_dir())
                .stdin(Stdio::piped())
                .stdout(Stdio::from(log_file))
                .stderr(Stdio::from(err_file));
            c
        } else {
            let mut c = Command::new(&kernel_bin);
            c.arg("-d")
                .arg(storage.mihomo_dir())
                .stdin(Stdio::null())
                .stdout(Stdio::from(log_file))
                .stderr(Stdio::from(err_file));
            c
        };

        let mut child = cmd
            .spawn()
            .map_err(|e| InfraError::Kernel(format!("启动内核失败: {}", e)))?;

        store_supervisor_guard(child.stdin.take());

        if let Some(pid) = child.id() {
            let record = PidRecord {
                pid,
                starttime: read_proc_starttime(pid),
            };
            info!("Mihomo kernel spawned with record: {}", record.format());
            let _ = fs::write(storage.pid_file_path(), record.format()).await;
        }

        // Wait up to 3 seconds for controller to become ready
        for _ in 0..15 {
            tokio::time::sleep(Duration::from_millis(200)).await;
            if Self::is_running_via_api(controller_port, secret).await {
                info!("Mihomo external controller is online");
                return Ok(());
            }
        }

        // If not ready, check if process died
        let pid_path = storage.pid_file_path();
        if pid_path.exists() {
            if let Ok(content) = fs::read_to_string(&pid_path).await {
                let alive = PidRecord::parse(&content)
                    .map(|record| verify_managed_process(record.pid, record.starttime))
                    .unwrap_or(false);
                if !alive {
                    drop_supervisor_guard();
                    let _ = fs::remove_file(&pid_path).await;
                    let last_lines = Self::tail_log_file(&log_path, 5).await;
                    return Err(InfraError::Kernel(format!(
                        "内核启动后异常退出，日志末尾: {}",
                        last_lines
                    )));
                }
            }
        }

        Ok(())
    }

    /// Terminate running Mihomo process (or its supervisor) after verifying process identity.
    pub async fn stop(storage: &StorageManager) -> Result<(), InfraError> {
        info!("Stopping Mihomo kernel");
        drop_supervisor_guard();
        let pid_path = storage.pid_file_path();

        if pid_path.exists() {
            if let Ok(content) = fs::read_to_string(&pid_path).await {
                if let Some(record) = PidRecord::parse(&content) {
                    if send_signal_if_verified(record, libc::SIGTERM) {
                        // Wait up to 2.5s so the supervisor has its full 2s graceful window.
                        for _ in 0..25 {
                            tokio::time::sleep(Duration::from_millis(100)).await;
                            if !verify_managed_process(record.pid, record.starttime) {
                                break;
                            }
                        }

                        // Re-verify process identity before SIGKILL fallback.
                        let _ = send_signal_if_verified(record, libc::SIGKILL);
                    } else {
                        warn!(
                            pid = record.pid,
                            "Skipping signal: PID file entry no longer matches a managed Mihomo process"
                        );
                    }
                } else {
                    warn!(raw = %content.trim(), "Ignoring invalid PID file content");
                }
            }
            let _ = fs::remove_file(&pid_path).await;
        }

        Ok(())
    }

    /// Restart the kernel
    pub async fn restart(
        storage: &StorageManager,
        mixed_port: u16,
        controller_port: u16,
        secret: &str,
        custom_kernel_path: Option<&Path>,
    ) -> Result<(), InfraError> {
        info!("Restarting Mihomo kernel");
        let _ = Self::stop(storage).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        Self::start(
            storage,
            mixed_port,
            controller_port,
            secret,
            custom_kernel_path,
        )
        .await
    }

    async fn tail_log_file(log_path: &Path, lines: usize) -> String {
        match read_tail_lines(log_path, lines, TAIL_LOG_MAX_CHUNK_BYTES).await {
            Ok(tail) => tail.join("\n"),
            Err(_) => "无法读取日志".to_string(),
        }
    }
}

fn build_active_config_yaml(
    existing_config: Option<&str>,
    mixed_port: u16,
    controller_port: u16,
    secret: &str,
) -> Result<String, InfraError> {
    let base = match existing_config {
        Some(content) => content.to_string(),
        None => gihomo_core::generate_base_config(mixed_port, controller_port, secret, false),
    };
    Ok(gihomo_core::secure_controller_config(
        &base,
        controller_port,
        secret,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pid_record_parse_and_reject_invalid() {
        assert_eq!(
            PidRecord::parse("1234:98765"),
            Some(PidRecord {
                pid: 1234,
                starttime: Some(98765),
            })
        );
        assert_eq!(
            PidRecord::parse("42\n"),
            Some(PidRecord {
                pid: 42,
                starttime: None,
            })
        );
        assert_eq!(PidRecord::parse("0"), None);
        assert_eq!(PidRecord::parse("0:123"), None);
        assert_eq!(PidRecord::parse("-1"), None);
        assert_eq!(PidRecord::parse("999999999999"), None);
        assert_eq!(PidRecord::parse("not-a-pid"), None);
    }

    #[test]
    fn test_parse_proc_stat_starttime_handles_spaces_and_parens() {
        let stat = "12345 (mihomo (v2) test) S 1 12345 12345 0 -1 4194304 100 0 0 0 10 5 0 0 20 0 4 0 555666 1024 100";
        assert_eq!(parse_proc_stat_starttime(stat), Some(555666));
    }

    #[test]
    fn test_is_expected_cmdline() {
        assert!(is_expected_cmdline(
            b"/usr/lib/gihomo/bin/mihomo\0-d\0/tmp\0"
        ));
        assert!(is_expected_cmdline(
            b"/usr/bin/gihomo\0--supervise-kernel\0/usr/bin/mihomo\0"
        ));
        assert!(!is_expected_cmdline(b"/usr/bin/python3\0server.py\0"));
        assert!(!is_expected_cmdline(b"/usr/bin/mihomo-fake\0"));
    }

    #[test]
    fn test_build_tun_permission_command_avoids_shell_and_preserves_argv() {
        let tricky = Path::new("/tmp/foo\"; id # $(whoami)/mihomo");
        let cmd = build_tun_permission_command(tricky, Path::new("/nonexistent/gihomo-tun-helper"));
        let std_cmd = cmd.as_std();
        assert_eq!(std_cmd.get_program(), "pkexec");
        let args: Vec<&std::ffi::OsStr> = std_cmd.get_args().collect();
        assert_eq!(args.len(), 3);
        assert_eq!(args[1], TUN_CAPABILITIES);
        assert_eq!(args[2], tricky.as_os_str());
    }

    #[tokio::test]
    async fn test_tail_log_file_is_bounded() {
        let temp_path =
            std::env::temp_dir().join(format!("gihomo-tail-test-{}.log", uuid::Uuid::new_v4()));
        let mut content = String::new();
        for i in 0..5000 {
            content.push_str(&format!("line-{i:05}-padding-for-size-check-abcdefghij\n"));
        }
        fs::write(&temp_path, &content)
            .await
            .expect("should write temp log");

        let tail = KernelManager::tail_log_file(&temp_path, 3).await;
        let _ = fs::remove_file(&temp_path).await;

        let lines: Vec<&str> = tail.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[2].starts_with("line-04999"));
    }

    #[tokio::test]
    async fn test_supervisor_terminates_child_on_parent_eof() {
        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        let supervisor = tokio::spawn(async move {
            run_supervisor_with_triggers(
                PathBuf::from("sh"),
                vec![OsString::from("-c"), OsString::from("sleep 30")],
                async move {
                    let _ = rx.await;
                },
                std::future::pending(),
            )
            .await
        });

        tokio::time::sleep(Duration::from_millis(100)).await;
        let _ = tx.send(());

        let result = tokio::time::timeout(Duration::from_secs(5), supervisor)
            .await
            .expect("supervisor must exit promptly after parent EOF")
            .expect("supervisor task should not panic");
        assert_eq!(result.expect("supervisor should succeed"), 0);
    }

    #[test]
    fn test_verify_managed_process_rejects_current_test_process() {
        assert!(!verify_managed_process(0, None));
        assert!(!verify_managed_process(std::process::id(), None));
    }

    #[test]
    fn test_find_kernel_binary_prefers_custom_path() {
        let dir = std::env::temp_dir().join(format!("gihomo-kernel-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir should be created");
        let custom_bin = dir.join("custom-mihomo");
        std::fs::write(&custom_bin, b"stub").expect("custom kernel stub should be written");

        let storage = StorageManager::new();
        let found = KernelManager::find_kernel_binary(&storage, Some(&custom_bin));
        assert_eq!(found, Some(custom_bin));

        let missing = dir.join("does-not-exist");
        let fallback = KernelManager::find_kernel_binary(&storage, Some(&missing));
        assert_ne!(fallback, Some(missing));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_build_active_config_yaml_uses_configured_ports() {
        let yaml = build_active_config_yaml(None, 17890, 19090, "topsecret")
            .expect("base config generation should succeed");
        assert!(yaml.contains("mixed-port: 17890"));
        assert!(yaml.contains("127.0.0.1:19090"));
        assert!(yaml.contains("topsecret"));
    }
}
