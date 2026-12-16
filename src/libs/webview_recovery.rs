//! Brings the window back when a WebView2 process dies.
//!
//! # Why this exists
//!
//! When the WebView2 renderer or GPU process dies, the page is gone and the
//! window stays white for good; nothing in dioxus-desktop reloads it. The
//! sounds keep playing, so the app looks alive but cannot be seen or used.
//! WebView2 reports these deaths through its `ProcessFailed` event, and a
//! reload rebuilds the page (dioxus answers the page's new `initialize`
//! message by rebuilding the whole DOM).
//!
//! When the failures repeat, reloading is not enough: the next start is put
//! in safe mode (`libs::safe_mode`), which draws without the GPU.
//!
//! The decision is plain logic over timestamps ([`FailureTracker`]) so it is
//! tested without a WebView; only [`watch`] touches WebView2.

use std::collections::VecDeque;
use std::time::{ Duration, Instant };

/// This many reloadable failures within [`REPEAT_WINDOW`] mean reloading is
/// not working, and the next start uses safe mode.
pub const REPEAT_LIMIT: usize = 3;

/// See [`REPEAT_LIMIT`].
pub const REPEAT_WINDOW: Duration = Duration::from_secs(120);

/// Which WebView2 process failed, as far as recovery cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    /// The page's renderer exited or stopped responding.
    Renderer,
    /// The GPU process exited.
    Gpu,
    /// The browser process exited: the WebView itself is gone and cannot be
    /// reloaded. Counted like the others, but one alone does not turn safe
    /// mode on: ending it from Task Manager is enough to cause it.
    Browser,
    /// A helper process (utility, sandbox helper, plugin): the page survives.
    Other,
}

/// What to do about one failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Response {
    /// Reload the page now.
    pub reload: bool,
    /// Leave the marker so the next start uses safe mode.
    pub remember_safe_mode: bool,
}

/// Counts recent failures to tell a one-off crash from a broken setup.
#[derive(Debug, Default)]
pub struct FailureTracker {
    recent: VecDeque<Instant>,
}

impl FailureTracker {
    pub fn on_failure(&mut self, kind: FailureKind, now: Instant) -> Response {
        match kind {
            FailureKind::Other => Response { reload: false, remember_safe_mode: false },
            FailureKind::Renderer | FailureKind::Gpu | FailureKind::Browser => {
                while let Some(&first) = self.recent.front() {
                    if now.duration_since(first) > REPEAT_WINDOW {
                        self.recent.pop_front();
                    } else {
                        break;
                    }
                }
                self.recent.push_back(now);
                Response {
                    reload: kind != FailureKind::Browser,
                    remember_safe_mode: self.recent.len() >= REPEAT_LIMIT,
                }
            }
        }
    }
}

/// Listens for WebView2 process failures on the window's WebView and
/// recovers from them. Called once, from the root component, on the UI
/// thread; WebView2 calls the handler on that same thread.
#[cfg(target_os = "windows")]
pub fn watch(webview: &dioxus::desktop::wry::WebView) {
    use dioxus::desktop::wry::WebViewExtWindows;
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::ProcessFailedEventHandler;

    let core = match unsafe { webview.controller().CoreWebView2() } {
        Ok(core) => core,
        Err(e) => {
            crate::always_eprint!("⚠️ Cannot watch the WebView for crashes: {}", e);
            return;
        }
    };

    let mut tracker = FailureTracker::default();
    let handler = ProcessFailedEventHandler::create(
        Box::new(move |sender, args| {
            let mut raw = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            let read = args.map(|args| unsafe { args.ProcessFailedKind(&mut raw) });
            let kind = if matches!(read, Some(Ok(()))) {
                match raw {
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED |
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE |
                    COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED => FailureKind::Renderer,
                    COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED => FailureKind::Gpu,
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => FailureKind::Browser,
                    _ => FailureKind::Other,
                }
            } else {
                FailureKind::Other
            };
            crate::always_eprint!("💥 WebView2 process failed: {:?} (kind {})", kind, raw.0);

            let response = tracker.on_failure(kind, Instant::now());
            if response.remember_safe_mode && crate::libs::safe_mode::active().is_none() {
                crate::libs::safe_mode::remember(
                    &format!("the WebView2 {kind:?} process failed repeatedly")
                );
            }
            if kind == FailureKind::Browser {
                crate::always_eprint!("💥 The WebView is gone; restart Mechvibes to get the window back");
            }
            if response.reload {
                if let Some(sender) = sender {
                    match unsafe { sender.Reload() } {
                        Ok(()) => crate::always_print!("🔄 Reloaded the window after the crash"),
                        Err(e) => crate::always_eprint!("⚠️ Could not reload the window: {}", e),
                    }
                }
            }
            Ok(())
        })
    );

    let mut token = 0i64;
    if let Err(e) = unsafe { core.add_ProcessFailed(&handler, &mut token) } {
        crate::always_eprint!("⚠️ Cannot watch the WebView for crashes: {}", e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renderer_or_gpu_failure_reloads() {
        for kind in [FailureKind::Renderer, FailureKind::Gpu] {
            let response = FailureTracker::default().on_failure(kind, Instant::now());
            assert!(response.reload, "{kind:?}");
            assert!(!response.remember_safe_mode, "{kind:?}: one crash is not a broken setup");
        }
    }

    #[test]
    fn repeated_failures_in_the_window_remember_safe_mode() {
        let mut tracker = FailureTracker::default();
        let start = Instant::now();
        let responses: Vec<Response> = (0..REPEAT_LIMIT as u64)
            .map(|i| tracker.on_failure(FailureKind::Gpu, start + Duration::from_secs(10 * i)))
            .collect();

        assert!(responses.iter().all(|r| r.reload), "every failure still reloads");
        assert!(!responses[REPEAT_LIMIT - 2].remember_safe_mode);
        assert!(responses[REPEAT_LIMIT - 1].remember_safe_mode);
    }

    #[test]
    fn failures_spread_over_time_do_not_add_up() {
        let mut tracker = FailureTracker::default();
        let start = Instant::now();
        let spacing = REPEAT_WINDOW + Duration::from_secs(1);
        for i in 0..10u32 {
            let response = tracker.on_failure(FailureKind::Renderer, start + spacing * i);
            assert!(!response.remember_safe_mode, "failure {i} is far from the others");
        }
    }

    #[test]
    fn a_dead_browser_process_does_not_reload_and_counts_toward_the_limit() {
        let mut tracker = FailureTracker::default();
        let now = Instant::now();
        let first = tracker.on_failure(FailureKind::Browser, now);
        assert!(!first.reload, "a WebView without its browser cannot reload");
        assert!(!first.remember_safe_mode, "one browser exit alone is not a broken setup");

        tracker.on_failure(FailureKind::Gpu, now);
        assert!(tracker.on_failure(FailureKind::Renderer, now).remember_safe_mode);
    }

    #[test]
    fn helper_process_failures_are_ignored() {
        let mut tracker = FailureTracker::default();
        let now = Instant::now();
        for _ in 0..REPEAT_LIMIT * 2 {
            assert_eq!(
                tracker.on_failure(FailureKind::Other, now),
                Response { reload: false, remember_safe_mode: false }
            );
        }
    }
}
