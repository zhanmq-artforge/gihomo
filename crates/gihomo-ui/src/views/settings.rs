use std::cell::Cell;
use std::rc::Rc;

use adw::prelude::*;
use gtk4::{Button, Label, Orientation, ScrolledWindow, StringList};

use gihomo_app::AppService;

use crate::i18n::{
    current_language_config, current_theme_config, set_language, set_theme, tr, Language, ThemeMode,
};
use crate::APPLICATION_ID;

pub struct SettingsView {
    pub page: adw::NavigationPage,
    general_group: adw::PreferencesGroup,
    autostart_row: adw::SwitchRow,
    close_to_tray_row: adw::SwitchRow,
    auto_start_kernel_row: adw::SwitchRow,
    auto_restore_proxy_row: adw::SwitchRow,
    appearance_group: adw::PreferencesGroup,
    theme_row: adw::ComboRow,
    is_updating_theme: Rc<Cell<bool>>,
    lang_row: adw::ComboRow,
    is_updating_lang: Rc<Cell<bool>>,
    net_group: adw::PreferencesGroup,
    apply_ports_btn: Button,
    mixed_port_row: adw::SpinRow,
    controller_row: adw::SpinRow,
    kernel_group: adw::PreferencesGroup,
    kernel_path_row: adw::ActionRow,
    browse_kernel_btn: Button,
    reset_kernel_btn: Button,
    tun_cap_row: adw::ActionRow,
    tun_cap_badge: Label,
    btn_auth_tun: Button,
    open_config_btn: Button,
    logs_group: adw::PreferencesGroup,
    log_retention_row: adw::ComboRow,
    is_updating_log_retention: Rc<Cell<bool>>,
    log_size_row: adw::ActionRow,
    open_logs_btn: Button,
    clear_logs_btn: Button,
    geo_group: adw::PreferencesGroup,
    geoip_row: adw::ActionRow,
    geosite_row: adw::ActionRow,
    update_geo_btn: Button,
    about_group: adw::PreferencesGroup,
    about_row: adw::ActionRow,
    app_id_row: adw::ActionRow,
    version_row: adw::ActionRow,
    service: AppService,
}

