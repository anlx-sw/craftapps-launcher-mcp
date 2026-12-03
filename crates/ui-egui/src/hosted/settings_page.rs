//! The server settings page (administrator only): the apps this server hosts (install, uninstall,
//! pause, cancel), its auto-update interval and the maintenance switch.

use artcraft_launcher_core::hosted::McpApp;
use artcraft_launcher_core::protocol::Command;
use egui::Ui;

use crate::app::LauncherUi;
use crate::hosted::{HostedContext, Pending};

/// The auto-update intervals the page offers, in hours (0: never).
const AUTO_UPDATE_HOURS: [u32; 6] = [0, 1, 3, 6, 12, 24];

pub fn show(launcher: &mut LauncherUi, ui: &mut Ui) {
    let mut commands: Vec<Command> = Vec::new();
    egui::ScrollArea::vertical().show(ui, |ui| launcher.hosted.settings_page(ui, &mut commands));
    for command in commands {
        launcher.send(command);
    }
}

impl LauncherUi {
    pub(crate) fn hosted_settings_page(&mut self, ui: &mut Ui) {
        show(self, ui);
    }
}

fn hours_label(hours: u32) -> String {
    match hours {
        0 => "Never".to_string(),
        1 => "Every hour".to_string(),
        n => format!("Every {n} hours"),
    }
}

impl HostedContext {
    fn settings_page(&mut self, ui: &mut Ui, commands: &mut Vec<Command>) {
        ui.heading("Server");
        ui.horizontal(|ui| {
            ui.label("Signed in as the server's administrator.");
            if ui.button("Sign out").clicked() {
                ui.ctx().open_url(egui::OpenUrl::same_tab("admin/logout"));
            }
        });
        if !self.admin {
            ui.label("Sign in as the server's administrator to manage it.");
            return;
        }
        ui.label("Apps this server hosts.");
        let apps: Vec<McpApp> = self.mcp.as_ref().map(|mcp| mcp.apps.clone()).unwrap_or_default();
        let states = self.state.as_ref().map(|state| state.apps.clone()).unwrap_or_default();
        for app in &apps {
            let installed = states.iter().find(|hosted| hosted.id == app.id);
            let version = installed.and_then(|hosted| hosted.installed.as_ref()).and_then(|i| i.version.as_ref()).map(|v| v.to_string());
            ui.horizontal(|ui| {
                ui.label(&app.id);
                ui.label(match &version {
                    Some(version) => format!("Installed v{version}"),
                    None => "Not installed".to_string(),
                });
                if version.is_some() {
                    if ui.button("Uninstall").clicked() {
                        self.pending = Some(Pending::UninstallApp(app.id.clone()));
                    }
                    if ui.button("Pause").clicked() {
                        commands.push(Command::Pause { app: app.id.clone() });
                    }
                    if ui.button("Cancel").clicked() {
                        commands.push(Command::Cancel { app: app.id.clone() });
                    }
                } else if ui.button("Install").clicked() {
                    commands.push(Command::Install { app: app.id.clone() });
                }
            });
        }
        if let Some(Pending::UninstallApp(app)) = self.pending.clone() {
            ui.separator();
            ui.label(format!("Remove {app} from the server? Its files in the work folders stay."));
            ui.horizontal(|ui| {
                if ui.button("Uninstall app").clicked() {
                    commands.push(Command::Uninstall { app: app.clone() });
                    self.pending = None;
                }
                if ui.button("Keep it").clicked() {
                    self.pending = None;
                }
            });
        }

        ui.separator();
        ui.heading("Updates and maintenance");
        let mut hours = self.settings.auto_update_hours;
        egui::ComboBox::from_label("Check for new releases")
            .selected_text(hours_label(hours))
            .show_ui(ui, |ui| {
                for choice in AUTO_UPDATE_HOURS {
                    ui.selectable_value(&mut hours, choice, hours_label(choice));
                }
            });
        self.settings.auto_update_hours = hours;
        let mut maintenance = self.settings.maintenance;
        if ui.checkbox(&mut maintenance, "Maintenance mode: the server shows a notice instead of the apps").changed() {
            self.settings.maintenance = maintenance;
        }
        // The core has no command for the two settings above yet: the page keeps them, the server
        // adapter sends them once it has one (see the report's "left behind" note).
    }
}
