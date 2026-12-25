Name:           gihomo
Version:        1.4.0
Release:        1%{?dist}
Summary:        Modern native GTK4 + Libadwaita management client for Mihomo

License:        GPL-3.0-or-later
URL:            https://github.com/zhanmq-artforge/gihomo
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  rust >= 1.80
BuildRequires:  cargo
BuildRequires:  pkgconfig(gtk4) >= 4.12
BuildRequires:  pkgconfig(libadwaita-1) >= 1.5
BuildRequires:  pkgconfig(glib-2.0)
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib

Requires:       gtk4 >= 4.12
Requires:       libadwaita >= 1.5
Requires:       glib2
Requires:       libcap

%description
Gihomo is a modern native desktop client for Mihomo (Clash.Meta)
running directly on Linux and GNOME environments.
Features subscription management, node latency testing, GNOME system proxy
integration, kernel TUN mode toggle, and real-time network traffic monitoring.

%prep
%autosetup

%build
cargo build --release

%install
rm -rf %{buildroot}
install -D -p -m 0755 target/release/gihomo %{buildroot}%{_bindir}/gihomo
install -D -p -m 0755 assets/mihomo %{buildroot}%{_libdir}/gihomo/bin/mihomo
install -D -p -m 0755 data/gihomo-tun-helper %{buildroot}%{_libdir}/gihomo/gihomo-tun-helper
install -D -p -m 0644 data/art.artforge.Gihomo.desktop.in %{buildroot}%{_datadir}/applications/art.artforge.Gihomo.desktop
install -D -p -m 0644 data/icons/hicolor/scalable/apps/art.artforge.Gihomo.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/art.artforge.Gihomo.svg
install -D -p -m 0644 data/icons/hicolor/scalable/apps/art.artforge.Gihomo-blue.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/art.artforge.Gihomo-blue.svg
install -D -p -m 0644 data/icons/hicolor/scalable/apps/art.artforge.Gihomo-gray.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/art.artforge.Gihomo-gray.svg
install -D -p -m 0644 data/icons/hicolor/scalable/apps/art.artforge.Gihomo-green.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/art.artforge.Gihomo-green.svg
install -D -p -m 0644 data/icons/hicolor/scalable/apps/art.artforge.Gihomo-red.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/art.artforge.Gihomo-red.svg
install -D -p -m 0644 data/art.artforge.Gihomo.gschema.xml %{buildroot}%{_datadir}/glib-2.0/schemas/art.artforge.Gihomo.gschema.xml
install -D -p -m 0644 data/art.artforge.Gihomo.metainfo.xml.in %{buildroot}%{_datadir}/metainfo/art.artforge.Gihomo.metainfo.xml
install -D -p -m 0644 data/art.artforge.Gihomo.policy %{buildroot}%{_datadir}/polkit-1/actions/art.artforge.Gihomo.policy
install -D -p -m 0644 data/art.artforge.Gihomo.rules %{buildroot}%{_datadir}/polkit-1/rules.d/art.artforge.Gihomo.rules

%post
glib-compile-schemas %{_datadir}/glib-2.0/schemas &>/dev/null || :
update-desktop-database &>/dev/null || :
touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :

%postun
glib-compile-schemas %{_datadir}/glib-2.0/schemas &>/dev/null || :
update-desktop-database &>/dev/null || :
touch --no-create %{_datadir}/icons/hicolor &>/dev/null || :
gtk-update-icon-cache %{_datadir}/icons/hicolor &>/dev/null || :

%files
%license LICENSE*
%{_bindir}/gihomo
%caps(cap_net_admin,cap_net_bind_service=ep) %{_libdir}/gihomo/bin/mihomo
%{_libdir}/gihomo/gihomo-tun-helper
%{_datadir}/applications/art.artforge.Gihomo.desktop
%{_datadir}/icons/hicolor/scalable/apps/art.artforge.Gihomo*.svg
%{_datadir}/glib-2.0/schemas/art.artforge.Gihomo.gschema.xml
%{_datadir}/metainfo/art.artforge.Gihomo.metainfo.xml
%{_datadir}/polkit-1/actions/art.artforge.Gihomo.policy
%{_datadir}/polkit-1/rules.d/art.artforge.Gihomo.rules

