use super::*;
use crate::providers::ProviderId;

impl StudioApp {
    pub(super) fn settings_page(&mut self, ui: &mut egui::Ui) {
        let language = self.language();
        let mut changed = false;
        let mut requested_theme = None;
        let mut open_theme_studio = false;
        let themes = self.available_themes();
        if let Some(error) = &self.settings_error {
            ui.colored_label(egui::Color32::from_rgb(196, 64, 64), error);
            ui.add_space(8.0);
        }
        settings_scroll_area(ui, |ui| {
            section(ui, language.text("General"), |ui| {
                let prefs = &mut self.settings.alerts;
                changed |= ui
                    .checkbox(&mut prefs.enabled, "Subscription notifications")
                    .changed();
                if prefs.enabled {
                    changed |= ui.checkbox(&mut prefs.reset, "Quota resets").changed();
                    changed |= ui
                        .checkbox(&mut prefs.failures, "Repeated failures")
                        .changed();
                    changed |= ui
                        .add(
                            egui::Slider::new(
                                &mut prefs.warning,
                                1..=prefs.critical.saturating_sub(1),
                            )
                            .text("Warning %"),
                        )
                        .changed();
                    changed |= ui
                        .add(
                            egui::Slider::new(
                                &mut prefs.critical,
                                prefs.warning.saturating_add(1)..=99,
                            )
                            .text("Critical %"),
                        )
                        .changed();
                }
                setting_row(
                    ui,
                    language.text("Update frequency"),
                    language.text("How often provider usage is refreshed"),
                    |ui| {
                        ui.label(language.text("minutes"));
                        let mut minutes = self.settings.poll_interval_ms / POLL_1_MIN;
                        if ui
                            .push_id(
                                ("poll_interval", self.poll_interval_editor_generation),
                                |ui| {
                                    NumberField::new(&mut minutes)
                                        .range(1..=app_settings::MAX_POLL_MINUTES)
                                        .speed(1.0)
                                        .show(ui, 100.0)
                                },
                            )
                            .inner
                            .changed()
                        {
                            self.settings.poll_interval_ms = minutes * POLL_1_MIN;
                            changed = true;
                        }
                        if ui.button(language.text("Refresh now")).clicked() {
                            self.request_refresh();
                        }
                    },
                );
                setting_separator(ui);
                setting_row(
                    ui,
                    language.text("Start with Windows"),
                    language.text("Launch the monitor when you sign in"),
                    |ui| {
                        if Toggle::new(&mut self.startup_enabled)
                            .labels(language.text("Enabled"), language.text("Disabled"))
                            .show(ui)
                            .changed()
                        {
                            crate::window::set_startup_enabled(self.startup_enabled);
                        }
                    },
                );
            });
            section(ui, language.text("Providers"), |ui| {
                for (index, descriptor) in PROVIDER_DESCRIPTORS.iter().enumerate() {
                    if index > 0 {
                        setting_separator(ui);
                    }
                    setting_row_with_mark(
                        ui,
                        provider_mark_glyph(descriptor.id),
                        language.text(descriptor.display_name),
                        language.text(descriptor.settings_description),
                        |ui| {
                            let mut enabled = self.settings.provider_enabled(descriptor.id);
                            if Toggle::new(&mut enabled)
                                .labels(language.text("Enabled"), language.text("Disabled"))
                                .show(ui)
                                .changed()
                            {
                                changed |= self.settings.toggle_provider(descriptor.id);
                            }
                        },
                    );
                    if matches!(descriptor.id, ProviderId::Claude | ProviderId::Codex) {
                        let enabled = self.settings.provider_enabled(descriptor.id);
                        let accounts = match descriptor.id {
                            ProviderId::Claude => &mut self.settings.accounts.claude,
                            _ => &mut self.settings.accounts.codex,
                        };
                        ui.push_id(descriptor.key, |ui| {
                            changed |= account_settings(
                                ui,
                                descriptor.id,
                                accounts,
                                self.usage.as_ref(),
                                enabled,
                                language,
                                self.owner,
                            );
                        });
                    }
                }
            });
            section(ui, language.text("Display"), |ui| {
                setting_row(
                    ui,
                    language.text("Usage direction"),
                    language.text("Count down what is left in supported themes"),
                    |ui| {
                        changed |= Toggle::new(&mut self.settings.usage_countdown)
                            .labels(language.text("Remaining"), language.text("Used"))
                            .show(ui)
                            .changed();
                    },
                );
                setting_separator(ui);
                setting_row(
                    ui,
                    language.text("Lock in taskbar"),
                    language.text("Keep the widget docked; never float automatically"),
                    |ui| {
                        changed |= Toggle::new(&mut self.settings.lock_taskbar)
                            .labels(language.text("Locked"), language.text("Floating"))
                            .show(ui)
                            .changed();
                    },
                );
                setting_separator(ui);
                setting_row(
                    ui,
                    language.text("Language"),
                    language.text("Language used by the app and widget"),
                    |ui| {
                        let language_code = self
                            .settings
                            .language
                            .get_or_insert_with(|| "system".into());
                        Dropdown::from_id_salt("language")
                            .width(220.0)
                            .selected_text(language_name(language, language_code))
                            .show_ui(ui, |ui| {
                                for (code, name) in languages(language) {
                                    changed |= dropdown_selectable_value(
                                        ui,
                                        language_code,
                                        code.into(),
                                        name,
                                    )
                                    .changed();
                                }
                            });
                    },
                );
            });
            section(ui, language.text("Appearance"), |ui| {
                setting_row(
                    ui,
                    language.text("Use Windows default font"),
                    language.text("Turn off to use Segoe UI for widget text"),
                    |ui| {
                        changed |= Toggle::new(&mut self.settings.use_windows_default_font)
                            .labels(language.text("Enabled"), language.text("Disabled"))
                            .show(ui)
                            .changed();
                    },
                );
                setting_separator(ui);
                setting_row(
                    ui,
                    language.text("Active theme"),
                    language.text("The widget is managed in Theme Studio"),
                    |ui| {
                        Dropdown::from_id_salt("active_theme")
                            .width(220.0)
                            .selected_text(&self.theme.name)
                            .show_ui(ui, |ui| {
                                for theme in themes.iter() {
                                    let selected =
                                        self.theme_path.as_deref() == Some(theme.path.as_path());
                                    if dropdown_selectable_label(ui, selected, &theme.label)
                                        .clicked()
                                    {
                                        requested_theme = Some(theme.path.clone());
                                    }
                                }
                            });
                    },
                );
                setting_separator(ui);
                setting_row(
                    ui,
                    language.text("Theme editor"),
                    language.text("Create and edit themes"),
                    |ui| {
                        if ui.button(language.text("Open Theme Studio")).clicked() {
                            open_theme_studio = true;
                        }
                    },
                );
            });
        });
        if changed {
            self.settings.accounts.claude.normalize();
            self.settings.accounts.codex.normalize();
            if let Some(data) = self.usage.as_mut() {
                data.select_accounts(&self.settings.accounts);
            }
            let new_language = self.language();
            if new_language != language {
                configure_style(ui.ctx(), new_language);
            }
            self.preview_dirty = true;
            self.save_settings();
        }
        if let Some(path) = requested_theme {
            self.request_activate_theme(path);
        }
        if open_theme_studio {
            self.page = Page::Studio;
        }
    }
}

