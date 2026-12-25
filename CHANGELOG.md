# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

[English](CHANGELOG.md) | [简体中文](CHANGELOG.zh-CN.md)

---

## [1.4.0] - 2026-12-25

### Security & Kernel Lifecycle
* **Privileged TUN Helper Hardening ([#11](https://github.com/zhanmq-artforge/gihomo/issues/11), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21))**: Replaced shell-interpolated `pkexec` calls with direct argv invocation of `gihomo-tun-helper` and narrowed Polkit actions/rules to minimal privileges.
* **Kernel Process Supervision ([#12](https://github.com/zhanmq-artforge/gihomo/issues/12), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21))**: Added `--supervise-kernel` pipe-EOF supervisor with `pid:starttime` identity validation and bounded tail-seek log reading.
* **Local DNS Hardening ([#13](https://github.com/zhanmq-artforge/gihomo/issues/13), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21))**: Bound embedded Mihomo DNS listener to `127.0.0.1:1053` instead of wildcard interfaces.

### Desktop Integration, System Proxy & Tray
* **Event-Driven System Proxy ([#13](https://github.com/zhanmq-artforge/gihomo/issues/13), [#22](https://github.com/zhanmq-artforge/gihomo/pull/22))**: Switched GNOME system proxy synchronization to event-driven `glib::MainLoop` handling with prior-state snapshot restore and `ignore-hosts` merging.
* **Hardened StatusNotifierItem Tray ([#15](https://github.com/zhanmq-artforge/gihomo/issues/15), [#22](https://github.com/zhanmq-artforge/gihomo/pull/22))**: Added `StatusNotifierWatcher` D-Bus presence watching, graceful quit fallback when no tray is available, error-icon fix, and exe-relative icon path resolution.

### Configuration Architecture, Logging & i18n
* **Atomic Writes & SSOT Config ([#14](https://github.com/zhanmq-artforge/gihomo/issues/14), [#24](https://github.com/zhanmq-artforge/gihomo/pull/24), [#26](https://github.com/zhanmq-artforge/gihomo/pull/26))**: Added same-directory temp + `sync_all` + `rename` atomic writes across storage, controller secret (`0o600`), `config.json`, and autostart files; aligned `gschema.xml` strictly to window geometry (`window-width`, `window-height`, `is-maximized`) and wired persistence on hide/unmap/close; derived HTTP `USER_AGENT` version from `env!("CARGO_PKG_VERSION")`.
* **Editable Ports & Custom Kernel Path ([#14](https://github.com/zhanmq-artforge/gihomo/issues/14), [#24](https://github.com/zhanmq-artforge/gihomo/pull/24), [#26](https://github.com/zhanmq-artforge/gihomo/pull/26))**: Added configurable `mixed-port` and `controller-port` `AdwSpinRow` controls with conflict validation and live kernel restart, plus custom Mihomo binary Browse/Reset controls with TUN capability refresh.
* **Release Log Level & Lock Contention ([#18](https://github.com/zhanmq-artforge/gihomo/issues/18), [#24](https://github.com/zhanmq-artforge/gihomo/pull/24))**: Converged release default log level to `info` (`warn` for dependencies) while keeping `debug` in debug builds and honoring `RUST_LOG`; shrunk `I18N` write-lock scope across all setters while retaining zero-restart instant bilingual hot-switching.

### GNOME HIG & Accessibility
* **Libadwaita / GNOME HIG ([#16](https://github.com/zhanmq-artforge/gihomo/issues/16), [#25](https://github.com/zhanmq-artforge/gihomo/pull/25))**: Added `AdwAboutDialog`, sidebar `HeaderBar` primary menu (`F10`), global `GAction`s with `GtkShortcutsWindow` (`Ctrl+Q`, `Ctrl+W`, `Ctrl+,`, `Ctrl+F`, `Ctrl+R`, `Ctrl+?`), `gtk4::FileLauncher` replacing `launch_default_for_uri`, and async `gtk4::FileDialog::save()` for log exports.
* **GTK4 Accessibility ([#17](https://github.com/zhanmq-artforge/gihomo/issues/17), [#25](https://github.com/zhanmq-artforge/gihomo/pull/25))**: Added localized `accessible::Property::Label` across icon-only buttons, `Relation::LabelledBy` / `Property::Description` on status badges, traffic counters, and progress bars, and `AccessibleRole::Separator` on sidebar dividers.

### Packaging, Metadata & CI
* **Packaging & Desktop Metadata ([#19](https://github.com/zhanmq-artforge/gihomo/issues/19), [#21](https://github.com/zhanmq-artforge/gihomo/pull/21), [#23](https://github.com/zhanmq-artforge/gihomo/pull/23))**: Raised MSRV to `1.80`, added RPM `%caps` and `%post` scriptlets, Arch `gihomo.install`, localized `.desktop.in` with `Keywords` and `StartMinimized` action, AppStream `<branding>`/`<recommends>`/`<requires>`, and `glib::KeyFile`-based atomic autostart handling.
* **CI Quality Gate & Flatpak ([#20](https://github.com/zhanmq-artforge/gihomo/issues/20), [#23](https://github.com/zhanmq-artforge/gihomo/pull/23))**: Added strict `shellcheck`, `scripts/check-metadata.sh` (version, MSRV, and Polkit XML checks), `--strict --pedantic` AppStream validation, and a GNOME 47 Flatpak manifest documenting the sandbox vs TUN boundary.

## [1.3.3] - 2026-11-10

### 🪵 Kernel Log Retention & Automated Rolling Cleanup

#### ⏰ Configurable Time-Based Log Retention
* **Multi-Tier Retention Policies**:
  * Added time-based log retention settings in **Settings -> Runtime Logs**: `2 Hours`, `1 Day` (default), `3 Days`, `7 Days`, and `Unlimited`.
  * Background maintenance worker automatically purges expired archive logs every 5 minutes and upon kernel startup, preventing unbounded disk growth.
* **50MB Active Log Rotation & Disk Safety Cap**:
  * Automatically rotates active `mihomo.log` to timestamped archives when exceeding 50MB, preserving active subprocess `stdout`/`stderr` logging integrity.
  * Enforces a 500MB global safety cap to protect host disk storage even when retention is set to `Unlimited`.

#### ⚡ O(1) Memory Tail-Seek Log Viewer & Immediate Clean Action
* **Instant Log Clearing**:
  * Provided an in-situ "Clear Logs" action row in Settings displaying total disk usage with real-time updates and log directory shortcuts.
* **Bounded Tail-Seek Loading**:
  * Replaced whole-file `read_to_string` with fixed 256KB tail seeking, completely eliminating memory spikes and UI latency when inspecting large kernel log files.

### 🔔 Notification Pipeline Optimization & Anti-Backlog Engineering

#### 🚀 Singleton Toast Dismissal & Queue Backlog Elimination
* **Active Toast Dismissal on New Events**:
  * Integrated proactive `dismiss()` on pending and active toasts in `MainWindow` upon receiving new notifications or errors.
  * Completely eliminated Libadwaita's default FIFO queue accumulation, preventing dozens of seconds of stale toast backlog during rapid consecutive user interactions (e.g. batch pinging -> updating subscriptions -> restarting kernel).
* **Fine-Tuned Display Timeouts**:
  * Reduced normal operation notifications from default 3~5 seconds to a snappy 2 seconds (`set_timeout(2)`).
  * Transient in-flight progress notifications receive a short 1-second display window, while error notifications retain 4 seconds with high priority.

#### 🛡️ Notification Deduplication & Source-Level Noise Suppression
* **Rapid Burst Deduplication**:
  * Suppressed duplicate identical notifications received within a 1.5-second sliding window, eliminating repetitive popups from rapid double-clicks.
* **Silent Subscription Re-application**:
  * Introduced silent subscription activation (`activate_subscription_silent`) for automated internal reload paths (such as updating an active subscription or importing initial configurations), eliminating redundant `"已激活订阅"` toasts immediately preceding `"订阅更新完成"`.
* **Cleaned Group Delay Testing**:
  * Removed redundant transient start toast during single group latency testing in favor of in-situ button state feedback.

## [1.3.2] - 2026-11-10

### 🚀 Batch Latency Test Deduplication & Packaging Enhancements

#### ⚡ Minimal Group Coverage Algorithm for Batch Delay Testing
* **Deduplicated Node Testing Across Groups ([#10](https://github.com/zhanmq-artforge/gihomo/issues/10))**:
  * Implemented a greedy set-cover heuristic (`calculate_minimal_group_coverage`) in `gihomo-core` that identifies the minimal subset of proxy groups required to cover 100% of unique real proxy nodes.
  * Resolved severe duplicate latency testing caused by identical nodes appearing across multiple proxy groups (e.g., `GLOBAL`, `Selector`, `Auto`, `Streaming`).
  * Filtered out virtual node types (`Direct`, `Reject`, `Selector`, `URLTest`, `Fallback`, etc.) to guarantee only actual outbound remote proxies are tested.
  * Cut full batch test duration by up to 80%~90% on configurations with many overlapping proxy groups.

#### 🔔 Notification & UI Refresh Consolidation
* **Consolidated Notification Lifecycle**:
  * Replaced per-group notification flooding with a single unified start notification (`"Testing latency for all X nodes..."`) and completion notification (`"Latency test completed for all X nodes"`).
  * Reduced UI topology refreshes (`fetch_proxies()`) from once per group to a single refresh at completion, eliminating UI jitter and redundant API calls.

#### 📦 CI/CD & Automated RPM Packaging
* **GitHub Actions RPM Packaging**:
  * Integrated `cargo-generate-rpm` via `taiki-e/install-action` in `.github/workflows/release.yml` across both `amd64` (x86_64) and `arm64` (aarch64) release jobs.
  * Configured post-installation and post-uninstallation scriptlets in `Cargo.toml` for automated GSettings schema compilation, desktop database updates, icon cache updates, and `cap_net_admin` / `cap_net_bind_service` capability grants for the Mihomo binary.

## [1.3.1] - 2026-11-10

### ⚡ Memory Footprint Optimization & Proactive Heap Reclamation

#### ⚡ Asynchronous Runtime Thread Pool Tuning
* **Tokio Worker Pool Optimization**:
  * Explicitly configured Tokio multi-threaded runtime worker threads to 2 (`worker_threads(2)`), replacing the default allocation of all CPU cores (16 threads).
  * Dramatically reduced OS thread stack allocations and prevented glibc memory allocator arena explosion, ensuring smooth asynchronous I/O while minimizing idle system footprint.

#### 🧹 Proactive Glibc Heap Trimming (`malloc_trim`)
* **On-Demand Memory Release**:
  * Integrated process-level `malloc_trim(0)` through an audited platform abstraction to proactively return freed heap pages to the operating system kernel.
  * **Tray Minimize Hook**: Triggers instant memory trimming when closing or minimizing the window to the system tray, dropping resident memory significantly when backgrounded.
  * **Console Clear Hook**: Triggers immediate memory reclamation when clearing large log buffers in the Logs view.
  * **Low-Frequency Background Maintenance**: Spawns a silent background heartbeat executing every 5 minutes to continuously eliminate long-running memory fragmentation.

#### 🚀 Performance & Micro-Allocations
* **Zero-Allocation URL Percent-Decoding**:
  * Replaced temporary heap string allocations with direct stack slice parsing (`std::str::from_utf8(&[h1, h2])`) during URL percent-decoding in subscription node parsing.
* **Control Flow Flattening**:
  * Adopted guard clauses and `let ... else` control flow across system autostart and kernel lifecycle routines.

## [1.3.0] - 2026-11-09

### 🚀 Advanced VLESS Protocol Support & Universal Subscription Normalization

#### 🌐 Core Protocol Parser Enhancements
* **Advanced VLESS Implementation**:
  * **VLESS Encryption**: Added full support for VLESS encryption query parameter (e.g. `encryption=mlkem768x25519plus` post-quantum cryptography suite and `none`), generating the corresponding `encryption` property in Mihomo node YAML.
  * **Reality Parameters**: Added support for `spx` (`spider-x`) alongside existing `pbk` (`public-key`) and `sid` (`short-id`).
  * **SNI Resolution Fallback**: Enhanced SNI extraction to fall back across `sni`, `servername`, and `peer`.
  * **Certificate Verification**: Supported `insecure=1` / `allowInsecure=true` mapping to `skip-cert-verify: true`.
  * **Multi-Transport & UDP Options**:
    * Added `xhttp` / `splithttp` transport parsing (`network: xhttp` with nested `xhttp-opts: { path, host, mode }`).
    * Added `h2` / `http` transport options (`network: h2` with nested `h2-opts`).
    * Added TCP HTTP pseudo-header support (`headerType=http` with nested `tcp-opts.request`).
    * Added `packetEncoding=xudp` mapping to `packet-encoding: xudp` and `alpn` list mapping.
* **RFC 3986 Robust URL Parsing**:
  * Pre-split URL fragments (`#<name>`) before passing to standard URL parsers, preventing parsing rejections caused by Chinese characters, emojis, pipe symbols (`|`), and unencoded whitespace.
* **Flexible Base64 Share Link Ingestion**:
  * Enabled automatic Base64 padding and URL-safe decoding in batch share link processing.

#### 🔄 Universal Subscription Content Normalization
* **Adaptive Profile Translation (`normalize_subscription_to_yaml`)**:
  * Added unified subscription pre-processing pipeline that transparently recognizes and converts Base64 share link feeds, plain-text node lists, and standard Clash YAML configurations into fully functional Mihomo configuration profiles.
  * Seamlessly integrated into `add_url_subscription`, `add_local_subscription`, `update_subscription`, and `edit_subscription`.
* **Multi-Client User-Agent Emulation**:
  * Updated remote subscription download User-Agent header with multi-client emulation (`Elephant Network/v2.1.0 ClashMeta; Clash.Meta; mihomo; art.artforge.Gihomo/1.3.0`), ensuring airports return full node catalogs across varied backend filter rules.

#### 🛡️ Architecture & Resource Optimization
* **Zero-Allocation Idioms**:
  * Replaced heap-allocating `String::to_lowercase()` with `str::eq_ignore_ascii_case()` across all protocol and transport matching paths.
  * Replaced temporary `Value::String` allocation with string slices in `map.contains_key(...)`.
  * Avoided unnecessary clones by moving owned fallback buffers via `unwrap_or(content)`.
* **API Documentation Contracts**:
  * Added explicit `# Errors` doc comments for all public functions returning `Result` in `gihomo-core`.
  * Annotated pure functions with `#[must_use]`.
* **Clean Tooling Verification**:
  * 100% formatted via standard `cargo fmt`.
  * 0 warnings under `cargo clippy --all-targets -- -D warnings`.

## [1.2.0] - 2026-10-27

### ⚡ Latency Test Icon Modernization & Google Rust Style Guide Implementation

#### ⚡ Proxies View & Global Latency Testing
* **Unified Thunderbolt (`thunderbolt-symbolic`) Icons**:
  * **Single-Node Latency Test**: Replaced the ambiguous bidirectional transfer icon (`network-transmit-receive-symbolic`) with GNOME's native standard lightning bolt icon (`thunderbolt-symbolic`), aligning with mental models across modern proxy clients.
  * **Concurrent Batch Latency Test**: Updated the toolbar-level batch latency test button to use `thunderbolt-symbolic`, resolving icon ambiguity and visual hierarchy confusion.

#### 🛡️ Full Google Rust Style Guide Engineering Adoption
* **P0 Priority (Safety, Robustness & Error Handling)**:
  * **Typed Error System**: Marked `CoreError`, `InfraError`, and `AppError` with `#[must_use]` and `#[non_exhaustive]` alongside complete item-level documentation; converted `InfraError::DownloadFailed(u16, String)` into a named struct variant `{ status, message }`.
  * **Parser Error Migration**: Converted all 7 protocol parser functions in `gihomo-core` from `Result<T, String>` to structured `Result<T, CoreError>`.
  * **Lock Poisoning Recovery**: Encapsulated global `I18N: RwLock<I18nState>` access inside poison-safe `read_i18n()` and `write_i18n()` helpers, preventing cascading application deadlocks caused by thread panics.
* **P1 Priority (API Design, Type Safety & Naming Standards)**:
  * **API Evolution Guard**: Annotated cross-crate enums and structs (`SubscriptionSource`, `KernelStatus`, `RemoteSubscriptionDownload`) with `#[non_exhaustive]` and implemented `std::fmt::Display` for `KernelStatus`.
  * **Eliminated Boolean Blindness**: Refactored boolean flag resolution in tray management to a type-safe `TrayIconState` enum (`Active` / `Idle` / `Offline`).
  * **Named Return Structs**: Refactored `parse_share_links` from an anonymous tuple to a named struct `ParsedShareLinks`.
  * **Idiomatic Rust Getters**: Standardized all getters across `InfraService`, `MihomoApiClient`, and `AppService` by stripping non-idiomatic `get_` prefixes (e.g. `subscriptions()`, `proxies()`, `kernel_version()`, `rules()`).
* **P2 Priority (Code Organization & Import Hygiene)**:
  * **Prelude & Glob Removal**: Deprecated the custom `prelude` module in `gihomo-ui` in favor of explicit imports; converted unadorned `tr(...)` imports across views to qualified `i18n::tr(...)` calls.
  * **Eliminated Magic Numbers**: Extracted named constants for spawn thread timeouts and default window dimensions.
* **P3 Priority (Documentation & Algorithmic Refinement)**:
  * **Module-Level Docs**: Added comprehensive `//!` architecture and responsibility docs across all 4 workspace crates and key modules.
  * **Log Buffer Extraction**: Streamlined `read_recent_kernel_logs` to eliminate redundant intermediate `Vec` allocations and duplicate `.rev()` cycles.
  * **Test Assertion Context**: Added descriptive failure messages across all test assertions.

## [1.1.1] - 2026-10-08

### 🎨 UI Refinement & Dashboard Ergonomics

#### ⚡ Proxies View Node Selection
* **Icon-Based Node Selection**: Replaced the text button ("Select" / `btn_select`) with a compact, native Libadwaita circular icon button (`object-select-symbolic`, `["flat", "circular"]`). Unified the action button visual geometry with the single-node latency test button and added hover tooltip feedback.

#### 📊 Dashboard Layout & Information Density
* **Hover Tooltip Secondary Descriptions**: Removed the static secondary description labels under "Quick Controls", "Traffic Stats", and "Active Configuration" preference groups. Replaced them with mouse hover tooltips (`set_tooltip_text`), saving vertical screen real estate while preserving informative guidance.
* **Active Subscription Last Updated Timestamp**: Replaced the redundant "In use: <name>" subtitle under "Active Subscription" with the actual formatted last update timestamp (`YYYY-MM-DD HH:MM:SS`), providing immediate visibility into subscription freshness directly from the dashboard.
* **One-Click Active Subscription Refresh**: Removed the redundant checkmark pill next to the subscription dropdown and introduced a dedicated refresh icon button (`view-refresh-symbolic`) with an animated loading spinner (`gtk4::Spinner`). Enables refreshing the currently active subscription directly from the dashboard without navigating to the Subscriptions view.

## [1.1.0] - 2026-10-02

### 🚀 Architecture, Single-Instance Lifecycle & UI/UX Evolution

#### 🛡️ GTK4 / GIO Single-Instance Application Lifecycle & Daemon Stability
* **D-Bus Single-Instance Enforcement & Remote Activation**: Integrated native D-Bus application registration (`gio::Application::register`). When secondary instances are launched (e.g. from the desktop launcher or CLI while Gihomo is running in the background), activation is cleanly forwarded to the primary instance without spawning duplicate services, avoiding process conflicts.
* **Non-Destructive Secondary Instance Exit**: Fixed a critical bug where launching a secondary instance would execute `service.shutdown()` upon exiting and inadvertently terminate the primary instance's running Mihomo kernel. Secondary instances now terminate harmlessly in milliseconds.
* **Deterministic Background Task & Tray Spawning**: Encapsulated background task startup into `GihomoApplication::start_background_tasks` with idempotency protection. Guarantees that the system tray icon (`ksni`), kernel auto-start, and auto-update scheduler start reliably regardless of registration timing.
* **Bidirectional Window-to-Tray State Resynchronization**: Implemented `MainWindow::resync_runtime_state()` triggered upon window presentation (`notify::visible` and application activation). When the main window is reopened after closing to the tray and switching subscriptions or proxy modes, the dashboard kernel state, proxy switches, and active subscription profile are immediately re-queried and synchronized.
* **Kernel Liveness & Config Reload Resilience**: Decoupled WebSocket traffic stream disconnects from kernel status reporting, preventing transient false "Stopped" status during reloads. Added automated fallback to process restart if a hot config reload fails during subscription switching.

#### 🔔 System Tray Quick Subscription Switching
* **Tray Subscription Submenu**: Added a dedicated "Subscriptions" (`切换订阅`) submenu to the D-Bus StatusNotifierItem (SNI) tray icon menu.
* **Instant Activation with Live Checkmark**: Dynamically lists all user subscription profiles with a real-time checkmark (`✓`) on the currently active subscription. One-click switching directly from the tray with background configuration merging, kernel reload, proxy refresh, and GNOME notification alerts.
* **Enhanced Tooltip**: Hovering over the tray icon now displays the active subscription name alongside System Proxy, TUN, and Proxy Mode states.

#### 🧭 Navigation Sidebar Functional Tiering & 1px Dividers
* **Frequency-Driven Sidebar Organization**: Reordered sidebar menu items based on daily frequency of use and data-flow hierarchy into three clear functional tiers:
  * **Tier 1 (Core Daily)**: Dashboard $\to$ Proxies $\to$ Subscriptions (moved up from 6th to 3rd for instant profile switching and quota checking).
  * **Tier 2 (Diagnostics & Inspection)**: Connections $\to$ Rules $\to$ Logs.
  * **Tier 3 (System & Preferences)**: Settings.
* **Native 1px Visual Dividers**: Inserted GNOME-standard subtle horizontal separator lines between functional tiers, styled via CSS (`min-height: 1px`, `alpha(currentColor, 0.15)`) to eliminate oversized rectangular placeholders while maintaining smooth keyboard navigation.

#### ⚡ Proxies View Responsive Layout & Controls Modernization
* **Single-Node Instant Latency Test**: Added a dedicated ping icon button (`network-transmit-receive-symbolic`) before each node's selection button for targeted single-node testing.
* **Full-Width Dedicated Action Toolbar**: Standardized Search Entry, Ping All (`⚡`), and Refresh (`🔄`) into a dedicated second-row toolbar with `hexpand(true)`, matching the content width and eliminating layout shift when resizing windows.
* **Breakpoint-Aware Adaptive Header & Node Rows**:
  * **Group Cards**: At narrow viewports (`max-width: 560px`), the selected node badge and its latency gracefully wrap to a second line directly beneath the group name with 24px text-aligned indentation, eliminating clipping on 360px displays.
  * **Node Rows**: Type badges and latency pills wrap beneath the node title in narrow viewports.
* **Decluttered Group Headers**: Removed redundant English badges (`Selector`, `URLTest`, `Fallback`) from card headers, integrating detailed localized descriptions into the group title's tooltip.
* **Unified Breakpoint Standards**: Standardized content-level responsive breakpoints across Proxies and Rules views to `max-width: 560px`.

#### 📦 Packaging, Metadata & Documentation Alignment
* Unified version to `1.1.0` across `Cargo.toml`, `Cargo.lock`, Debian packaging (`scripts/package-deb.sh`), and RPM packaging (`packaging/rpm/gihomo.spec`, `scripts/package-rpm.sh`).
* Aligned core architecture docs (`docs/Gihomo Architecture.md`), coding standards, AppStream metainfo, and project README to accurately reflect all 7 core views, domain models, and storage specifications.

## [1.0.2] - 2026-10-01

### ⚡ Architecture, Security, High-Concurrency & UI/UX Evolution

#### 🛡️ Security & Protocol Compliance
* **Local Loopback Controller Binding**: Enforced strict `127.0.0.1` binding for `external-controller`, completely eliminating LAN exposure risks from binding to `0.0.0.0`.
* **HTTP 304 (Not Modified) Subscription Handling**: Properly recognized HTTP 304 responses during subscription updates. Retains existing configuration while updating metadata (ETag, bandwidth quota, timestamp), eliminating redundant kernel reloads and false error reports.
* **Pure Rust Kernel Discovery**: Replaced synchronous child process calls to `which` with `std::env::split_paths`, improving kernel discovery speed and portability across minimal environments without external tools.

#### 🚀 Memory Protection & High-Concurrency Performance
* **Log Console Memory Protection**: Introduced `MAX_BUFFER_LINES = 3000` auto-pruning to eliminate unbounded memory growth during long uptimes; migrated from `Vec` to `VecDeque` for $O(1)$ head eviction; batched incoming WebSocket log lines into `TextBuffer`.
* **Connections Lazy Pagination (Anti-Crash)**: Implemented chunked lazy loading (`CONN_PAGE_SIZE = 80`) with a `Load more connections... (remaining X)` capsule button, preventing GTK4 rendering freezes under high-concurrency workloads (e.g. BT/PT or thousands of open sockets).
* **In-Place Proxy Diff Updates**: Implemented in-place proxy group and node updates when structure matches, preventing scrollbar jumps and UI flickering during automatic or manual latency refreshes.
* **Universal Search Debounce**: Added 200ms debounce across Connections, Rules, and Logs search entries, avoiding continuous regex evaluation and frame drops during rapid typing.
* **Accurate Traffic Rates**: Consumed real-time speed metrics directly from the kernel WebSocket stream, eliminating speed calculation jitter and zero-drop anomalies caused by polling diffs.

#### 🎨 Native GNOME HIG & UI / UX Overhaul
* **Proxies View Architecture Refinement**:
  * Extracted proxy group header into a standalone native header (title, wrapped multi-line subtitle, test latency and refresh buttons) instead of embedding fake controls inside card lists.
  * Standardized proxy group switching using Libadwaita's native `gtk::DropDown`, eliminating hacky custom CSS and restoring system theme consistency.
  * Added single-connection in-place termination in the active connection list.
* **Kernel Logs View Toolbar & One-Click Export**:
  * Rebuilt top controls into a clean dual-row layout:
    * Row 1: Level filter dropdown (`All` / `Info` / `Warning` / `Error` / `Debug`) + keyword search entry.
    * Row 2: Compact icon toolbar with tooltips (`[⬇️ Auto-Scroll Toggle]`, `[📋 Copy]`, `[💾 Export]`, `[🗑️ Clear]`).
  * **One-Click Log Export**: Added direct export to user's download directory (`~/Downloads/gihomo-kernel-YYYYMMDD-HHMMSS.log`) with visual checkmark feedback and Toast confirmation.
  * Replaced copy text with green checkmark feedback animation; decluttered the view by removing redundant context menus.
* **Subscription Dialogs GNOME HIG Modernization**:
  * **Native Adaptive Dialog (`adw::Dialog`)**: Refactored both "Add Subscription" and "Edit Subscription" from fixed-size floating windows (`adw::Window` 520x580) into modern Libadwaita adaptive dialog sheets with `content_width: 360`.
  * **Standard HeaderBar Controls**: Replaced bottom action buttons with standard HeaderBar navigation: `[Cancel]` on the top-left and `[Add]` / `[Save]` on the top-right (with input validation and Enter key submission).
  * **Narrow Screen (360px) Fitting & Truncation Fixes**:
    * Added `ellipsize(End)` to node import guidance labels to prevent single long labels from exceeding the minimum container width.
    * Replaced the text "Paste from Clipboard" button with a compact icon button (`edit-paste-symbolic`) with tooltip.
    * Set `subtitle_lines(1)` on local file path rows to prevent horizontal overflow in narrow mobile/tiled views.

#### 📦 Packaging & Build
* Bumped project version to `1.0.2` across `Cargo.toml`, `Cargo.lock`, and Debian packaging scripts (`scripts/package-deb.sh`).
* Verified clean `.deb` package generation targeting `dist/gihomo_1.0.2_amd64.deb`.

## [1.0.1] - 2026-09-30

### 🛠️ Maintenance & Usability Improvements

#### 📋 Kernel Log Console Context Menu
* **Focused Right-Click Context Menu**: Replaced GTK4 `TextView`'s default bloated editor context menu with a clean, terminal-focused context menu containing:
  * **Copy**: Copies selected text if a selection exists; otherwise copies the entire console log buffer.
  * **Select All**: Selects all text currently displayed in the console buffer.
  * **Clear Console**: Clears in-memory log entries and the active text buffer.
* **Toolbar Streamlining**: Removed the standalone clear button from the top toolbar to prevent accidental clears when aiming for the copy button.

#### 🌐 Settings & Internationalization (i18n)
* **Language & Theme Dropdown Polish**: Removed parenthesized bilingual translation contrasts (`(System Default)`, `(Simplified Chinese)`, `(Light)`, `(Dark)`, `(英语)`), standardizing on clean and modern terminology in both language and color scheme selectors.
* **Safe Language Reloading**: Added `is_updating_lang` re-entrancy protection to eliminate recursive notification signals when updating language models dynamically.
* **Pango Markup Resolution**: Fixed Pango markup parse errors caused by unescaped ampersands (`&`) in `AdwPreferencesGroup` and `AdwActionRow` titles and subtitles (`settings_appearance`, `settings_net_ports`, `settings_kernel`, `settings_mixed_port_sub`, `conn_dst_addr`), allowing these sections to reliably switch to English without GTK markup warnings.

## [1.0.0] - 2026-09-30

### 🚀 Gihomo 1.0.0 Official Release (General Availability)

Gihomo is an ultra-lightweight (~200MB memory footprint), elegant, and high-performance native Mihomo (Clash.Meta) management client built from the ground up in pure Rust and GTK4 / Libadwaita following Clean Architecture principles, tailored specifically for Linux and GNOME desktop environments.

#### 🎨 Official GNOME HIG / Libadwaita Adaptive Split-View Architecture
* **Native Navigation Architecture**: Standard `AdwNavigationSplitView` + individual `AdwNavigationPage` structure following GNOME Settings standards, eliminating width lock and layout constraints down to 360px.
* **Strict Centered HeaderBars**: All 7 functional views (`Dashboard`, `Proxies`, `Rules`, `Connections`, `Logs`, `Subscriptions`, `Settings`) feature an independent `AdwHeaderBar` with `CenteringPolicy::Strict`.
* **Action Relocation & Decluttered Layout**: Consolidated primary action controls into header bars (`pack_end`) and contextual page areas; refreshed disconnect icons (`network-offline-symbolic`) and clean button groups.
* **Adaptive Narrow Layout Down to 360px**: Integrated `AdwBreakpoint` (`< 720px`) with automatic sidebar collapsing, `<` back-button navigation, wrapped metadata rows, and interior `AdwClamp` padding.

#### 🌐 Complete Internationalization (i18n) & Zero-Restart Hot-Switching
* Full bilingual support for **Simplified Chinese (`zh-CN`)** and **English (`en-US`)** with instant zero-restart dynamic switching in Preferences (`Ctrl+,`).
* Broadcast event channel architecture ensuring both main window and system tray synchronize simultaneously without consumer starvation.
* Automatic localization for backend system notifications, toast alerts, node counters, and dynamically formatted subtitles.

#### ⚡ Embedded Native Kernel Supervision & Process Safety
* Direct asynchronous child process supervision powered by Tokio runtime — zero dependencies on containers or virtual machines.
* Multi-tier kernel auto-discovery: Bundled binary (`/usr/lib/gihomo/bin/mihomo`) $\to$ User directory (`~/.local/share/art.artforge.Gihomo/bin/mihomo`) $\to$ System `$PATH`.
* Linux `PR_SET_PDEATHSIG` child protection combined with direct `libc::kill` POSIX signal handling eliminates orphan zombie processes and port conflicts.
* Coordinated exit teardown: automatically resets GNOME system proxy to direct mode upon exit, guaranteeing uninterrupted network connectivity.

#### 🛡️ Zero-Password Seamless TUN Mode & System Proxy
* Leverages Linux file capabilities (`CAP_NET_ADMIN` + `CAP_NET_BIND_SERVICE`) to manage TUN virtual network adapters without root privileges.
* FreeDesktop Polkit integration authorizes `systemd-resolved` D-Bus calls for DNS hijacking without repetitive sudo prompts.
* Live GNOME GSettings synchronization for system-wide HTTP/SOCKS proxy switching.

#### 📑 Three-in-One Multi-Dimensional Profile & Subscription Management
* **Remote Subscriptions**: Asynchronous remote downloading, ETag conditional caching, and `Subscription-UserInfo` traffic quota parsing (upload, download, total, and expiry date).
* **Proxy Share Links Batch Import**: 100% offline local parsing of Shadowsocks (`ss://`), VMess (`vmess://`), VLESS (`vless://` including Reality), Trojan (`trojan://`), and Hysteria 2 (`hysteria2://`, `hy2://`) with automatic clipboard sniffing, live rendering preview, and instant profile generation.
* **Local Profiles**: Direct import and management of local configuration YAML files.
* **Periodic Auto-Update Scheduler**: Native `adw::ComboRow` interval selector (Never, 30m, 1h, 2h, 6h, 12h, 24h) with background silent batch updating and hot-reloading.
* **High-Fidelity Merging**: Preserves inbound configuration, domain sniffer, custom hosts, geox mirrors, and specialized DNS routing directives.

#### 📊 Real-Time Telemetry & Throughput Gauges
* High-frequency WebSocket streaming from Mihomo's controller API with millisecond-grade upstream/downstream gauges and session bandwidth accumulators.
* System tray dynamic tooltip showing live network speed.

#### 🎯 Proxy Groups & Granular Node Latency Probing
* Real-time presentation of all proxy groups (Selector, Fallback, and URL-Test).
* Granular latency testing: group-wide parallel probing and individual node latency tests with color-coded badges (Green < 400ms, Orange 400-1000ms, Red timeout).

#### 🔍 Active Routing Rules Inspection & Rule Providers
* Instant fuzzy search across routing rules by domain suffix, IP-CIDR, GeoIP, policy target, or process name.
* Virtualized list rendering supporting tens of thousands of rules without UI stutter.
* External Rule Providers status tracking and one-click manual update triggers.

#### 🌐 Active Connection Monitoring & Management (Connections View)
* Real-time inspection of active TCP/UDP connection sessions with live speeds and cumulative bandwidth.
* Deep metadata inspection: source process, destination host/IP and port, inbound interface, matched rule, and proxy chains.
* Instant keyword search filtering, single-connection termination, and batch close-all with safe `adw::AlertDialog` confirmation.

#### 📜 Live Kernel Log Stream & Diagnostic Console (Logs View)
* Seamless dual-source logs: preloads recent disk history (`mihomo.log` last 200 lines) and streams live kernel events via WebSocket.
* Multi-level log filtering (All / Info / Warning / Error / Debug) and instant keyword search.
* Monospace console with color-coded syntax highlights, auto-scroll toggle, clear buffer, and one-click clipboard copy.

#### 🔔 Native D-Bus System Tray & Daemon Persistence
* Pure Rust `ksni` StatusNotifierItem (SNI) integration, natively compatible with GNOME Shell (AppIndicator), KDE Plasma, XFCE, and Sway.
* Comprehensive context menu: Open Window, System Proxy toggle, TUN toggle, Proxy Mode switcher (Rule / Global / Direct), and Safe Quit.
* Minimize-to-tray on window close, background daemon persistence (`gio::ApplicationHoldGuard`), and system login autostart (`--minimized`).

#### 🌍 Geo Database Manager
* GeoIP and GeoSite database presence, file size, and timestamp tracker with one-click online mirror updates.
