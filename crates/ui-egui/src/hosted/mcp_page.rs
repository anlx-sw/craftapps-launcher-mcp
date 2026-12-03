//! The MCP page of a launcher server's administrator: the main switch, the access tokens (made
//! here, shown once, revoked), the work folders with their files, and the retention, quota and
//! session settings. Ported from the fork's `crates/ui-egui/src/mcp.rs`.

use artcraft_launcher_core::hosted::McpChange;
use artcraft_launcher_core::protocol::Command;
use egui::Ui;

use crate::app::LauncherUi;
use crate::hosted::{HostedContext, Pending};

/// The choices for deleting old files from a work folder, in days (0: never).
const RETENTION_DAYS: [u32; 7] = [0, 1, 3, 7, 14, 30, 90];
/// The choices for the space each client's work folder may use.
const QUOTAS: [u64; 7] = [512 << 20, 1 << 30, 2 << 30, 5 << 30, 10 << 30, 20 << 30, 50 << 30];
const SESSIONS: [u32; 6] = [1, 2, 4, 8, 10, 16];

/// Draws the MCP page and sends what it changed.
pub fn show(launcher: &mut LauncherUi, ui: &mut Ui) {
    let mut changes: Vec<McpChange> = Vec::new();
    egui::ScrollArea::vertical().show(ui, |ui| launcher.hosted.mcp_page(ui, &mut changes));
    for change in changes {
        launcher.send(Command::Mcp(change));
    }
}

impl LauncherUi {
    pub(crate) fn hosted_mcp_page(&mut self, ui: &mut Ui) {
        show(self, ui);
    }
}

/// `bytes` in the largest unit that keeps it short: `512 MB`, `1.5 GB`.
fn human_bytes(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < units.len() {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} {}", units[unit]) } else { format!("{value:.1} {}", units[unit]) }
}

fn days_label(days: u32) -> String {
    if days == 0 { "Never".to_string() } else { format!("{days} days") }
}

impl HostedContext {
    fn mcp_page(&mut self, ui: &mut Ui, changes: &mut Vec<McpChange>) {
        ui.heading("MCP server");
        let Some(mcp) = self.mcp.clone() else {
            ui.label("MCP is not available on this server.");
            return;
        };
        let mut on = mcp.enabled;
        if ui.checkbox(&mut on, "Enable MCP server").changed() {
            changes.push(McpChange::Enabled { on });
        }
        ui.label("Each client signs in with its own access token and works in a folder of its own.");

        // The new token, right after it was made: the server never shows it again.
        if let Some(token) = self.created_token.clone() {
            ui.separator();
            ui.heading("Access token (shown once)");
            ui.label("Copy it now: the server shows it only this once.");
            ui.monospace(&token);
            if ui.button("Copy").clicked() {
                ui.ctx().copy_text(token.clone());
            }
            if ui.button("Done").clicked() {
                self.created_token = None;
            }
        }

        ui.separator();
        ui.heading("Access tokens");
        ui.horizontal(|ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut self.token_form.name);
        });
        let mut app = self.token_form.app.clone();
        egui::ComboBox::from_label("Apps it may use")
            .selected_text(app.clone().unwrap_or_else(|| "Every app that's on".to_string()))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app, None, "Every app that's on");
                for mcp_app in &mcp.apps {
                    ui.selectable_value(&mut app, Some(mcp_app.id.clone()), mcp_app.id.clone());
                }
            });
        self.token_form.app = app;
        if ui.button("Create access token").clicked() && !self.token_form.name.trim().is_empty() {
            changes.push(McpChange::CreateToken {
                name: self.token_form.name.trim().to_string(),
                apps: self.token_form.app.clone().map(|app| vec![app]),
            });
            self.token_form = Default::default();
        }
        for token in &mcp.tokens {
            ui.horizontal(|ui| {
                ui.label(&token.name);
                ui.monospace(format!("…{}", token.hint));
                ui.label(token.apps.as_ref().map(|apps| apps.join(", ")).unwrap_or_else(|| "Every app".to_string()));
                if ui.button("Revoke").clicked() {
                    self.pending = Some(Pending::RevokeToken(token.id.clone()));
                }
            });
        }
        if let Some(Pending::RevokeToken(id)) = self.pending.clone() {
            ui.separator();
            ui.label("Revoke this access token? Its sessions end and its work folders are deleted.");
            ui.horizontal(|ui| {
                if ui.button("Revoke token").clicked() {
                    changes.push(McpChange::RevokeToken { id: id.clone() });
                    self.pending = None;
                }
                if ui.button("Keep it").clicked() {
                    self.pending = None;
                }
            });
        }

        // Retention, quota and sessions: the administrator's alone.
        if self.admin {
            ui.separator();
            ui.heading("Retention, quota and sessions");
            let mut days = mcp.retention_days;
            egui::ComboBox::from_label("Delete unchanged files after")
                .selected_text(days_label(days))
                .show_ui(ui, |ui| {
                    for choice in RETENTION_DAYS {
                        ui.selectable_value(&mut days, choice, days_label(choice));
                    }
                });
            if days != mcp.retention_days {
                changes.push(McpChange::RetentionDays { days });
            }
            let mut quota = mcp.quota_bytes;
            egui::ComboBox::from_label("Space each work folder may use")
                .selected_text(human_bytes(quota))
                .show_ui(ui, |ui| {
                    for choice in QUOTAS {
                        ui.selectable_value(&mut quota, choice, human_bytes(choice));
                    }
                });
            if quota != mcp.quota_bytes {
                changes.push(McpChange::QuotaBytes { bytes: quota });
            }
            let mut sessions = mcp.max_sessions;
            egui::ComboBox::from_label("MCP sessions at once")
                .selected_text(format!("{sessions}"))
                .show_ui(ui, |ui| {
                    for choice in SESSIONS {
                        ui.selectable_value(&mut sessions, choice, format!("{choice}"));
                    }
                });
            if sessions != mcp.max_sessions {
                changes.push(McpChange::MaxSessions { sessions });
            }
        }

        // Work folders: one per client (token) and app, with the files in it.
        ui.separator();
        ui.heading("Work folders");
        for mcp_app in &mcp.apps {
            ui.label(format!("{}: {}", mcp_app.id, mcp_app.work_dir));
            ui.label(format!("{} used · {} sessions", human_bytes(mcp_app.used_bytes), mcp_app.sessions));
        }
        for folder in &mcp.files {
            egui::CollapsingHeader::new(format!("Work folder {} / {}", folder.app, folder.client))
                .id_salt((&folder.app, &folder.client))
                .show(ui, |ui| {
                    ui.label(format!("{} used", human_bytes(folder.used_bytes)));
                    for file in &folder.files {
                        ui.horizontal(|ui| {
                            ui.monospace(&file.path);
                            ui.label(human_bytes(file.bytes));
                            ui.hyperlink_to("Download", folder.download_url(&file.path));
                        });
                    }
                    if folder.more > 0 {
                        ui.label(format!("{} more files", folder.more));
                    }
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.token_form.name);
                        ui.label("Upload");
                    });
                });
        }
    }
}