impl SettingsView {
    pub fn new(service: AppService) -> Self {
        let header_bar = adw::HeaderBar::builder()
            .show_title(true)
            .centering_policy(adw::CenteringPolicy::Strict)
            .build();
        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.add_top_bar(&header_bar);

        let clamp = adw::Clamp::builder().maximum_size(700).build();
        let content_box = gtk4::Box::new(Orientation::Vertical, 16);
        content_box.set_margin_top(16);
        content_box.set_margin_bottom(24);
        content_box.set_margin_start(12);
        content_box.set_margin_end(12);

        // Group 1: General (Autostart & Tray)
        let general_group = adw::PreferencesGroup::builder()
            .title(tr("settings_general"))
            .description(tr("settings_general_desc"))
            .build();

        let autostart_row = adw::SwitchRow::builder()
            .title(tr("settings_autostart"))
            .subtitle(tr("settings_autostart_sub"))
            .title_lines(1)
            .subtitle_lines(1)
            .active(false)
            .build();

        let service_for_autostart = service.clone();
        let row_for_autostart = autostart_row.clone();
        glib::MainContext::default().spawn_local(async move {
            if let Ok(enabled) = service_for_autostart.autostart_enabled().await {
                row_for_autostart.set_active(enabled);
            }
        });
        let service_for_autostart = service.clone();
        autostart_row.connect_active_notify(move |row| {
            let active = row.is_active();
            let service = service_for_autostart.clone();
            glib::MainContext::default().spawn_local(async move {
                if let Err(error) = service.set_autostart(active).await {
                    tracing::warn!("Failed to update autostart setting: {}", error);
                }
            });
        });

        let close_to_tray_row = adw::SwitchRow::builder()
            .title(tr("settings_close_to_tray"))
            .subtitle(tr("settings_close_to_tray_sub"))
            .title_lines(1)
            .subtitle_lines(1)
            .active(crate::i18n::close_to_tray_config())
            .build();
        close_to_tray_row.connect_active_notify(|row| {
            crate::i18n::set_close_to_tray(row.is_active());
        });

        let auto_start_kernel_row = adw::SwitchRow::builder()
            .title(tr("settings_auto_start_kernel"))
            .subtitle(tr("settings_auto_start_kernel_sub"))
            .title_lines(1)
            .subtitle_lines(2)
            .active(crate::i18n::auto_start_kernel_config())
            .build();
        auto_start_kernel_row.connect_active_notify(|row| {
            crate::i18n::set_auto_start_kernel(row.is_active());
        });

        let auto_restore_proxy_row = adw::SwitchRow::builder()
            .title(tr("settings_auto_restore_proxy"))
            .subtitle(tr("settings_auto_restore_proxy_sub"))
            .title_lines(1)
            .subtitle_lines(2)
            .active(crate::i18n::auto_restore_proxy_config())
            .build();
        auto_restore_proxy_row.connect_active_notify(|row| {
            crate::i18n::set_auto_restore_proxy(row.is_active());
        });

        general_group.add(&autostart_row);
        general_group.add(&close_to_tray_row);
        general_group.add(&auto_start_kernel_row);
        general_group.add(&auto_restore_proxy_row);

        // Group 2: Appearance & Language
        let appearance_group = adw::PreferencesGroup::builder()
            .title(tr("settings_appearance"))
            .description(tr("settings_appearance_desc"))
            .build();

        // Theme ComboRow
        let theme_row = adw::ComboRow::builder().title(tr("settings_theme")).build();

        let theme_model =
            StringList::new(&[tr("theme_system"), tr("theme_light"), tr("theme_dark")]);
        theme_row.set_model(Some(&theme_model));
        theme_row.set_selected(current_theme_config().to_index());

        let is_updating_theme = Rc::new(Cell::new(false));
        let is_updating_theme_clone = is_updating_theme.clone();
        theme_row.connect_selected_notify(move |row| {
            if is_updating_theme_clone.get() {
                return;
            }
            let selected = row.selected();
            let theme = ThemeMode::from_index(selected);
            set_theme(theme);
        });

        // Language ComboRow
        let lang_row = adw::ComboRow::builder()
            .title(tr("settings_language"))
            .build();

        let lang_model = StringList::new(&[tr("lang_system"), "简体中文", "English"]);
        lang_row.set_model(Some(&lang_model));
        lang_row.set_selected(current_language_config().to_index());

        let is_updating_lang = Rc::new(Cell::new(false));
        let is_updating_lang_clone = is_updating_lang.clone();
        lang_row.connect_selected_notify(move |row| {
            if is_updating_lang_clone.get() {
                return;
            }
            let selected = row.selected();
            let lang = Language::from_index(selected);
            set_language(lang);
        });

        appearance_group.add(&theme_row);
        appearance_group.add(&lang_row);

        // Group 2: Network & Ports
        let net_group = adw::PreferencesGroup::builder()
            .title(tr("settings_net_ports"))
            .description(tr("settings_net_ports_desc"))
            .build();

        let mixed_port_row = adw::SpinRow::with_range(1024.0, 65535.0, 1.0);
        mixed_port_row.set_title(tr("settings_mixed_port"));
        mixed_port_row.set_subtitle(tr("settings_mixed_port_sub"));
        mixed_port_row.set_title_lines(1);
        mixed_port_row.set_subtitle_lines(1);
        mixed_port_row.set_numeric(true);
        mixed_port_row.set_digits(0);
        mixed_port_row.set_value(f64::from(service.mixed_port()));

        let controller_row = adw::SpinRow::with_range(1024.0, 65535.0, 1.0);
        controller_row.set_title(tr("settings_controller"));
        controller_row.set_subtitle(tr("settings_controller_sub"));
        controller_row.set_title_lines(1);
        controller_row.set_subtitle_lines(1);
        controller_row.set_numeric(true);
        controller_row.set_digits(0);
        controller_row.set_value(f64::from(service.controller_port()));

        let apply_ports_btn = Button::builder()
            .label(crate::window::tr_bi("应用", "Apply"))
            .valign(gtk4::Align::Center)
            .css_classes(["suggested-action"])
            .build();

        {
            let svc = service.clone();
            let mixed_row = mixed_port_row.clone();
            let ctrl_row = controller_row.clone();
            let btn = apply_ports_btn.clone();
            apply_ports_btn.connect_clicked(move |_| {
                let mixed = mixed_row.value().round() as u16;
                let controller = ctrl_row.value().round() as u16;
                if mixed == controller {
                    svc.emit_event(gihomo_app::AppEvent::ErrorOccurred(
                        crate::window::tr_bi(
                            "混合端口与控制端口不能相同",
                            "Mixed port and controller port must differ",
                        )
                        .to_string(),
                    ));
                    return;
                }

                btn.set_sensitive(false);
                let svc_inner = svc.clone();
                let btn_inner = btn.clone();
                glib::MainContext::default().spawn_local(async move {
                    match svc_inner.set_ports(mixed, controller).await {
                        Ok(()) => {
                            crate::i18n::set_ports(mixed, controller);
                            svc_inner.emit_event(gihomo_app::AppEvent::Notification(
                                crate::window::tr_bi(
                                    "端口设置已保存并应用",
                                    "Port settings saved and applied",
                                )
                                .to_string(),
                            ));
                        }
                        Err(err) => {
                            svc_inner.emit_event(gihomo_app::AppEvent::ErrorOccurred(format!(
                                "{}: {}",
                                crate::window::tr_bi(
                                    "应用端口设置失败",
                                    "Failed to apply port settings"
                                ),
                                err
                            )));
                        }
                    }
                    btn_inner.set_sensitive(true);
                });
            });
        }

        net_group.set_header_suffix(Some(&apply_ports_btn));
        net_group.add(&mixed_port_row);
        net_group.add(&controller_row);

        // Group 3: Mihomo Kernel & Privileges
        let kernel_group = adw::PreferencesGroup::builder()
            .title(tr("settings_kernel"))
            .description(tr("settings_kernel_desc"))
            .build();

        let kernel_bin_path = format_kernel_path_subtitle(&service);

        let kernel_path_row = adw::ActionRow::builder()
            .title(tr("settings_kernel_path"))
            .subtitle(&kernel_bin_path)
            .title_lines(1)
            .subtitle_lines(1)
            .build();

        let browse_kernel_label = crate::window::tr_bi("选择内核文件", "Select kernel binary");
        let browse_kernel_btn = Button::builder()
            .icon_name("document-open-symbolic")
            .tooltip_text(browse_kernel_label)
            .valign(gtk4::Align::Center)
            .css_classes(["flat"])
            .build();
        browse_kernel_btn
            .update_property(&[gtk4::accessible::Property::Label(browse_kernel_label)]);

        let reset_kernel_label = crate::window::tr_bi("恢复自动检测", "Reset to auto-detect");
        let reset_kernel_btn = Button::builder()
            .icon_name("edit-undo-symbolic")
            .tooltip_text(reset_kernel_label)
            .valign(gtk4::Align::Center)
            .css_classes(["flat"])
            .sensitive(service.custom_kernel_path().is_some())
            .build();
        reset_kernel_btn.update_property(&[gtk4::accessible::Property::Label(reset_kernel_label)]);

        let open_config_btn = Button::builder()
            .label(tr("btn_open_config_dir"))
            .valign(gtk4::Align::Center)
            .css_classes(["flat"])
            .build();

        let mihomo_dir = service.mihomo_dir();
        open_config_btn.connect_clicked(move |btn| {
            launch_directory(btn, &mihomo_dir);
        });

        kernel_path_row.add_suffix(&browse_kernel_btn);
        kernel_path_row.add_suffix(&reset_kernel_btn);
        kernel_path_row.add_suffix(&open_config_btn);
        kernel_group.add(&kernel_path_row);

        // TUN Capabilities Row
        let tun_cap_row = adw::ActionRow::builder()
            .title(tr("settings_tun_cap"))
            .title_lines(1)
            .subtitle_lines(1)
            .build();

        let tun_cap_badge = Label::builder()
            .label("...")
            .css_classes(["pill", "caption"])
            .valign(gtk4::Align::Center)
            .build();
        tun_cap_badge.update_property(&[gtk4::accessible::Property::Description(tr(
            "settings_tun_cap",
        ))]);

        let btn_auth_tun = Button::builder()
            .label(tr("btn_authorize_tun"))
            .valign(gtk4::Align::Center)
            .css_classes(["suggested-action"])
            .visible(false)
            .build();

        // Wire Browse custom kernel binary button
        {
            let svc = service.clone();
            let row = kernel_path_row.clone();
            let reset_btn = reset_kernel_btn.clone();
            let badge = tun_cap_badge.clone();
            let auth_btn = btn_auth_tun.clone();
            browse_kernel_btn.connect_clicked(move |btn| {
                let parent_win = btn.root().and_then(|r| r.downcast::<gtk4::Window>().ok());
                let dialog = gtk4::FileDialog::builder()
                    .title(crate::window::tr_bi("选择内核文件", "Select kernel binary"))
                    .modal(true)
                    .build();

                let svc_cb = svc.clone();
                let row_cb = row.clone();
                let reset_cb = reset_btn.clone();
                let badge_cb = badge.clone();
                let auth_cb = auth_btn.clone();
                dialog.open(parent_win.as_ref(), gio::Cancellable::NONE, move |res| {
                    let file = match res {
                        Ok(f) => f,
                        Err(err)
                            if err.matches(gtk4::DialogError::Dismissed)
                                || err.matches(gtk4::DialogError::Cancelled) =>
                        {
                            return;
                        }
                        Err(err) => {
                            svc_cb.emit_event(gihomo_app::AppEvent::ErrorOccurred(err.to_string()));
                            return;
                        }
                    };

                    if let Some(path) = file.path() {
                        crate::i18n::set_custom_kernel_path(path.to_string_lossy().to_string());
                        svc_cb.set_custom_kernel_path(Some(path));
                        row_cb.set_subtitle(&format_kernel_path_subtitle(&svc_cb));
                        reset_cb.set_sensitive(true);
                        refresh_tun_cap_badge(&svc_cb, &badge_cb, &auth_cb);
                        svc_cb.emit_event(gihomo_app::AppEvent::Notification(
                            crate::window::tr_bi(
                                "已更新自定义内核路径（重启内核生效）",
                                "Custom kernel path updated (restart kernel to apply)",
                            )
                            .to_string(),
                        ));
                    }
                });
            });
        }

        // Wire Reset kernel path to auto-detect button
        {
            let svc = service.clone();
            let row = kernel_path_row.clone();
            let reset_btn = reset_kernel_btn.clone();
            let badge = tun_cap_badge.clone();
            let auth_btn = btn_auth_tun.clone();
            reset_kernel_btn.connect_clicked(move |_| {
                crate::i18n::set_custom_kernel_path(String::new());
                svc.set_custom_kernel_path(None);
                row.set_subtitle(&format_kernel_path_subtitle(&svc));
                reset_btn.set_sensitive(false);
                refresh_tun_cap_badge(&svc, &badge, &auth_btn);
                svc.emit_event(gihomo_app::AppEvent::Notification(
                    crate::window::tr_bi(
                        "已恢复自动检测内核路径（重启内核生效）",
                        "Kernel path reset to auto-detect (restart kernel to apply)",
                    )
                    .to_string(),
                ));
            });
        }

        let open_logs_btn = Button::builder()
            .label(tr("btn_open_log_dir"))
            .valign(gtk4::Align::Center)
            .css_classes(["flat"])
            .build();

        let logs_dir = service.logs_dir();
        open_logs_btn.connect_clicked(move |btn| {
            launch_directory(btn, &logs_dir);
        });

        // Wire TUN Auth Button
        {
            let service_clone = service.clone();
            let badge_clone = tun_cap_badge.clone();
            let btn_clone = btn_auth_tun.clone();

            btn_auth_tun.connect_clicked(move |_| {
                let service = service_clone.clone();
                let badge = badge_clone.clone();
                let btn = btn_clone.clone();

                btn_clone.set_sensitive(false);
                glib::MainContext::default().spawn_local(async move {
                    if let Err(err) = service.request_tun_permissions().await {
                        service.emit_event(gihomo_app::AppEvent::ErrorOccurred(err.to_string()));
                    }
                    let cap_ok = service.check_tun_capabilities().await;
                    if cap_ok {
                        badge.set_label(tr("settings_tun_cap_granted"));
                        badge.set_css_classes(&["pill", "caption", "success"]);
                        btn.set_visible(false);
                    } else {
                        badge.set_label(tr("settings_tun_cap_missing"));
                        badge.set_css_classes(&["pill", "caption", "error"]);
                        btn.set_visible(true);
                    }
                    btn.set_sensitive(true);
                });
            });
        }

        // Initial TUN check
        {
            let service_clone = service.clone();
            let badge_clone = tun_cap_badge.clone();
            let btn_clone = btn_auth_tun.clone();

            glib::MainContext::default().spawn_local(async move {
                let cap_ok = service_clone.check_tun_capabilities().await;
                if cap_ok {
                    badge_clone.set_label(tr("settings_tun_cap_granted"));
                    badge_clone.set_css_classes(&["pill", "caption", "success"]);
                    btn_clone.set_visible(false);
                } else {
                    badge_clone.set_label(tr("settings_tun_cap_missing"));
                    badge_clone.set_css_classes(&["pill", "caption", "error"]);
                    btn_clone.set_visible(true);
                }
            });
        }

        tun_cap_row.add_suffix(&tun_cap_badge);
        tun_cap_row.add_suffix(&btn_auth_tun);
        kernel_group.add(&tun_cap_row);

        // Group 4: Runtime Logs & Retention
        let logs_group = adw::PreferencesGroup::builder()
            .title(tr("settings_logs"))
            .description(tr("settings_logs_desc"))
            .build();

        let log_retention_row = adw::ComboRow::builder()
            .title(tr("settings_log_retention"))
            .subtitle(tr("settings_log_retention_sub"))
            .build();

        let retention_model = StringList::new(&[
            tr("log_retention_2h"),
            tr("log_retention_1d"),
            tr("log_retention_3d"),
            tr("log_retention_7d"),
            tr("log_retention_unlimited"),
        ]);
        log_retention_row.set_model(Some(&retention_model));
        log_retention_row.set_selected(crate::i18n::current_log_retention().to_index());

        let is_updating_log_retention = Rc::new(Cell::new(false));
        let is_updating_log_retention_clone = is_updating_log_retention.clone();

        let log_size_row = adw::ActionRow::builder()
            .title(tr("settings_log_size"))
            .subtitle("...")
            .build();

        let clear_logs_btn = Button::builder()
            .label(tr("btn_clear_logs"))
            .valign(gtk4::Align::Center)
            .css_classes(["destructive-action"])
            .build();

        log_size_row.add_suffix(&open_logs_btn);
        log_size_row.add_suffix(&clear_logs_btn);

        logs_group.add(&log_retention_row);
        logs_group.add(&log_size_row);

        // Fetch initial log size
        {
            let svc = service.clone();
            let size_row = log_size_row.clone();
            glib::MainContext::default().spawn_local(async move {
                let size = svc.kernel_logs_total_size().await;
                size_row.set_subtitle(&gihomo_core::SubscriptionUserInfo::format_bytes(size));
            });
        }

        // Wire Log Retention ComboRow
        {
            let service_clone = service.clone();
            let size_row = log_size_row.clone();
            let is_updating = is_updating_log_retention_clone;
            log_retention_row.connect_selected_notify(move |row| {
                if is_updating.get() {
                    return;
                }
                let selected = row.selected();
                let retention = gihomo_core::LogRetention::from_index(selected);
                crate::i18n::set_log_retention(retention);

                let svc = service_clone.clone();
                let sz_row = size_row.clone();
                glib::MainContext::default().spawn_local(async move {
                    let _ = svc.maintain_kernel_logs(retention).await;
                    let size = svc.kernel_logs_total_size().await;
                    sz_row.set_subtitle(&gihomo_core::SubscriptionUserInfo::format_bytes(size));
                });
            });
        }

        // Wire Clear Logs Button
        {
            let service_clone = service.clone();
            let size_row = log_size_row.clone();
            clear_logs_btn.connect_clicked(move |_| {
                let svc = service_clone.clone();
                let sz_row = size_row.clone();
                glib::MainContext::default().spawn_local(async move {
                    if let Err(e) = svc.clear_all_kernel_logs().await {
                        tracing::warn!("Failed to clear kernel logs: {}", e);
                    }
                    let size = svc.kernel_logs_total_size().await;
                    sz_row.set_subtitle(&gihomo_core::SubscriptionUserInfo::format_bytes(size));
                });
            });
        }

        // Group 5: Geo Database Management
        let geo_group = adw::PreferencesGroup::builder()
            .title(tr("settings_geo"))
            .description(tr("settings_geo_desc"))
            .build();

        let geoip_row = adw::ActionRow::builder()
            .title("GeoIP (geoip.metadb)")
            .subtitle(tr("geo_checking"))
            .build();

        let geosite_row = adw::ActionRow::builder()
            .title("GeoSite (geosite.dat)")
            .subtitle(tr("geo_checking"))
            .build();

        let update_geo_btn = Button::builder()
            .label(tr("btn_update_geo"))
            .valign(gtk4::Align::Center)
            .css_classes(["suggested-action"])
            .build();

        geo_group.set_header_suffix(Some(&update_geo_btn));
        geo_group.add(&geoip_row);
        geo_group.add(&geosite_row);

        // Initial Geo DB status fetch
        {
            let svc = service.clone();
            let gip = geoip_row.clone();
            let gst = geosite_row.clone();
            glib::MainContext::default().spawn_local(async move {
                let infos = svc.geo_databases().await;
                for info in &infos {
                    let sub = format_geo_info(info);
                    if info.name == "GeoIP" {
                        gip.set_subtitle(&sub);
                    } else if info.name == "GeoSite" {
                        gst.set_subtitle(&sub);
                    }
                }
            });
        }

        // Wire Update Geo Button
        {
            let service_clone = service.clone();
            let btn_clone = update_geo_btn.clone();
            let gip_clone = geoip_row.clone();
            let gst_clone = geosite_row.clone();
            update_geo_btn.connect_clicked(move |_| {
                btn_clone.set_sensitive(false);
                btn_clone.set_label(tr("sub_refreshing"));
                let service = service_clone.clone();
                let btn = btn_clone.clone();
                let gip = gip_clone.clone();
                let gst = gst_clone.clone();
                glib::MainContext::default().spawn_local(async move {
                    let _ = service.update_geo_databases().await;
                    let infos = service.geo_databases().await;
                    for info in &infos {
                        let sub = format_geo_info(info);
                        if info.name == "GeoIP" {
                            gip.set_subtitle(&sub);
                        } else if info.name == "GeoSite" {
                            gst.set_subtitle(&sub);
                        }
                    }
                    btn.set_label(tr("btn_update_geo"));
                    btn.set_sensitive(true);
                });
            });
        }

        // Group 5: About
        let about_group = adw::PreferencesGroup::builder()
            .title(tr("settings_about"))
            .build();

        let app_id_row = adw::ActionRow::builder()
            .title(tr("settings_app_id"))
            .subtitle(APPLICATION_ID)
            .title_lines(1)
            .subtitle_lines(1)
            .build();

        let version_row = adw::ActionRow::builder()
            .title(tr("settings_version"))
            .subtitle(env!("CARGO_PKG_VERSION"))
            .title_lines(1)
            .subtitle_lines(1)
            .build();

        let about_row = adw::ActionRow::builder()
            .title(crate::window::tr_bi("关于 Gihomo", "About Gihomo"))
            .activatable(true)
            .title_lines(1)
            .build();
        about_row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
        about_row.connect_activated(|row| {
            crate::window::show_about_dialog(row);
        });

        about_group.add(&app_id_row);
        about_group.add(&version_row);
        about_group.add(&about_row);

        // Assemble
        content_box.append(&general_group);
        content_box.append(&appearance_group);
        content_box.append(&net_group);
        content_box.append(&kernel_group);
        content_box.append(&logs_group);
        content_box.append(&geo_group);
        content_box.append(&about_group);

        clamp.set_child(Some(&content_box));

        let scrolled = ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vscrollbar_policy(gtk4::PolicyType::Automatic)
            .vexpand(true)
            .hexpand(true)
            .child(&clamp)
            .build();

        toolbar_view.set_content(Some(&scrolled));

        let page = adw::NavigationPage::builder()
            .title(tr("tab_settings"))
            .tag("settings")
            .child(&toolbar_view)
            .build();

        Self {
            page,
            general_group,
            autostart_row,
            close_to_tray_row,
            auto_start_kernel_row,
            auto_restore_proxy_row,
            appearance_group,
            theme_row,
            is_updating_theme,
            lang_row,
            is_updating_lang,
            net_group,
            apply_ports_btn,
            mixed_port_row,
            controller_row,
            kernel_group,
            kernel_path_row,
            browse_kernel_btn,
            reset_kernel_btn,
            tun_cap_row,
            tun_cap_badge,
            btn_auth_tun,
            open_config_btn,
            logs_group,
            log_retention_row,
            is_updating_log_retention,
            log_size_row,
            open_logs_btn,
            clear_logs_btn,
            geo_group,
            geoip_row,
            geosite_row,
            update_geo_btn,
            about_group,
            about_row,
            app_id_row,
            version_row,
            service,
        }
    }

