//! Windows audio endpoint and resume notifications.
//!
//! The notification threads never enumerate devices or touch an audio stream.
//! They coalesce OS event bursts and ask the audio engine to reopen its stream.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;

use windows::core::{implement, Result, PCWSTR};
use windows::Win32::Media::Audio::{
    eRender, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, MMDeviceEnumerator, DEVICE_STATE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

use crate::libs::audio::{AudioCommand, AudioEngineHandle};

const COALESCE_WINDOW: Duration = Duration::from_millis(400);

static POWER_EVENT_TX: OnceLock<Sender<()>> = OnceLock::new();

#[implement(IMMNotificationClient)]
struct EndpointNotificationClient {
    tx: Sender<()>,
}

impl EndpointNotificationClient {
    fn notify(&self) {
        let _ = self.tx.send(());
    }
}

impl IMMNotificationClient_Impl for EndpointNotificationClient {
    fn OnDeviceStateChanged(&self, _device_id: &PCWSTR, _new_state: DEVICE_STATE) -> Result<()> {
        self.notify();
        Ok(())
    }

    fn OnDeviceAdded(&self, _device_id: &PCWSTR) -> Result<()> {
        self.notify();
        Ok(())
    }

    fn OnDeviceRemoved(&self, _device_id: &PCWSTR) -> Result<()> {
        self.notify();
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        _role: ERole,
        _device_id: &PCWSTR,
    ) -> Result<()> {
        if flow == eRender {
            self.notify();
        }
        Ok(())
    }

    fn OnPropertyValueChanged(
        &self,
        _device_id: &PCWSTR,
        _key: &windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY,
    ) -> Result<()> {
        Ok(())
    }
}

pub fn spawn(engine: AudioEngineHandle) {
    let (tx, rx) = mpsc::channel();
    let _ = POWER_EVENT_TX.set(tx.clone());

    thread::spawn(move || {
        run_notification_worker(rx, engine);
    });

    thread::spawn(move || {
        run_power_notification_window();
    });
}

fn run_notification_worker(rx: Receiver<()>, engine: AudioEngineHandle) {
    // SAFETY: this dedicated thread owns its MTA COM apartment for its lifetime.
    let initialized = unsafe {
        match CoInitializeEx(None, COINIT_MULTITHREADED).ok() {
            Ok(()) => true,
            Err(error) => {
                crate::always_eprint!(
                    "❌ [AudioNotifications] Could not initialize COM notifications: {}",
                    error
                );
                false
            }
        }
    };

    let enumerator = if initialized {
        // SAFETY: COM is initialized on this thread, and the enumerator stays
        // on this thread until the process exits.
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
            .map_err(|error| {
                crate::always_eprint!(
                    "❌ [AudioNotifications] Could not create endpoint enumerator: {}",
                    error
                );
            })
            .ok()
    } else {
        None
    };

    let callback = enumerator
        .as_ref()
        .map(|enumerator: &IMMDeviceEnumerator| {
            let callback: IMMNotificationClient = EndpointNotificationClient {
                tx: tx_for_worker(),
            }
            .into();
            // SAFETY: registration and unregistration happen on the same COM
            // apartment thread, and `callback` remains alive while registered.
            if let Err(error) =
                unsafe { enumerator.RegisterEndpointNotificationCallback(&callback) }
            {
                crate::always_eprint!(
                    "❌ [AudioNotifications] Could not register endpoint notifications: {}",
                    error
                );
                None
            } else {
                Some(callback)
            }
        })
        .flatten();

    loop {
        match rx.recv_timeout(COALESCE_WINDOW) {
            Ok(()) => {
                while rx.recv_timeout(COALESCE_WINDOW).is_ok() {}
                crate::always_print!(
                    "🔄 [AudioNotifications] Reopening audio output after Windows endpoint/resume notification"
                );
                engine.send(AudioCommand::ReopenConfiguredDevice);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    if let (Some(enumerator), Some(callback)) = (enumerator, callback) {
        // SAFETY: this is the same apartment that registered the callback.
        if let Err(error) = unsafe { enumerator.UnregisterEndpointNotificationCallback(&callback) }
        {
            crate::always_eprint!(
                "❌ [AudioNotifications] Could not unregister endpoint notifications: {}",
                error
            );
        }
    }
    if initialized {
        // SAFETY: balances the successful CoInitializeEx above.
        unsafe { CoUninitialize() };
    }
}

fn tx_for_worker() -> Sender<()> {
    POWER_EVENT_TX
        .get()
        .expect("notification sender is initialized before the worker starts")
        .clone()
}

fn run_power_notification_window() {
    use std::ptr::{null, null_mut};
    use winapi::shared::minwindef::HINSTANCE;
    use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
    use winapi::shared::windef::HWND;
    use winapi::um::dbt::DBT_DEVNODES_CHANGED;
    use winapi::um::libloaderapi::GetModuleHandleW;
    use winapi::um::winuser::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassW,
        TranslateMessage, PBT_APMRESUMEAUTOMATIC, WM_DEVICECHANGE, WM_POWERBROADCAST, WNDCLASSW,
        WS_EX_TOOLWINDOW, WS_POPUP,
    };

    unsafe extern "system" fn window_proc(
        hwnd: HWND,
        message: UINT,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if (message == WM_POWERBROADCAST && wparam == PBT_APMRESUMEAUTOMATIC)
            || (message == WM_DEVICECHANGE && wparam == DBT_DEVNODES_CHANGED)
        {
            if let Some(tx) = POWER_EVENT_TX.get() {
                let _ = tx.send(());
            }
        }
        // SAFETY: forwarding unhandled messages to the standard window proc.
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    let class_name: Vec<u16> = "MechvibesAudioNotifications\0".encode_utf16().collect();
    // SAFETY: this thread creates and owns its window and message loop.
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
