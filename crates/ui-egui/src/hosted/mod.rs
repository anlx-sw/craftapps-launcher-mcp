//! The hosted pages of a launcher server (`apps/artcraft-launcher-server`), on top of the
//! upstream launcher UI: the MCP page (access tokens, work folders, quotas) and the server's
//! settings page (apps, auto-update, maintenance).
//!
//! The fork carried these pages inside its own `mcp.rs` and on its apps page. Upstream owns the
//! apps page now, so the hosted state lives here, in [`HostedContext`], and the pages are drawn
//! by [`mcp_page`] and [`settings_page`]. `app.rs`/`views.rs` only know the pages exist.

use artcraft_launcher_core::hosted::{McpState, ServerState};

pub mod mcp_page;
pub mod settings_page;

/// What the new-token dialog is filling in.
#[derive(Clone, Debug, Default)]
pub struct TokenForm {
    pub name: String,
    /// One app, or `None` for every app that's on.
    pub app: Option<String>,
}

/// A visitor action that asks for confirmation before it's sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// Revoke this access token: its sessions end and its work folders are deleted.
    RevokeToken(String),
    /// Remove this app from the server.
    UninstallApp(String),
}

/// The server's own settings that the page keeps between passes (the server has no command for
/// them yet, so they are shown, not sent).
#[derive(Clone, Debug)]
pub struct HostedSettings {
    /// Hours between the server's own checks for new releases (0: never).
    pub auto_update_hours: u32,
    /// The server answers every page with a maintenance notice while this is on.
    pub maintenance: bool,
}

impl Default for HostedSettings {
    fn default() -> Self {
        Self { auto_update_hours: 6, maintenance: false }
    }
}

/// Everything the hosted pages need, kept in [`crate::app::LauncherUi`].
#[derive(Clone, Debug, Default)]
pub struct HostedContext {
    /// A launcher server answered: there are hosted pages to show.
    pub active: bool,
    /// The page is signed in as the server's administrator.
    pub admin: bool,
    /// The server's MCP state, as last sent.
    pub mcp: Option<McpState>,
    /// The whole server state, when a page was given it (apps, jobs, `admin`).
    pub state: Option<ServerState>,
    pub token_form: TokenForm,
    /// A new token, shown once, right after it was made.
    pub created_token: Option<String>,
    /// The work folder the MCP page has open.
    pub selected_app: Option<String>,
    pub selected_client: Option<String>,
    pub pending: Option<Pending>,
    pub settings: HostedSettings,
}

impl HostedContext {
    /// Takes the MCP state the backend sent ([`artcraft_launcher_core::protocol::Event::HostedMcp`]).
    pub fn apply(&mut self, mcp: McpState) {
        self.active = true;
        // `previous` first: the admin flag comes with the whole state, the MCP part alone can't say.
        self.admin = mcp.admin || self.state.as_ref().is_some_and(|state| state.admin);
        if self.selected_app.is_none() {
            self.selected_app = mcp.apps.first().map(|app| app.id.clone());
        }
        self.mcp = Some(mcp);
    }

    /// Takes the whole server state (apps and the administrator flag).
    pub fn apply_state(&mut self, state: ServerState) {
        self.active = true;
        self.admin = state.admin;
        self.mcp = state.mcp.clone();
        self.state = Some(state);
    }
}