fn local_stamp(time: std::time::SystemTime) -> String {
    time.duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| studio_diagnostics::local_log_timestamp(d.as_secs()))
        .unwrap_or_default()
}

fn account_settings(
    ui: &mut egui::Ui,
    provider: ProviderId,
    accounts: &mut crate::accounts::ProviderAccounts,
    data: Option<&AppUsageData>,
    provider_enabled: bool,
    language: LanguageId,
    owner: isize,
) -> bool {
    let mut changed = false;
    let header = egui::CollapsingHeader::new(language.text("Accounts"))
        .default_open(accounts.profiles.len() > 1);
    header.show(ui, |ui| {
        ui.label(language.text("Themes use the default account unless they specify an account. Custom themes can display multiple accounts."));
        ui.horizontal(|ui| {
            ui.label(language.text("Default account"));
            let selected = accounts.selected().map(|p| p.name.as_str()).unwrap_or("None");
            Dropdown::from_id_salt("widget_account")
                .width(220.0)
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for profile in accounts.profiles.iter().filter(|p| p.enabled) {
                        changed |= dropdown_selectable_value(ui, &mut accounts.selected,
                            profile.id.clone(), &profile.name).changed();
                    }
                });
        });
        let mut reorder=None;
        let count=accounts.profiles.len();
        let mut remove = None;
        // The last account stays: without one, the provider polls nothing.
        let removable = accounts.profiles.len() > 1;
        for (index, profile) in accounts.profiles.iter_mut().enumerate() {
            ui.push_id(profile.id.clone(), |ui| {
                ui.separator();
                ui.horizontal(|ui| {
                    changed |= ui.checkbox(&mut profile.enabled, language.text("Monitor")).changed();
                    let name = ui.add(crate::ui::components::text_field::singleline(&mut profile.name)
                        .desired_width(220.0).hint_text(language.text("Account name")));
                    changed |= name.lost_focus();
                    if ui.add_enabled(removable, egui::Button::new(language.text("Remove"))).clicked() { remove = Some(index); }
                });
                ui.horizontal_wrapped(|ui|{
                    if ui.add_enabled(index>0,egui::Button::new("Move up")).clicked(){reorder=Some((index,index-1));}
                    if ui.add_enabled(index+1<count,egui::Button::new("Move down")).clicked(){reorder=Some((index,index+1));}
                    if ui.add_enabled(provider_enabled && profile.enabled,egui::Button::new("Test / refresh")).clicked(){
                        if let Err(message)=studio_diagnostics::send_target(owner,WM_APP_REFRESH_NOW,profile.refresh_key(provider)){ui.label(message);}
                    }
                    ui.label("Poll every");
                    changed |= ui.add(egui::DragValue::new(&mut profile.interval_minutes).range(0..=1440).suffix(" min")).on_hover_text("0 uses the general interval").changed();
                });
                ui.horizontal_wrapped(|ui|{
                    let source=if provider==ProviderId::Claude && crate::poller::desktop_history::matches(std::path::Path::new(&profile.credentials_path)){"Desktop usage history"}else if !profile.credentials_path.is_empty(){"Pinned file"}else if profile.config_dir.starts_with("~/.zeno-profiles/"){"Monitoring profile"}else if !profile.config_dir.is_empty(){"Custom directory"}else{"Default CLI"};
                    ui.label(source);
                    if provider==ProviderId::Claude && ui.button("Desktop history").clicked(){
                        if let Some(root)=std::env::var_os("APPDATA"){
                            profile.credentials_path=std::path::PathBuf::from(root).join("Claude/plan-usage-history.json").to_string_lossy().into_owned();
                            profile.config_dir.clear();
                            changed=true;
                        }
                    }
                    if ui.button("Pin CLI").clicked(){
                        if let Some(path)=crate::accounts::default_credential_path(provider){
                            profile.credentials_path=path.to_string_lossy().into_owned();profile.config_dir.clear();changed=true;
                        }
                    }
                    if ui.button("Separate profile").clicked(){
                        profile.credentials_path.clear();
                        profile.config_dir=format!("~/.zeno-profiles/{}-{}",provider.descriptor().key,profile.id);changed=true;
                    }
                    if ui.button("Custom directory").clicked(){profile.credentials_path.clear();changed=true;}
                });
                ui.collapsing("Mute notifications",|ui|{
                    ui.horizontal_wrapped(|ui|{
                        for (level,label) in profile.mute_levels.iter_mut().zip(["Warning","Critical","Exhausted"]){
                            changed|=ui.checkbox(level,label).changed();
                        }
                        changed|=ui.checkbox(&mut profile.mute_auth,"Sign-in expired").changed();
                    });
                });
                ui.label(language.text("Config directory"));
                let directory = ui.add(crate::ui::components::text_field::singleline(&mut profile.config_dir)
                    .hint_text(if provider == ProviderId::Claude { "~/.claude-work" } else { "~/.codex-work" }));
                changed |= directory.lost_focus();
                ui.collapsing(language.text("Custom credentials file"), |ui| {
                    let file = ui.add(crate::ui::components::text_field::singleline(&mut profile.credentials_path)
                        .hint_text(language.text("Optional; overrides the config directory")));
                    changed |= file.lost_focus();
                    if ui.button(language.text("Browse...")).clicked() {
                        if let Some(path) = choose_file(owner, language.text("Select credentials file"), "JSON files\0*.json\0All files\0*.*\0\0") {
                            profile.credentials_path = path.to_string_lossy().into_owned();
                            changed = true;
                        }
                    }
                    ui.weak(format!("{}: accounts.{}.{}", language.text("Theme binding"), provider.descriptor().key, profile.id));
                });
                match profile.credential_path(provider) {
                    Err(error) => { ui.colored_label(egui::Color32::from_rgb(196, 64, 64), error); }
                    Ok(None) => { ui.weak(if provider == ProviderId::Claude {
                        language.text("Uses CLAUDE_CONFIG_DIR when set; otherwise detects CLI, Desktop or WSL credentials.")
                    } else {
                        language.text("Uses CODEX_HOME when set; otherwise ~/.codex/auth.json.")
                    }); }
                    Ok(Some(path)) => { ui.weak(path.display().to_string()); }
                }
                if profile.expected_identity.is_some() && ui.button("Release identity lock").clicked(){profile.expected_identity=None;changed=true;}
                if !provider_enabled || !profile.enabled {
                    ui.weak(language.text("Monitoring disabled"));
                } else if let Some(account) = data.and_then(|data| data.accounts.iter().find(|account| {
                    account.provider == provider && account.profile.same_source(profile)
                })) {
                    if let Some(last)=account.last_success{
                        let age=last.elapsed().unwrap_or_default().as_secs();
                        ui.weak(format!("Last success · {}m {}s ago",age/60,age%60)).on_hover_text(local_stamp(last));
                    }
                    if profile.expected_identity.is_some() && profile.expected_identity!=account.identity_hint{
                        ui.colored_label(egui::Color32::from_rgb(196,112,32),"Identity changed or unavailable. Polling blocked.");
                    }
                    if account.duplicate {
                        ui.colored_label(egui::Color32::from_rgb(196,112,32),"Duplicate subscription or credential source");
                    }
                    if let Some(hint) = &account.identity_hint {
                        if profile.expected_identity.is_none() && account.error.is_none() && ui.button("Lock to this identity").clicked(){profile.expected_identity=Some(hint.clone());changed=true;}
                        ui.label(format!("Account fingerprint · {}",hint.chars().take(8).collect::<String>()));
                    } else { ui.label("Identity unverified"); }
                    if let Some(error) = account.error {
                        ui.colored_label(egui::Color32::from_rgb(196, 112, 32), account_error_message(error, language));
                    }
                    if let Some(usage) = &account.usage {
                        if usage.desktop_sample.is_some(){ui.weak("Claude Desktop sample · refreshed by Desktop · resets not supplied");}
                        if let Some(plan)=&usage.plan {ui.label(format!("Plan · {plan}"));}
                        if usage.stale { ui.weak(language.text("Last known usage")); }
                        ui.horizontal_wrapped(|ui| {
                            for (label, section) in [("Session", &usage.session), ("Weekly", &usage.weekly)] {
                                if section.available {
                                    ui.label(format!("{} · {:.1}% used · {:.1}% left", language.text(label), section.percentage,(100.0-section.percentage).max(0.0)));
                                    if let Some(reset) = section.resets_at {
                                        let minutes = reset.duration_since(std::time::SystemTime::now()).unwrap_or_default().as_secs() / 60;
                                        ui.weak(format!("{} {}h {}m", language.text("Resets in"), minutes / 60, minutes % 60)).on_hover_text(local_stamp(reset));
                                    }
                                }else{ui.weak(format!("{label} · not reported"));}
                            }
                            if let Some(credits) = &usage.credits {
                                ui.label(format!("{} · {:.1}% used · {:.2} left of {:.2}", language.text("Credits"), credits.percentage, credits.remaining,credits.total));
                            }
                        });
                        if !usage.limits.is_empty() || usage.monthly.is_some(){
                            ui.collapsing("Additional quotas",|ui|{
                                for (label,bucket) in usage.limits.iter().map(|limit|(limit.label.as_str(),&limit.usage)).chain(usage.monthly.iter().map(|m|("Monthly",m))){
                                    if bucket.available {ui.label(format!("{label} · {:.1}% used  {}",bucket.percentage,bucket.resets_at.map(local_stamp).unwrap_or_default()));}
                                }
                            });
                        }
                    } else if account.error.is_none() {
                        ui.weak(language.text("Waiting for usage"));
                    }
                } else {
                    ui.weak(language.text("Waiting for usage"));
                }
            });
        }
        if let Some((a,b))=reorder {accounts.profiles.swap(a,b);changed=true;}
        if let Some(index) = remove {
            accounts.profiles.remove(index);
            changed = true;
        }
        if ui.button(language.text("Add account")).clicked() {
            accounts.add();
            changed = true;
        }
    });
    changed
}

fn account_error_message(error: crate::poller::PollError, language: LanguageId) -> String {
    error.message(language)
}

#[cfg(test)]
mod account_status_tests {
    use super::*;

    #[test]
    fn status_explains_http_failure_and_correct_recovery_action() {
        use crate::poller::PollError;
        assert_eq!(
            account_error_message(PollError::HttpStatus(429), LanguageId::English),
            "HTTP 429: Too Many Requests. Retrying at the next refresh"
        );
        assert_eq!(
            account_error_message(PollError::HttpStatus(401), LanguageId::English),
            "HTTP 401: Unauthorized. Sign in again for this account"
        );
        assert!(
            account_error_message(PollError::HttpStatus(503), LanguageId::English)
                .contains("Service Unavailable")
        );
    }
}