    pub fn update_ui_text(&self) {
        self.page.set_title(tr("tab_settings"));
        self.general_group.set_title(tr("settings_general"));
        self.general_group
            .set_description(Some(tr("settings_general_desc")));
        self.autostart_row.set_title(tr("settings_autostart"));
        self.autostart_row
            .set_subtitle(tr("settings_autostart_sub"));
        self.close_to_tray_row
            .set_title(tr("settings_close_to_tray"));
        self.close_to_tray_row
            .set_subtitle(tr("settings_close_to_tray_sub"));
        self.auto_start_kernel_row
            .set_title(tr("settings_auto_start_kernel"));
        self.auto_start_kernel_row
            .set_subtitle(tr("settings_auto_start_kernel_sub"));
        self.auto_restore_proxy_row
            .set_title(tr("settings_auto_restore_proxy"));
        self.auto_restore_proxy_row
            .set_subtitle(tr("settings_auto_restore_proxy_sub"));

        self.appearance_group.set_title(tr("settings_appearance"));
        self.appearance_group
            .set_description(Some(tr("settings_appearance_desc")));
        self.theme_row.set_title(tr("settings_theme"));
        let selected_theme = current_theme_config().to_index();
        self.is_updating_theme.set(true);
        let theme_model =
            StringList::new(&[tr("theme_system"), tr("theme_light"), tr("theme_dark")]);
        self.theme_row.set_model(Some(&theme_model));
        self.theme_row.set_selected(selected_theme);
        self.is_updating_theme.set(false);

        self.lang_row.set_title(tr("settings_language"));
        let selected_lang = current_language_config().to_index();
        self.is_updating_lang.set(true);
        let lang_model = StringList::new(&[tr("lang_system"), "简体中文", "English"]);
        self.lang_row.set_model(Some(&lang_model));
        self.lang_row.set_selected(selected_lang);
        self.is_updating_lang.set(false);

        self.net_group.set_title(tr("settings_net_ports"));
        self.net_group
            .set_description(Some(tr("settings_net_ports_desc")));
        self.apply_ports_btn
            .set_label(crate::window::tr_bi("应用", "Apply"));
        self.mixed_port_row.set_title(tr("settings_mixed_port"));
        self.mixed_port_row
            .set_subtitle(tr("settings_mixed_port_sub"));
        self.controller_row.set_title(tr("settings_controller"));
        self.controller_row
            .set_subtitle(tr("settings_controller_sub"));

        self.kernel_group.set_title(tr("settings_kernel"));
        self.kernel_group
            .set_description(Some(tr("settings_kernel_desc")));
        self.kernel_path_row.set_title(tr("settings_kernel_path"));
        self.kernel_path_row
            .set_subtitle(&format_kernel_path_subtitle(&self.service));
        let browse_label = crate::window::tr_bi("选择内核文件", "Select kernel binary");
        self.browse_kernel_btn.set_tooltip_text(Some(browse_label));
        self.browse_kernel_btn
            .update_property(&[gtk4::accessible::Property::Label(browse_label)]);
        let reset_label = crate::window::tr_bi("恢复自动检测", "Reset to auto-detect");
        self.reset_kernel_btn.set_tooltip_text(Some(reset_label));
        self.reset_kernel_btn
            .update_property(&[gtk4::accessible::Property::Label(reset_label)]);
        self.tun_cap_row.set_title(tr("settings_tun_cap"));
        self.tun_cap_badge
            .update_property(&[gtk4::accessible::Property::Description(tr(
                "settings_tun_cap",
            ))]);
        self.btn_auth_tun.set_label(tr("btn_authorize_tun"));
        self.open_config_btn.set_label(tr("btn_open_config_dir"));

        refresh_tun_cap_badge(&self.service, &self.tun_cap_badge, &self.btn_auth_tun);

        self.logs_group.set_title(tr("settings_logs"));
        self.logs_group
            .set_description(Some(tr("settings_logs_desc")));
        self.log_retention_row
            .set_title(tr("settings_log_retention"));
        self.log_retention_row
            .set_subtitle(tr("settings_log_retention_sub"));
        self.log_size_row.set_title(tr("settings_log_size"));
        self.open_logs_btn.set_label(tr("btn_open_log_dir"));
        self.clear_logs_btn.set_label(tr("btn_clear_logs"));

        let selected_retention = crate::i18n::current_log_retention().to_index();
        self.is_updating_log_retention.set(true);
        let retention_model = StringList::new(&[
            tr("log_retention_2h"),
            tr("log_retention_1d"),
            tr("log_retention_3d"),
            tr("log_retention_7d"),
            tr("log_retention_unlimited"),
        ]);
        self.log_retention_row.set_model(Some(&retention_model));
        self.log_retention_row.set_selected(selected_retention);
        self.is_updating_log_retention.set(false);

        let svc_logs = self.service.clone();
        let size_row = self.log_size_row.clone();
        glib::MainContext::default().spawn_local(async move {
            let size = svc_logs.kernel_logs_total_size().await;
            size_row.set_subtitle(&gihomo_core::SubscriptionUserInfo::format_bytes(size));
        });

        self.geo_group.set_title(tr("settings_geo"));
        self.geo_group
            .set_description(Some(tr("settings_geo_desc")));
        self.update_geo_btn.set_label(tr("btn_update_geo"));
        self.update_geo_status();

        self.about_group.set_title(tr("settings_about"));
        self.about_row
            .set_title(crate::window::tr_bi("关于 Gihomo", "About Gihomo"));
        self.app_id_row.set_title(tr("settings_app_id"));
        self.version_row.set_title(tr("settings_version"));
    }

