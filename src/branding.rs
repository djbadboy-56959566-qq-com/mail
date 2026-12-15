//! Lite branding in one place. Public build name: "DjMail Lite" — a
//! streamlined derivative of Flectar Mail, not produced, sponsored or
//! supported by Flectar. Changing these constants (name, app id, icon,
//! update channel) rebrands the build.
//!
//! Not yet centralized (stage 2 packaging): resources/*.desktop, platform/
//! manifests, packaging/ scripts, app icon assets, autostart file names,
//! default-email-app ids, agents endpoint names.

/// Display name shown in window titles and About.
pub(crate) const APP_NAME: &str = "DjMail Lite";
/// Reverse-DNS app id. Kept distinct from the official app so both can be
/// installed side by side and data folders never mix.
pub(crate) const APP_ID: &str = "com.djmail.lite";
/// Short name for folders and file names.
pub(crate) const APP_SLUG: &str = "djmail-lite";

/// Lite's own online-update channel (stage 2 implements checking,
/// downloading and replacing the portable package). The official update
/// check stays off: it only runs in builds marked
/// FLECTAR_UPDATE_CHECKS=github, which Lite builds never set, and its
/// logic in updates.rs is kept for reuse here.
pub(crate) mod update {
    /// Where new DjMail Lite packages are looked for: the public
    /// GitHub Release of the soft repository (latest only).
    pub(crate) const CHANNEL_KIND: &str = "github-release";
    /// Update source address. Never hardcode credentials here.
    pub(crate) const CHANNEL_URL: &str =
        "https://github.com/djbadboy-56959566-qq-com/soft/releases";
    /// Master switch for update checks.
    pub(crate) const ENABLED: bool = false;
}
