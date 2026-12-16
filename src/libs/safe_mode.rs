//! Safe mode: draw the window without the GPU and without transparency.
//!
//! # Why this exists
//!
//! On some PCs the WebView2 GPU or renderer process keeps failing and the
//! window stays white, while the sounds (which do not need the window) keep
//! playing. Drawing without the GPU (`--disable-gpu`) and on an opaque window
//! avoids the parts of the pipeline that fail there.
//!
//! # How it is turned on
//!
//! - `--safe-mode` on the command line, for this run only.
//! - A marker file in the data folder, left by `webview_recovery` when the
//!   WebView keeps failing. It stays until the user turns it off in
//!   Settings > Debug, because a PC whose GPU path is broken would otherwise
//!   go white again on every start before falling back.

use std::path::Path;
use std::sync::OnceLock;

/// The command-line flag.
pub const SAFE_MODE_ARG: &str = "--safe-mode";

/// The WebView2 arguments wry passes when the app sets none of its own.
/// Setting our own replaces them, so they are repeated here: they turn off
/// Edge's mini menu and SmartScreen inside the app window.
pub const WRY_DEFAULT_BROWSER_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// Why this run is in safe mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cause {
    /// Started with `--safe-mode`.
    CommandLine,
    /// A previous run left the marker; the text is what it recorded.
    Remembered(String),
}

impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Cause::CommandLine => write!(f, "started with {SAFE_MODE_ARG}"),
            Cause::Remembered(reason) => write!(f, "remembered from an earlier run: {reason}"),
        }
    }
}

/// This run's safe mode, decided once in `main` before the window exists.
static ACTIVE: OnceLock<Option<Cause>> = OnceLock::new();

/// Safe mode for this run: the command line wins, then the marker.
pub fn decide(flag: bool, remembered: Option<String>) -> Option<Cause> {
    if flag {
        Some(Cause::CommandLine)
    } else {
        remembered.map(Cause::Remembered)
    }
}

/// Records the decision for the rest of the run (the Settings page reads it).
pub fn set_active(cause: Option<Cause>) {
    let _ = ACTIVE.set(cause);
}

/// This run's safe mode, or `None` when the window uses the GPU.
pub fn active() -> Option<&'static Cause> {
    ACTIVE.get().and_then(Option::as_ref)
}

/// The WebView2 arguments of a safe-mode window.
pub fn windows_browser_args() -> String {
    format!("{WRY_DEFAULT_BROWSER_ARGS} --disable-gpu")
}

/// What the marker at `path` recorded, or `None` when there is no marker.
/// An empty or unreadable marker still counts: it was left on purpose.
pub fn remembered_at(path: &Path) -> Option<String> {
    if !path.exists() {
        return None;
    }
    let reason = std::fs::read_to_string(path).unwrap_or_default();
    let reason = reason.trim();
    Some(if reason.is_empty() { "no reason recorded".to_string() } else { reason.to_string() })
}

/// Leaves the marker so the next start uses safe mode.
pub fn remember_at(path: &Path, reason: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, reason)
}

/// Removes the marker. Already gone counts as done.
pub fn forget_at(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// [`remembered_at`] for the app's own marker.
pub fn remembered() -> Option<String> {
    remembered_at(&crate::state::paths::data::safe_mode_marker())
}

/// [`remember_at`] for the app's own marker, logging the outcome.
pub fn remember(reason: &str) {
    let path = crate::state::paths::data::safe_mode_marker();
    match remember_at(&path, reason) {
        Ok(()) => crate::always_eprint!("🛟 The next start will use safe mode: {}", reason),
        Err(e) => crate::always_eprint!("⚠️ Could not remember safe mode in {}: {}", path.display(), e),
    }
}

/// [`forget_at`] for the app's own marker.
pub fn forget() -> std::io::Result<()> {
    forget_at(&crate::state::paths::data::safe_mode_marker())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch_marker(name: &str) -> PathBuf {
        let dir = std::env
            ::temp_dir()
            .join(format!("mechvibes-safe-mode-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("webview-safe-mode")
    }

    #[test]
    fn safe_mode_args_keep_the_wry_defaults_and_add_disable_gpu() {
        let args = windows_browser_args();
        assert!(args.starts_with(WRY_DEFAULT_BROWSER_ARGS), "{args}");
        assert!(args.split_whitespace().any(|a| a == "--disable-gpu"), "{args}");
        assert_eq!(
            WRY_DEFAULT_BROWSER_ARGS,
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection",
            "must match wry's own default, which setting our args replaces"
        );
    }

    #[test]
    fn a_remembered_reason_round_trips_and_can_be_forgotten() {
        let marker = scratch_marker("round-trip");
        assert_eq!(remembered_at(&marker), None);

        remember_at(&marker, "the GPU process failed 3 times").unwrap();
        assert_eq!(remembered_at(&marker).as_deref(), Some("the GPU process failed 3 times"));

        forget_at(&marker).unwrap();
        assert_eq!(remembered_at(&marker), None);
        forget_at(&marker).expect("forgetting twice is not an error");
        let _ = std::fs::remove_dir_all(marker.parent().unwrap());
    }

    #[test]
    fn an_empty_marker_still_means_safe_mode() {
        let marker = scratch_marker("empty");
        remember_at(&marker, "").unwrap();
        assert!(remembered_at(&marker).is_some());
        let _ = std::fs::remove_dir_all(marker.parent().unwrap());
    }

    #[test]
    fn the_command_line_wins_over_the_marker() {
        assert_eq!(decide(true, Some("x".into())), Some(Cause::CommandLine));
        assert_eq!(decide(false, Some("x".into())), Some(Cause::Remembered("x".into())));
        assert_eq!(decide(false, None), None);
    }
}