    pub fn update_geo_status(&self) {
        let service = self.service.clone();
        let gip = self.geoip_row.clone();
        let gst = self.geosite_row.clone();
        glib::MainContext::default().spawn_local(async move {
            let infos = service.geo_databases().await;
            for info in &infos {
                let sub = format_geo_info(info);
                if info.name == "GeoIP" {
                    gip.set_subtitle(&sub);
                } else if info.name == "GeoSite" {
                    gst.set_subtitle(&sub);
                }
            }
        });
    }
}

fn format_kernel_path_subtitle(service: &AppService) -> String {
    if let Some(custom) = service.custom_kernel_path() {
        let custom_tag = crate::window::tr_bi("自定义", "Custom");
        if custom.is_file() {
            format!("{} ({})", custom.display(), custom_tag)
        } else {
            format!("{} ({})", custom.display(), tr("kernel_not_found"))
        }
    } else {
        service
            .find_kernel_binary()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| tr("kernel_not_found").to_string())
    }
}

fn refresh_tun_cap_badge(service: &AppService, badge: &Label, btn: &Button) {
    let svc = service.clone();
    let badge = badge.clone();
    let btn = btn.clone();
    glib::MainContext::default().spawn_local(async move {
        let cap_ok = svc.check_tun_capabilities().await;
        if cap_ok {
            badge.set_label(tr("settings_tun_cap_granted"));
            badge.set_css_classes(&["pill", "caption", "success"]);
            btn.set_visible(false);
        } else {
            badge.set_label(tr("settings_tun_cap_missing"));
            badge.set_css_classes(&["pill", "caption", "error"]);
            btn.set_visible(true);
        }
    });
}

fn launch_directory(parent_widget: &impl IsA<gtk4::Widget>, dir: &std::path::Path) {
    let parent_win = parent_widget
        .root()
        .and_then(|r| r.downcast::<gtk4::Window>().ok());
    let file = gio::File::for_path(dir);
    let launcher = gtk4::FileLauncher::new(Some(&file));
    launcher.launch(parent_win.as_ref(), gio::Cancellable::NONE, |res| {
        if let Err(err) = res {
            tracing::warn!("Failed to launch directory: {}", err);
        }
    });
}

fn format_geo_info(info: &gihomo_core::GeoDatabaseInfo) -> String {
    if info.exists {
        let size_mb = info.size_bytes as f64 / (1024.0 * 1024.0);
        let mtime = info
            .updated_at
            .map(|t| {
                t.with_timezone(&chrono::Local)
                    .format("%Y-%m-%d %H:%M")
                    .to_string()
            })
            .unwrap_or_else(|| tr("geo_db_unknown").to_string());
        tr("geo_db_info")
            .replace("{size}", &format!("{:.2}", size_mb))
            .replace("{time}", &mtime)
    } else {
        tr("geo_not_installed").to_string()
    }
}