%changelog
* Fri Dec 25 2026 zhanmq <zhanmq.china@gmail.com> - 1.4.0-1
- Hardened TUN helper with direct argv pkexec invocation and narrowed Polkit policy/rules (#11)
- Added pipe-EOF kernel supervisor with pid:starttime validation and bounded tail-seek log reading (#12)
- Bound DNS to 127.0.0.1:1053 and switched GNOME system proxy sync to event-driven glib::MainLoop (#13)
- Added atomic writes, GSettings window geometry persistence, editable ports, and custom kernel path (#14)
- Hardened StatusNotifierItem tray presence detection and graceful quit fallback (#15)
- Added AdwAboutDialog, primary menu, GActions, GtkShortcutsWindow, FileLauncher, and async FileDialog::save (#16)
- Added GTK4 accessibility labels, relations, descriptions, and separator role (#17)
- Converged release default log level to info and shrunk I18N write-lock scope (#18)
- Bumped MSRV to 1.80, fixed RPM caps, Arch install hooks, desktop/metainfo metadata, and KeyFile autostart (#19)
- Added strict shellcheck, metadata checks, pedantic AppStream CI validation, and Flatpak manifest (#20)

* Tue Nov 10 2026 zhanmq <zhanmq.china@gmail.com> - 1.3.3-1
- Added configurable time-based kernel log retention (2h, 1d, 3d, 7d, unlimited) with automated rolling cleanup
- Implemented 50MB active log rotation, bounded 256KB tail-seek log loading, and in-situ log clearing
- Optimized notification pipeline: singleton toast dismissal on new events to eliminate queue backlog
- Deduplicated identical rapid notification bursts within 1.5 seconds
- Suppressed redundant intermediate activation toasts during subscription reload and group delay testing
- Tuned toast display timeouts for snappy user feedback

* Tue Nov 10 2026 zhanmq <zhanmq.china@gmail.com> - 1.3.2-1
- Deduplicated batch proxy node latency testing across groups using minimal set-cover coverage (#10)
- Consolidated single notification lifecycle and single UI topology refresh during batch latency testing
- Integrated cargo-generate-rpm into GitHub Actions release workflow for automated RPM packaging
- Added post-installation and post-uninstallation scriptlets and capabilities in package metadata

* Tue Nov 10 2026 zhanmq <zhanmq.china@gmail.com> - 1.3.1-1
- Optimized Tokio multi-threaded runtime worker threads to 2 to minimize thread stack and memory allocator arena overhead
- Integrated proactive glibc heap memory trimming (malloc_trim) on window minimize to system tray, log clearing, and background maintenance
- Optimized URL percent decoding with zero heap allocation

* Mon Nov 09 2026 zhanmq <zhanmq.china@gmail.com> - 1.3.0-1
- Comprehensive VLESS protocol parser enhancements: Reality encryption (mlkem768x25519plus), spider-x, xhttp/splithttp transports, HTTP pseudo-header, and packet-encoding
- Robust RFC 3986 URL parsing with pre-split fragment handling for special characters, pipes, and Chinese labels
- Universal subscription normalization supporting Clash YAML, Base64 feeds, and plaintext share links
- Google Rust Style Guide full compliance: zero-allocation comparisons, idiomatic error contracts, and zero clippy warnings
- Multi-client User-Agent emulation for enhanced airport subscription compatibility

* Tue Oct 27 2026 zhanmq <zhanmq.china@gmail.com> - 1.2.0-1
- Unified single-node and concurrent batch latency test buttons with thunderbolt-symbolic icon
- Comprehensive codebase refactoring following the Google Rust Style Guide (P0-P3)
- Robust lock poisoning recovery in i18n subsystem to eliminate potential panic propagation
- Strongly-typed structured errors and named structs across core parser and infra layers
- Standardized idiomatic Rust getters across AppService, InfraService, and MihomoApiClient

* Thu Oct 08 2026 zhanmq <zhanmq.china@gmail.com> - 1.1.1-1
- Icon button for proxy node selection in proxies view
- Tooltip-based secondary description for dashboard preference groups
- Last updated timestamp for active subscription on dashboard
- One-click active subscription refresh button on dashboard with spinner

* Fri Oct 02 2026 zhanmq <zhanmq.china@gmail.com> - 1.1.0-1
- Single-instance D-Bus lifecycle, background daemon daemonization, and tray state resync
- Frequency-tiered sidebar navigation with GNOME HIG 1px separators
- System tray quick subscription switching submenu with live checkmark
- Proxies view responsive toolbar with full-width search and narrow breakpoint wrapping
- Granular single-node latency test buttons


* Tue Sep 29 2026 zhanmq <zhanmq.china@gmail.com> - 0.4.2-1
- Bind the Mihomo controller to loopback and persist a private random secret
- Isolate system proxy settings and preference writes from the GTK main loop
- Tighten application service boundaries and use typed application errors

* Sun Sep 27 2026 zhanmq <zhanmq.china@gmail.com> - 0.3.0-1
- Native D-Bus StatusNotifierItem (SNI) system tray integration (ksni)
- Comprehensive tray context menu: Open Dashboard, System Proxy toggle, TUN toggle, Proxy Mode switch, Quit
- Close-to-tray background daemon behavior with GLib hold guard
- Autostart at system login configuration with --minimized launch argument
- General settings tab for background behavior customization

* Sun Sep 27 2026 zhanmq <zhanmq.china@gmail.com> - 0.2.0-1
- Ubuntu Settings / Libadwaita adaptive split view navigation (AdwNavigationSplitView)
- Interactive loading spinners and sensitive feedback across kernel, proxies, and subscriptions
- Zero clippy warnings, complete bilingual localization hot-reload

* Sun Sep 27 2026 zhanmq <zhanmq.china@gmail.com> - 0.1.0-1
- Initial release of Gihomo v0.1.0 (Native Mihomo management client)
