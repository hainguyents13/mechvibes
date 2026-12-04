//! Windows audio endpoint and resume notifications.
//!
//! The notification threads never enumerate devices or touch an audio stream.
//! They gather each burst of OS events into one `OutputDeviceChanges` and hand
//! it to the audio engine, which decides whether its output needs reopening.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use windows::core::{implement, Result, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eConsole, eRender, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, MMDeviceEnumerator, DEVICE_STATE, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToBSTR;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;

use crate::libs::audio::engine::{AudioEngineHandle, OutputDeviceChanges};
use crate::libs::audio::AudioCommand;

/// How long the system has to stay quiet before a burst is considered over.
/// One unplug or one wake fires several notifications in quick succession.
const COALESCE_WINDOW: Duration = Duration::from_millis(400);

/// Render (output) endpoint IDs start with this; capture ones with `{0.0.1.`.
const RENDER_ENDPOINT_PREFIX: &str = "{0.0.0.";

/// Waits before each new try when a reopen after a resume or a default change
/// failed. Windows sends the resume message before the audio service has
/// rebuilt every endpoint, and if the default stays the same device nothing
/// else would follow, so the worker tries again on its own for about 15 s.
const RETRY_DELAYS: [Duration; 5] = [
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
    Duration::from_secs(8),
];

/// How long to wait for the engine to say whether a reopen worked. The engine
/// may be busy loading a pack; with no answer, the worker does not retry.
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

/// One OS notification that may concern the audio output.
#[derive(Debug)]
enum Notification {
    Resumed,
    DefaultRenderChanged,
    /// A render endpoint became active, by endpoint ID.
    RenderActive(String),
    /// A render endpoint stopped being active or was removed, by endpoint ID.
    RenderGone(String),
}

static NOTIFICATION_TX: OnceLock<Sender<Notification>> = OnceLock::new();

#[implement(IMMNotificationClient)]
struct EndpointNotificationClient {
    tx: Sender<Notification>,
}

impl EndpointNotificationClient {
    /// Forwards `make(id)` when `device_id` is a render endpoint. Only copies
    /// the ID: a notification callback must not block or call back into COM.
    fn send_render(&self, device_id: &PCWSTR, make: fn(String) -> Notification) {
        if device_id.is_null() {
            return;
        }
        // SAFETY: Windows passes a valid NUL-terminated endpoint ID string.
        let Ok(id) = (unsafe { device_id.to_string() }) else {
            return;
        };
        if id.starts_with(RENDER_ENDPOINT_PREFIX) {
            let _ = self.tx.send(make(id));
        }
    }
}

impl IMMNotificationClient_Impl for EndpointNotificationClient {
    fn OnDeviceStateChanged(&self, device_id: &PCWSTR, new_state: DEVICE_STATE) -> Result<()> {
        if new_state == DEVICE_STATE_ACTIVE {
            self.send_render(device_id, Notification::RenderActive);
        } else {
            self.send_render(device_id, Notification::RenderGone);
        }
        Ok(())
    }

    fn OnDeviceAdded(&self, device_id: &PCWSTR) -> Result<()> {
        self.send_render(device_id, Notification::RenderActive);
        Ok(())
    }

    fn OnDeviceRemoved(&self, device_id: &PCWSTR) -> Result<()> {
        self.send_render(device_id, Notification::RenderGone);
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _device_id: &PCWSTR,
    ) -> Result<()> {
        // Windows fires this once per role; the console role is the one the
        // system default output follows.
        if flow == eRender && role == eConsole {
            let _ = self.tx.send(Notification::DefaultRenderChanged);
        }
        Ok(())
    }

