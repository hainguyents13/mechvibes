//! WebView2 check before the window is built (Windows only).
//!
//! The window is drawn by Microsoft Edge WebView2. When the runtime is not
//! installed, dioxus-desktop unwraps the failed webview build and the process
//! panics. This binary has no console (`windows_subsystem = "windows"`), so
//! the app just never appeared. Asking for the runtime first lets the app say
//! what is missing and offer the download instead.
#![cfg(target_os = "windows")]

use winapi::um::winuser::{ MessageBoxW, IDYES, MB_ICONERROR, MB_SETFOREGROUND, MB_TOPMOST, MB_YESNO };

/// Microsoft's link to the Evergreen WebView2 bootstrapper: a small installer
/// that downloads and installs the current runtime.
pub const WEBVIEW2_DOWNLOAD_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

/// True when a WebView2 runtime is installed. Asks the WebView2 loader the
/// same way wry does when it builds the window.
pub fn is_installed() -> bool {
    version_means_installed(dioxus::desktop::wry::webview_version())
}

/// Older WebView2 loaders report a missing runtime as success with an empty
/// version, newer ones as an error, so both count as missing.
fn version_means_installed<E>(version: Result<String, E>) -> bool {
    matches!(version, Ok(v) if !v.trim().is_empty())
}

/// Explains that WebView2 is missing and offers to download it. Returns once
/// the dialog is closed; the caller exits, since no window can be built.
pub fn explain_missing_runtime() {
    crate::always_eprint!("❌ Microsoft Edge WebView2 Runtime is not installed, cannot open the window");

    let title = to_wide(crate::utils::constants::APP_NAME);
    let text = to_wide(
        &format!(
            "{app} needs Microsoft Edge WebView2 Runtime to show its window, and it is not installed on this PC.\n\n\
             Download it from Microsoft now? When it is installed, open {app} again.",
            app = crate::utils::constants::APP_NAME
        )
    );

    // Topmost: started at sign-in, Windows may refuse to bring a new window
    // forward, and the dialog would sit behind everything else.
    let answer = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONERROR | MB_SETFOREGROUND | MB_TOPMOST
        )
    };

    if answer == IDYES && let Err(e) = open::that(WEBVIEW2_DOWNLOAD_URL) {
        crate::always_eprint!("⚠️ Could not open the WebView2 download link: {}", e);
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reported_version_means_installed() {
        assert!(version_means_installed::<()>(Ok("131.0.2903.70".to_string())));
    }

    #[test]
    fn an_error_or_an_empty_version_means_missing() {
        assert!(!version_means_installed(Err("not found")));
        assert!(!version_means_installed::<()>(Ok(String::new())));
        assert!(!version_means_installed::<()>(Ok("  ".to_string())));
    }
}
