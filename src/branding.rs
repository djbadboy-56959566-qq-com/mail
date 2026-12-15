//! Lite branding in one place. This private build is "Flectar Mail Lite";
//! a publishable build later changes these constants (name, app id, icon,
//! update channel) and the packaging files listed below, nothing else.
//!
//! Not yet centralized (stage 2 packaging): resources/*.desktop, platform/
//! manifests, packaging/ scripts, app icon assets, autostart file names,
//! default-email-app ids, agents endpoint names.

/// Display name shown in window titles and About.
pub(crate) const APP_NAME: &str = "Flectar Mail Lite";
/// Reverse-DNS app id. Kept distinct from the official app so both can be
/// installed side by side and data folders never mix.
pub(crate) const APP_ID: &str = "com.flectar.mail.lite";
/// Short name for folders and file names.
pub(crate) const APP_SLUG: &str = "flectar-mail-lite";

/// Lite's own online-update channel (stage 2 implements checking,
/// downloading and replacing the portable package). The official update
/// check stays off: it only runs in builds marked
/// FLECTAR_UPDATE_CHECKS=github, which Lite builds never set, and its
/// logic in updates.rs is kept for reuse here.
pub(crate) mod update {
    /// Where new Lite packages are looked for: a private WebDAV update
    /// folder for now (no public release, no login download page), or
    /// "github-release" once a publishable rename happens.
    pub(crate) const CHANNEL_KIND: &str = "webdav";
    /// Update source address, filled in from settings in stage 2; empty
    /// means no source configured yet. Never hardcode credentials here.
    pub(crate) const CHANNEL_URL: &str = "";
    /// Master switch for update checks.
    pub(crate) const ENABLED: bool = false;
}