    fn OnPropertyValueChanged(&self, _device_id: &PCWSTR, _key: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

pub fn spawn(engine: AudioEngineHandle) {
    let (tx, rx) = mpsc::channel();
    let _ = NOTIFICATION_TX.set(tx.clone());

    thread::spawn(move || {
        run_notification_worker(tx, rx, engine);
    });

    thread::spawn(run_power_notification_window);
}

fn run_notification_worker(
    tx: Sender<Notification>,
    rx: Receiver<Notification>,
    engine: AudioEngineHandle,
) {
    // The enumerator and the registered callback stay alive for the life of
    // the process: `NOTIFICATION_TX` keeps the channel open, so the loop below
    // never ends and nothing is ever unregistered.
    let endpoints = register_endpoint_notifications(tx);
    let enumerator = endpoints.as_ref().map(|(enumerator, _)| enumerator);

    // A failed reopen waiting to be tried again: what to resend, how many
    // tries were made, and how long to wait before the next one.
    let mut retry: Option<(OutputDeviceChanges, usize, Duration)> = None;
    loop {
        // Block until the OS says something; while a retry is due, wait at
        // most until then.
        let first = match &retry {
            None => match rx.recv() {
                Ok(notification) => Some(notification),
                Err(_) => return,
            },
            Some((_, _, delay)) => match rx.recv_timeout(*delay) {
                Ok(notification) => Some(notification),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
        };

        let fresh = first.is_some();
        let mut changes = match first {
            Some(first) => {
                let mut burst = vec![first];
                loop {
                    match rx.recv_timeout(COALESCE_WINDOW) {
                        Ok(notification) => burst.push(notification),
                        Err(RecvTimeoutError::Timeout) => break,
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                }
                collect_changes(burst, enumerator)
            }
            None => OutputDeviceChanges::default(),
        };
        let mut attempts = 0;
        if let Some((pending, made, _)) = retry.take() {
            changes.resumed |= pending.resumed;
            changes.default_changed |= pending.default_changed;
            // Fresh news starts the tries over; a retry that came due with
            // nothing new carries the count on.
            if !fresh {
                attempts = made;
            }
        }
        if changes.is_empty() {
            continue;
        }

        crate::always_print!(
            "🔄 [AudioNotifications] Audio-device change (try {}): {:?}",
            attempts + 1,
            changes
        );
        let (reply_tx, reply_rx) = mpsc::channel();
        engine.send(AudioCommand::OutputDevicesChanged { changes: changes.clone(), reply: reply_tx });
        let reopened = reply_rx.recv_timeout(REPLY_TIMEOUT).unwrap_or(true);
        if !reopened {
            retry = retry_after_failure(&changes, attempts);
            if retry.is_none() && (changes.resumed || changes.default_changed) {
                crate::always_eprint!(
                    "❌ [AudioNotifications] Giving up reopening the audio output for now"
                );
            }
        }
    }
}

/// What to try again, and after how long, once a reopen for `changes` failed
/// after `attempts_made` earlier tries. Only a resume or a new default is
/// retried: those have no later event to bring the sound back. A chosen
/// device that is gone stays quiet until Windows reports it back.
fn retry_after_failure(
    changes: &OutputDeviceChanges,
    attempts_made: usize,
) -> Option<(OutputDeviceChanges, usize, Duration)> {
    if !changes.resumed && !changes.default_changed {
        return None;
    }
    let delay = *RETRY_DELAYS.get(attempts_made)?;
    let again = OutputDeviceChanges {
        resumed: changes.resumed,
        default_changed: changes.default_changed,
        ..Default::default()
    };
    Some((again, attempts_made + 1, delay))
}

/// Registers for Core Audio endpoint notifications on this thread's MTA.
/// Resume notifications still arrive when this fails.
fn register_endpoint_notifications(
    tx: Sender<Notification>,
) -> Option<(IMMDeviceEnumerator, IMMNotificationClient)> {
    // SAFETY: this dedicated thread owns its MTA COM apartment for its
    // lifetime, and every COM object below stays on it.
    unsafe {
        if let Err(error) = CoInitializeEx(None, COINIT_MULTITHREADED).ok() {
            crate::always_eprint!(
                "❌ [AudioNotifications] Could not initialize COM notifications: {}",
                error
            );
            return None;
        }
        let enumerator: IMMDeviceEnumerator =
            match CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                Ok(enumerator) => enumerator,
                Err(error) => {
                    crate::always_eprint!(
                        "❌ [AudioNotifications] Could not create endpoint enumerator: {}",
                        error
                    );
                    return None;
                }
            };
        let callback: IMMNotificationClient = EndpointNotificationClient { tx }.into();
        if let Err(error) = enumerator.RegisterEndpointNotificationCallback(&callback) {
            crate::always_eprint!(
                "❌ [AudioNotifications] Could not register endpoint notifications: {}",
                error
            );
            return None;
        }
        Some((enumerator, callback))
    }
}

/// Folds a burst into one change set, reading each endpoint's friendly name
/// so the engine can tell its own output from the others.
fn collect_changes(
    burst: Vec<Notification>,
    enumerator: Option<&IMMDeviceEnumerator>,
) -> OutputDeviceChanges {
    let mut changes = OutputDeviceChanges::default();
    for notification in burst {
        match notification {
            Notification::Resumed => changes.resumed = true,
            Notification::DefaultRenderChanged => changes.default_changed = true,
            Notification::RenderActive(id) => {
                if let Some(name) = friendly_name(enumerator, &id)
                    && !changes.arrived.contains(&name)
                {
                    changes.arrived.push(name);
                }
            }
            Notification::RenderGone(id) => {
                let name = friendly_name(enumerator, &id);
                if !changes.gone.contains(&name) {
                    changes.gone.push(name);
                }
            }
        }
    }
    changes
}

/// The endpoint's friendly name, which is the name cpal reports and the
/// saved device ID is built from.
fn friendly_name(enumerator: Option<&IMMDeviceEnumerator>, endpoint_id: &str) -> Option<String> {
    let enumerator = enumerator?;
    let wide: Vec<u16> = endpoint_id.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: called on the COM thread that created `enumerator`; `wide` is
    // NUL-terminated and outlives the call.
    unsafe {
        let device = enumerator.GetDevice(PCWSTR(wide.as_ptr())).ok()?;
        let store = device.OpenPropertyStore(STGM_READ).ok()?;
        let value = store.GetValue(&PKEY_Device_FriendlyName).ok()?;
        let name = PropVariantToBSTR(&value).ok()?.to_string();
        (!name.is_empty()).then_some(name)
    }
}

fn run_power_notification_window() {
    use std::ptr::{null, null_mut};
    use winapi::shared::minwindef::HINSTANCE;
    use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
    use winapi::shared::windef::HWND;
    use winapi::um::libloaderapi::GetModuleHandleW;
    use winapi::um::winuser::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, PBT_APMRESUMEAUTOMATIC, WM_POWERBROADCAST, WNDCLASSW, WS_EX_TOOLWINDOW,
        WS_POPUP,
    };

    unsafe extern "system" fn window_proc(
        hwnd: HWND,
        message: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_POWERBROADCAST
            && wparam == PBT_APMRESUMEAUTOMATIC
            && let Some(tx) = NOTIFICATION_TX.get()
        {
            let _ = tx.send(Notification::Resumed);
        }
        // SAFETY: forwarding unhandled messages to the standard window proc.
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    let class_name: Vec<u16> = "MechvibesAudioNotifications\0".encode_utf16().collect();
    // SAFETY: this thread creates and owns its window and message loop. The
    // window is never shown; a hidden top-level window still receives the
    // power broadcast, which a message-only window would not.
    unsafe {
        let instance = GetModuleHandleW(null()) as HINSTANCE;
        if instance.is_null() {
            crate::always_eprint!(
                "❌ [AudioNotifications] Could not get the Windows module handle"
            );
            return;
        }

        let window_class = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
        };
        if RegisterClassW(&window_class) == 0 {
            crate::always_eprint!(
                "❌ [AudioNotifications] Could not register the Windows notification window"
            );
            return;
        }

        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if window.is_null() {
            crate::always_eprint!(
                "❌ [AudioNotifications] Could not create the Windows notification window"
            );
            return;
        }

        let mut message = std::mem::zeroed();
        loop {
            match GetMessageW(&mut message, null_mut(), 0, 0) {
                0 => break,
                -1 => {
                    crate::always_eprint!("❌ [AudioNotifications] Windows message loop failed");
                    break;
                }
                _ => {
                    TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_reopen_after_resume_is_tried_again_with_growing_waits() {
        let changes = OutputDeviceChanges { resumed: true, ..Default::default() };
        let mut attempts = 0;
        let mut waits = Vec::new();
        while let Some((again, made, delay)) = retry_after_failure(&changes, attempts) {
            assert!(again.resumed);
            assert_eq!(made, attempts + 1);
            waits.push(delay);
            attempts = made;
        }
        assert_eq!(waits, RETRY_DELAYS.to_vec());
        assert!(waits.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn a_failed_reopen_after_a_new_default_is_tried_again() {
        let changes = OutputDeviceChanges { default_changed: true, ..Default::default() };
        let (again, _, _) = retry_after_failure(&changes, 0).expect("retried");
        assert!(again.default_changed);
        assert!(!again.resumed);
    }

    #[test]
    fn a_chosen_device_that_is_gone_is_not_retried() {
        // It comes back with its own "became active" notification; trying
        // again on a timer would only walk the device list for nothing.
        let changes = OutputDeviceChanges {
            gone: vec![Some("Headphones".to_string())],
            ..Default::default()
        };
        assert!(retry_after_failure(&changes, 0).is_none());
    }

    #[test]
    fn a_retry_resends_only_the_resume_and_default_flags() {
        let changes = OutputDeviceChanges {
            resumed: true,
            arrived: vec!["Monitor (HDMI)".to_string()],
            gone: vec![None],
            ..Default::default()
        };
        let (again, _, _) = retry_after_failure(&changes, 0).expect("retried");
        assert!(again.arrived.is_empty());
        assert!(again.gone.is_empty());
    }
}
