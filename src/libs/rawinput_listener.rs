//! Windows Raw Input capture - runs in the **input worker process**
//! (`input_worker.rs`), never in the UI process.
//!
//! Delivers `WM_INPUT` to a hidden window registered with `RIDEV_INPUTSINK`
//! so keyboard/mouse events arrive regardless of which window has focus -
//! the fix for "no sound while the app itself is focused" on Windows.
//!
//! Why a separate process: Windows allows only ONE Raw Input target window
//! per device class per process, and tao/wry registers keyboard+mouse raw
//! input for its own window once the Dioxus UI is built, overwriting any
//! registration we make in that process. Verified empirically in Phase 4:
//! immediately after startup the registration points at our HWND with
//! `RIDEV_INPUTSINK` (flags=0x100); ~5s later (UI up) it points at tao's
//! HWND with flags=0, and our message loop then receives zero messages -
//! not just zero `WM_INPUT`, zero messages of any kind. The limit is
//! per-process, so a worker process with no webview in it is unaffected.
//!
//! Two findings from that debugging worth keeping:
//!   1. A message-only (`HWND_MESSAGE`) window NEVER receives `WM_INPUT`,
//!      even though `RegisterRawInputDevices` reports success. Must be a
//!      normal window that simply is never shown.
//!   2. Running the listener on a spawned thread is fine - the message loop
//!      does not have to be on the process's main thread.
//!
//! ## The keyboard hook beside Raw Input
//!
//! Windows handles its own shortcuts (Alt+Tab, Win+D, ...) and keys other apps
//! claim with `RegisterHotKey` before Raw Input sees them: the key-down never
//! arrives as `WM_INPUT`, only the key-up does. A low-level keyboard hook
//! (`WH_KEYBOARD_LL`, on a thread of its own) runs before that step and does
//! see the down, so a key event the hook saw without a Raw Input copy shortly
//! after is played as swallowed (`HookKeys`). Raw Input stays the source for
//! everything else, since only it knows which keyboard a key came from.
//!
//! Windows-only. macOS/Linux keep using `input_listener.rs` +
//! `focused_input_listener.rs` (rdev/device_query/evdev), unaffected by
//! this file.
#![cfg(target_os = "windows")]

use std::collections::{ HashMap, HashSet };
use std::ptr::null_mut;
use std::sync::atomic::{ AtomicUsize, Ordering };
use std::time::{ Duration, Instant };

use winapi::shared::minwindef::{ LPARAM, LRESULT, UINT, WPARAM };
use winapi::shared::windef::HWND;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::winuser::*;

use crate::libs::input_device_manager::InputDeviceManager;

/// One captured input event, before it is turned into a wire line.
///
/// `device_id` is the same hash of the Raw Input device name that
/// `InputDeviceManager` produces for the Settings device list, so the UI
/// process can match it against `AppConfig.enabled_keyboards`/`enabled_mice`
/// without the worker needing to read config at all.
pub struct RawInputEvent<'a> {
    pub kind: EventKind,
    pub device_id: Option<String>,
    pub code: &'a str,
    pub is_down: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum EventKind {
    Keyboard,
    Mouse,
}

/// Per-thread state the WndProc uses. Only ever touched from this one
/// thread's message loop - Raw Input delivers `WM_INPUT` synchronously to
/// the window that registered for it, on that window's thread.
struct ListenerState {
    sink: Box<dyn FnMut(RawInputEvent)>,
    pressed_keys: HashSet<String>,
    pressed_buttons: HashSet<String>,
    /// Resolving a device id costs three `GetRawInputDeviceInfoW` round
    /// trips plus a registry lookup for the friendly name, which is far too
    /// much to repeat inside the WndProc for every keystroke. Handles are
    /// stable for as long as a device is attached, so the answer is cached.
    /// A stale entry for an unplugged device is harmless - the handle is
    /// never reused for a different device while this process lives.
    device_ids: HashMap<usize, Option<String>>,
    /// Key events the keyboard hook saw that Raw Input has not reported yet.
    hook_keys: HookKeys,
    /// The keyboard the last real key came from. A swallowed press has no
    /// Raw Input packet, so it takes this one's id for the per-device filter.
    last_keyboard: Option<String>,
    /// The listener window, which owns the swallowed-key timer.
    hwnd: HWND,
    timer_running: bool,
}

impl ListenerState {
    fn device_id(&mut self, handle: winapi::shared::ntdef::HANDLE) -> Option<String> {
        self.device_ids
            .entry(handle as usize)
            .or_insert_with(|| InputDeviceManager::device_id_for_handle(handle).ok())
            .clone()
    }
}

thread_local! {
    static STATE: std::cell::RefCell<Option<ListenerState>> = const {
        std::cell::RefCell::new(None)
    };
}

/// Runs the Raw Input message loop on the calling thread, handing every
/// key/button transition to `sink`. Blocks until the message loop ends, so
/// callers that need to keep working should run this on its own thread.
///
/// Device filtering and hotkey detection are deliberately NOT done here:
/// the worker process has no config, the UI process owns both (see
/// `input_worker_host.rs`). Key-repeat suppression IS done here, to keep
/// held-key traffic off the IPC pipe.
pub fn run_rawinput_loop(sink: Box<dyn FnMut(RawInputEvent)>) -> Result<(), String> {
    STATE.with(|s| {
        *s.borrow_mut() = Some(ListenerState {
            sink,
            pressed_keys: HashSet::new(),
            pressed_buttons: HashSet::new(),
            device_ids: HashMap::new(),
            hook_keys: HookKeys::default(),
            last_keyboard: None,
            hwnd: null_mut(),
            timer_running: false,
        });
    });

    run_message_loop()
}

fn run_message_loop() -> Result<(), String> {
    let class_name = to_wide("MechvibesRawInputListener");

    unsafe {
        let hinstance = GetModuleHandleW(null_mut());

        let wnd_class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: null_mut(),
        };

        if RegisterClassExW(&wnd_class) == 0 {
            let err = winapi::um::errhandlingapi::GetLastError();
            return Err(format!("RegisterClassExW failed (GetLastError={})", err));
        }

        // NOT a message-only window (HWND_MESSAGE): those are excluded from
        // Windows' input system and never receive WM_INPUT, even with a
        // successful RegisterRawInputDevices call (verified empirically -
        // registration succeeded but zero WM_INPUT arrived). A normal
        // top-level window that is simply never shown (no WS_VISIBLE) and
        // kept off the taskbar (WS_EX_TOOLWINDOW) is invisible to the user
        // while still being a valid Raw Input target.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            null_mut(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut()
        );

        if hwnd.is_null() {
            let err = winapi::um::errhandlingapi::GetLastError();
            return Err(format!("CreateWindowExW failed (GetLastError={})", err));
        }

        register_raw_input_devices(hwnd)?;

        STATE.with(|s| {
            if let Some(state) = s.borrow_mut().as_mut() {
                state.hwnd = hwnd;
            }
        });

        spawn_hook_thread(hwnd);

        eprintln!("[worker] Raw Input registered, listening (focus-independent)");

        let mut msg: MSG = std::mem::zeroed();
        // Blocks until a message arrives - no polling, no fixed-interval
        // wakeups. Returns 0 on WM_QUIT, -1 on error, >0 otherwise.
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                0 => {
                    break;
                } // WM_QUIT
                -1 => {
                    let err = winapi::um::errhandlingapi::GetLastError();
                    return Err(format!("GetMessageW failed (GetLastError={})", err));
                }
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }

    Ok(())
}

fn register_raw_input_devices(hwnd: HWND) -> Result<(), String> {
    let devices = [
        RAWINPUTDEVICE {
            usUsagePage: 0x01, // Generic Desktop Controls
            usUsage: 0x06, // Keyboard
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x02, // Mouse
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
    ];

    let ok = unsafe {
        RegisterRawInputDevices(
            devices.as_ptr(),
            devices.len() as u32,
            std::mem::size_of::<RAWINPUTDEVICE>() as u32
        )
    };

    if ok == 0 {
        let err = unsafe { winapi::um::errhandlingapi::GetLastError() };
        return Err(format!("RegisterRawInputDevices failed (GetLastError={})", err));
    }

    Ok(())
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM
) -> LRESULT {
    match msg {
        WM_INPUT => {
            handle_wm_input(lparam);
            // MSDN requires DefWindowProc to run for WM_INPUT so the system
            // can clean up the raw input buffer behind this message; a
            // handler that returns 0 on its own leaks it.
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_HOOK_KEY => {
            handle_hook_key(wparam, lparam);
            0
        }
        WM_TIMER if wparam == SWALLOWED_KEY_TIMER => {
            play_swallowed_keys();
            0
        }
        WM_DESTROY => {
            unsafe {
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn handle_wm_input(lparam: LPARAM) {
    let mut size: u32 = 0;
    unsafe {
        GetRawInputData(
            lparam as HRAWINPUT,
            RID_INPUT,
            null_mut(),
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32
        );
    }
    if size == 0 {
        return;
    }

    // Backed by `u64` for two reasons a `Vec<u8>` cannot give: `RAWINPUT`
    // needs 8-byte alignment (its header holds a HANDLE and a WPARAM), and
    // the reference below must cover a whole `RAWINPUT`. Windows reports
    // only the bytes the actual event needs - a keyboard packet is smaller
    // than the mouse arm of the union - so a buffer sized to `size` alone
    // would leave the reference pointing at less memory than its type
    // claims. Both are UB by Rust's rules even where the reads happen to
    // stay in bounds today.
    let capacity = (size as usize).max(std::mem::size_of::<RAWINPUT>());
    let words = capacity.div_ceil(std::mem::size_of::<u64>());
    let mut buffer = vec![0u64; words];

    let read = unsafe {
        GetRawInputData(
            lparam as HRAWINPUT,
            RID_INPUT,
            buffer.as_mut_ptr() as *mut _,
            &mut size,
            std::mem::size_of::<RAWINPUTHEADER>() as u32
        )
    };
    if read != size {
        return;
    }

    // SAFETY: `buffer` is `u64`-aligned and at least `size_of::<RAWINPUT>()`
    // bytes long, and `GetRawInputData` reported it filled `size` of those
    // bytes with a `RAWINPUT`. The trailing bytes beyond `size` are the
    // zeroes the vec was created with, never read for the reported `dwType`.
    let raw = unsafe { &*(buffer.as_ptr() as *const RAWINPUT) };

    match raw.header.dwType {
        RIM_TYPEKEYBOARD => handle_keyboard(raw),
        RIM_TYPEMOUSE => handle_mouse(raw),
        _ => {}
    }
}

fn handle_keyboard(raw: &RAWINPUT) {
    let kbd = unsafe { raw.data.keyboard() };

    // RI_KEY_TERMSRV_SET_LED/SHADOW are synthetic (terminal services), not
    // physical key events - skip them same as the flags rdev filters.
    if (kbd.Flags as u32) & (RI_KEY_TERMSRV_SET_LED | RI_KEY_TERMSRV_SHADOW) != 0 {
        return;
    }

    let is_up = (kbd.Flags as u32) & RI_KEY_BREAK != 0;
    let is_e0 = (kbd.Flags as u32) & RI_KEY_E0 != 0;

    let Some(code) = map_vkey_to_code(kbd.VKey, kbd.MakeCode, is_e0) else {
        return;
    };

    STATE.with(|s| {
        let mut state_ref = s.borrow_mut();
        let Some(state) = state_ref.as_mut() else {
            return;
        };

        // Raw Input has this key now, so the hook's copies are not swallowed.
        // A quick tap of a swallowed key can bring its up before the grace
        // period ends; that up still plays through OrphanUp below.
        if !state.hook_keys.raw_event(&code, is_up, Instant::now(), &mut state.pressed_keys) {
            return;
        }

        let device_id = state.device_id(raw.header.hDevice);
        if device_id.is_some() {
            state.last_keyboard = device_id.clone();
        }

        let Some(transition) = classify_key_transition(&mut state.pressed_keys, &code, is_up) else {
            return;
        };

        // Emitted before the up below so downstream sees a well-formed
        // down-then-up pair. Both carry the real `device_id`, so the
        // per-device filter and the injected-input filter (both in
        // `input_worker_host.rs`) judge the synthesized down by exactly
        // the same rules as a real one - a claimed key on a disabled or
        // injected source stays silent.
        if transition == KeyTransition::OrphanUp {
            (state.sink)(RawInputEvent {
                kind: EventKind::Keyboard,
                device_id: device_id.clone(),
                code: &code,
                is_down: true,
            });
        }

        (state.sink)(RawInputEvent {
            kind: EventKind::Keyboard,
            device_id,
            code: &code,
            is_down: !is_up,
        });
    });
}

/// How long a key event the keyboard hook saw may wait for its Raw Input copy
/// before it counts as swallowed. Raw Input follows the hook by 1-10 ms
/// (measured, including while the Alt+Tab switcher opens), so this stays
/// well clear of a normal key while keeping a swallowed one prompt. Windows
/// runs the timer in steps of about 15.6 ms, so a swallowed press plays
/// 20-32 ms after it happened.
const SWALLOWED_KEY_GRACE: Duration = Duration::from_millis(20);

/// A key still in `pressed_keys` whose last down, from either source, is
/// older than this has been released without anyone seeing it (Win+L moves
/// the release to the secure desktop, a remapper can eat both halves).
/// A held key repeats at least every 400 ms after a first delay of at most
/// 1 s, so no key that is really held goes this long without a down.
const STALE_PRESS_AFTER: Duration = Duration::from_millis(1200);

/// A Raw Input up that turns up this long after the hook's copy was already
/// played is the same release arriving late, not a new key.
const LATE_RELEASE_WINDOW: Duration = Duration::from_millis(1000);

/// `SetTimer` id of the timer that plays swallowed keys. It runs only while
/// a key is pending, at the shortest interval Windows allows.
const SWALLOWED_KEY_TIMER: usize = 1;
const SWALLOWED_KEY_TICK_MS: u32 = USER_TIMER_MINIMUM;

/// Posted from the hook thread to the listener window for every key event
/// the hook sees. WPARAM is the virtual key, LPARAM the scan code in its low
/// 16 bits plus the `HOOK_*` flags.
const WM_HOOK_KEY: UINT = WM_APP + 1;
const HOOK_EXTENDED: isize = 1 << 16;
const HOOK_INJECTED: isize = 1 << 17;
const HOOK_UP: isize = 1 << 18;

/// Set by Windows on the Left Ctrl it adds in front of AltGr. Raw Input never
/// reports that Ctrl, so it would otherwise always look swallowed.
const ALTGR_FAKE_CTRL_SCANCODE_BIT: u32 = 0x200;

/// The listener window the hook thread posts to.
static HOOK_TARGET: AtomicUsize = AtomicUsize::new(0);

/// Runs the low-level keyboard hook on a thread of its own.
///
/// Windows calls a low-level hook on the thread that installed it, and holds
/// every keystroke on the machine until it returns. The listener thread
/// writes each event to the host's pipe and can block there, so the hook
/// lives on a thread that only ever posts a message and returns. A blocked
/// listener then only delays sounds, never the keyboard, and Windows has no
/// reason to drop the hook for being slow.
fn spawn_hook_thread(target: HWND) {
    HOOK_TARGET.store(target as usize, Ordering::Release);
    std::thread::spawn(|| unsafe {
        let hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_hook),
            GetModuleHandleW(null_mut()),
            0
        );
        if hook.is_null() {
            let err = winapi::um::errhandlingapi::GetLastError();
            // Keys still play; only swallowed presses fall back to sounding
            // on release (KeyTransition::OrphanUp).
            eprintln!(
                "[worker] Keyboard hook unavailable (GetLastError={}), keys held by Windows shortcuts play on release",
                err
            );
            return;
        }

        // The hook is called from inside this loop, so it has to keep
        // pumping even though nothing is ever posted to this thread.
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    });
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION {
        // SAFETY: for HC_ACTION, lparam points at a KBDLLHOOKSTRUCT that
        // stays valid for the duration of this call.
        let info = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        if info.scanCode & ALTGR_FAKE_CTRL_SCANCODE_BIT == 0 {
            let is_up = wparam == (WM_KEYUP as WPARAM) || wparam == (WM_SYSKEYUP as WPARAM);
            let mut packed = (info.scanCode & 0xffff) as isize;
            if info.flags & LLKHF_EXTENDED != 0 {
                packed |= HOOK_EXTENDED;
            }
            if info.flags & LLKHF_INJECTED != 0 {
                packed |= HOOK_INJECTED;
            }
            if is_up {
                packed |= HOOK_UP;
            }
            let target = HOOK_TARGET.load(Ordering::Acquire) as HWND;
            unsafe {
                PostMessageW(target, WM_HOOK_KEY, info.vkCode as WPARAM, packed);
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
}

/// Handles one key event from the hook thread on the listener thread, and
/// makes sure the timer that will play it, should Raw Input never report it,
/// is running.
fn handle_hook_key(vkey: WPARAM, packed: LPARAM) {
    let scancode = (packed & 0xffff) as u16;
    let Some(code) = map_vkey_to_code(vkey as u16, scancode, packed & HOOK_EXTENDED != 0) else {
        return;
    };
    let injected = packed & HOOK_INJECTED != 0;
    let now = Instant::now();

    STATE.with(|s| {
        let mut state_ref = s.borrow_mut();
        let Some(state) = state_ref.as_mut() else {
            return;
        };
        let waiting = if packed & HOOK_UP != 0 {
            state.hook_keys.hook_up(&code, injected, now, &state.pressed_keys)
        } else {
            state.hook_keys.hook_down(&code, injected, now, &mut state.pressed_keys)
        };
        if waiting && !state.timer_running {
            unsafe {
                SetTimer(state.hwnd, SWALLOWED_KEY_TIMER, SWALLOWED_KEY_TICK_MS, None);
            }
            state.timer_running = true;
        }
    });
}

/// Plays every key event whose grace period ran out without a Raw Input
/// copy, and stops the timer once nothing is waiting.
fn play_swallowed_keys() {
    STATE.with(|s| {
        let mut state_ref = s.borrow_mut();
        let Some(state) = state_ref.as_mut() else {
            return;
        };
        let now = Instant::now();

        for event in state.hook_keys.take_expired(now) {
            if !apply_swallowed(&mut state.pressed_keys, &mut state.hook_keys, &event, now) {
                continue;
            }
            // An injected key keeps no device, exactly like its Raw Input
            // packet would, so the on-screen keyboard setting still applies.
            let device_id = if event.injected { None } else { state.last_keyboard.clone() };
            (state.sink)(RawInputEvent {
                kind: EventKind::Keyboard,
                device_id,
                code: &event.code,
                is_down: event.is_down,
            });
        }

        if state.hook_keys.is_empty() {
            unsafe {
                KillTimer(state.hwnd, SWALLOWED_KEY_TIMER);
            }
            state.timer_running = false;
        }
    });
}

/// Applies a swallowed key event to `pressed_keys` and says whether to emit
/// it. A down goes in like any other, so a Raw Input down that arrives late
/// anyway is dropped as a repeat. An up only counts for a key that is down.
fn apply_swallowed(
    pressed_keys: &mut HashSet<String>,
    hook_keys: &mut HookKeys,
    event: &HookKeyEvent,
    now: Instant
) -> bool {
    if event.is_down {
        classify_key_transition(pressed_keys, &event.code, false).is_some()
    } else if pressed_keys.remove(&event.code) {
        hook_keys.played_release(&event.code, now);
        true
    } else {
        false
    }
}

/// Key events the keyboard hook reported that Raw Input has not, yet.
///
/// The hook runs before Windows decides a key belongs to a shortcut, Raw
/// Input after, so every key reaches the hook and only the ones Windows keeps
/// for itself go missing from Raw Input. Order does not matter for
/// correctness: a Raw Input event for the key clears its entries, and a press
/// already in `pressed_keys` is never recorded, so a key plays once whichever
/// side reports it first.
///
/// Releases are followed too. A press Raw Input never saw can also have a
/// release Raw Input never sees (another program's hook eating both halves,
/// a window running as administrator), and a key left in `pressed_keys`
/// would make its next real press look like a repeat and stay silent.
#[derive(Default)]
struct HookKeys {
    waiting: Vec<HookKeyEvent>,
    /// When each key last went down, from either source, auto-repeat
    /// included. Tells a held key from one whose release nobody saw.
    last_down: HashMap<String, Instant>,
    /// Releases played from the hook, so their Raw Input copy, should it
    /// still turn up, is not played as a second key.
    played_releases: Vec<(String, Instant)>,
}

#[derive(Clone, PartialEq, Debug)]
struct HookKeyEvent {
    code: String,
    is_down: bool,
    injected: bool,
    deadline: Instant,
}

impl HookKeys {
    /// Records a hook key-down. Returns whether it is now waiting. A key that
    /// is already down (auto-repeat, or Raw Input got there first) is not,
    /// unless it has been down far longer than a held key could go without
    /// repeating: then its release was lost, and it is dropped from
    /// `pressed_keys` so this press counts.
    fn hook_down(
        &mut self,
        code: &str,
        injected: bool,
        now: Instant,
        pressed_keys: &mut HashSet<String>
    ) -> bool {
        let previous = self.last_down.insert(code.to_string(), now);
        if pressed_keys.contains(code) {
            let stale = previous.is_none_or(|at| now.duration_since(at) >= STALE_PRESS_AFTER);
            if !stale {
                return false;
            }
            pressed_keys.remove(code);
        }
        if self.waiting.iter().any(|e| e.code == code && e.is_down) {
            return false;
        }
        self.push(code, true, injected, now);
        true
    }

    /// Records a hook key-up for a key that is down or about to be. Returns
    /// whether it is now waiting.
    fn hook_up(
        &mut self,
        code: &str,
        injected: bool,
        now: Instant,
        pressed_keys: &HashSet<String>
    ) -> bool {
        let pending_down = self.waiting.iter().any(|e| e.code == code && e.is_down);
        if !pressed_keys.contains(code) && !pending_down {
            return false;
        }
        self.push(code, false, injected, now);
        true
    }

    fn push(&mut self, code: &str, is_down: bool, injected: bool, now: Instant) {
        self.waiting.push(HookKeyEvent {
            code: code.to_string(),
            is_down,
            injected,
            deadline: now + SWALLOWED_KEY_GRACE,
        });
    }

    /// Raw Input reported this key, so the hook's copies were not swallowed.
    /// Returns false when the event is the late copy of a release already
    /// played from the hook, which must not play again. A down for a key
    /// whose release was lost (see `hook_down`) drops it from `pressed_keys`
    /// so the press counts, which also covers the case where the hook could
    /// not be installed.
    fn raw_event(
        &mut self,
        code: &str,
        is_up: bool,
        now: Instant,
        pressed_keys: &mut HashSet<String>
    ) -> bool {
        self.waiting.retain(|e| e.code != code);
        self.played_releases.retain(|(_, at)| now.duration_since(*at) < LATE_RELEASE_WINDOW);
        if !is_up {
            let previous = self.last_down.insert(code.to_string(), now);
            if previous.is_some_and(|at| now.duration_since(at) >= STALE_PRESS_AFTER) {
                pressed_keys.remove(code);
            }
            return true;
        }
        if pressed_keys.contains(code) {
            return true;
        }
        match self.played_releases.iter().position(|(c, _)| c == code) {
            Some(i) => {
                self.played_releases.remove(i);
                false
            }
            None => true,
        }
    }

    /// Notes a release played from the hook (see `raw_event`).
    fn played_release(&mut self, code: &str, now: Instant) {
        self.played_releases.push((code.to_string(), now));
    }

    /// Removes and returns, oldest first, the events still unreported at
    /// `now`.
    fn take_expired(&mut self, now: Instant) -> Vec<HookKeyEvent> {
        let mut expired = Vec::new();
        self.waiting.retain(|e| {
            if now >= e.deadline {
                expired.push(e.clone());
                false
            } else {
                true
            }
        });
        expired
    }

    fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

/// What one keyboard transition means once `pressed_keys` has been consulted.
#[derive(Clone, Copy, PartialEq, Debug)]
enum KeyTransition {
    /// First down of a press. Emit a down.
    Down,
    /// Release of a key whose down we saw. Emit an up.
    Up,
    /// Release of a key whose down we never saw, because another process
    /// claimed it with `RegisterHotKey`. Emit a synthesized down, then the up.
    OrphanUp,
}

/// Applies one raw key transition to `pressed_keys` and says what to emit.
/// `None` means the event is a key-repeat and should be dropped.
///
/// ## Why an orphan up implies a swallowed down
///
/// When another process registers a no-modifier hotkey (Rainmeter binding
/// F1-F3 is the reported case), Windows routes the KEY-DOWN to that process
/// as a `WM_HOTKEY` and never delivers it to Raw Input, but still delivers
/// the KEY-UP. Since every sound downstream is played on the down
/// transition, such a key was completely silent. An up with no recorded
/// down is therefore evidence that the down was swallowed, and synthesizing
/// it is what restores the sound.
///
/// ## Why this cannot double-fire on legitimately filtered input
///
/// This runs in the worker process at the very top of the pipeline, before
/// either filter that can drop a down:
///
/// 1. `pressed_keys` (here) - sees every raw event, filters nothing.
/// 2. `input_worker_host.rs::DeviceFilter::drops_injected_press` - drops NULL-hDevice
///    (injected/IME) presses unless on-screen keyboard sounds are on.
/// 3. `input_worker_host.rs::wire_for_event` - drops events from devices the
///    user disabled in Settings.
///
/// Because both filters sit *downstream*, a down they drop was still
/// recorded here first. Its matching up therefore finds the code present and
/// classifies as a plain `Up`, never `OrphanUp` - so a filtered source emits
/// no synthesized down. Only a down that never reached this layer at all,
/// which is exactly the hotkey case, produces one.
///
/// ## Auto-repeat
///
/// Holding a claimed key makes Windows swallow every repeated down and send
/// a single up at the end, so the user hears one sound per press-release
/// cycle rather than a repeat stream. Accepted: one sound is the fix's whole
/// point, and a claimed key held down is rare.
fn classify_key_transition(
    pressed_keys: &mut HashSet<String>,
    code: &str,
    is_up: bool
) -> Option<KeyTransition> {
    if is_up {
        return Some(if pressed_keys.remove(code) {
            KeyTransition::Up
        } else {
            KeyTransition::OrphanUp
        });
    }

    if pressed_keys.insert(code.to_string()) { Some(KeyTransition::Down) } else { None }
}

fn handle_mouse(raw: &RAWINPUT) {
    let mouse = unsafe { raw.data.mouse() };
    let flags = mouse.usButtonFlags;
    if flags == 0 {
        return; // pure movement event, no button state change
    }

    STATE.with(|s| {
        let mut state_ref = s.borrow_mut();
        let Some(state) = state_ref.as_mut() else {
            return;
        };

        let transitions = classify_mouse_packet(&mut state.pressed_buttons, flags, mouse.usButtonData);
        if transitions.is_empty() {
            return;
        }

        let device_id = state.device_id(raw.header.hDevice);
        for (code, is_down) in transitions {
            (state.sink)(RawInputEvent {
                kind: EventKind::Mouse,
                device_id: device_id.clone(),
                code,
                is_down,
            });
        }
    });
}

/// Applies one mouse packet's button flags to `pressed_buttons` and returns
/// what to emit, as `(code, is_down)` pairs in order.
///
/// Button flags come first, in `mouse_button_flag_pairs` order, with a repeated
/// down for a button already held dropped. A vertical wheel step follows as a
/// down-only `MouseWheelUp`/`MouseWheelDown`: the wheel has no release, so it is
/// never recorded in `pressed_buttons`, where it would make every later scroll
/// look like a repeat. One packet can carry both, for example a click made
/// while the wheel turns, and neither may hide the other.
fn classify_mouse_packet(
    pressed_buttons: &mut HashSet<String>,
    flags: u16,
    button_data: u16
) -> Vec<(&'static str, bool)> {
    let mut out = Vec::new();

    for (code, down_flag, up_flag) in mouse_button_flag_pairs() {
        if flags & down_flag != 0 {
            if pressed_buttons.insert(code.to_string()) {
                out.push((code, true));
            }
        } else if flags & up_flag != 0 {
            pressed_buttons.remove(code);
            out.push((code, false));
        }
    }

    if flags & RI_MOUSE_WHEEL != 0
        && let Some(code) = map_wheel_delta(button_data as i16)
    {
        out.push((code, true));
    }

    out
}

/// Translates a vertical wheel delta into a wheel button code.
///
/// Windows reports the delta in `usButtonData` as a signed value stored in an
/// unsigned field: positive is a turn away from the user (up), negative is
/// toward the user (down), in multiples of `WHEEL_DELTA` for a notched wheel
/// and smaller steps for a smooth one. Only the sign matters here, since the
/// engine plays one rate-limited impulse per scroll whatever its size. Zero
/// carries no direction and is ignored. The strings match what the Linux
/// listener emits and what soundpacks key their wheel sounds on.
///
/// Horizontal tilt (`RI_MOUSE_HWHEEL`, which reuses `usButtonData`) is not
/// read at all, so a tilt never plays as a vertical scroll.
fn map_wheel_delta(delta: i16) -> Option<&'static str> {
    if delta > 0 {
        Some("MouseWheelUp")
    } else if delta < 0 {
        Some("MouseWheelDown")
    } else {
        None
    }
}

/// `RAWMOUSE.usButtonFlags` only carries 5 button pairs (Left/Right/Middle/
/// XBUTTON1/XBUTTON2) per the Win32 Raw Input spec - there is no
/// `RI_MOUSE_BUTTON_6/7/8`. The old rdev listener's `Mouse6`/`Mouse7`/
/// `Mouse8` codes (`input_listener.rs::map_button_to_code`, `Button::Unknown`
/// arm) can't be reproduced through standard Raw Input; mice with more than
/// 5 buttons report the extras via a separate HID usage/RAWHID report, out
/// of scope for this phase (no known soundpack currently maps these - see
/// phase-04-raw-input-windows.md Risk Assessment).
fn mouse_button_flag_pairs() -> [(&'static str, u16, u16); 5] {
    [
        ("MouseLeft", RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP),
        ("MouseRight", RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_UP),
        ("MouseMiddle", RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_UP),
        ("Mouse4", RI_MOUSE_BUTTON_4_DOWN, RI_MOUSE_BUTTON_4_UP),
        ("Mouse5", RI_MOUSE_BUTTON_5_DOWN, RI_MOUSE_BUTTON_5_UP),
    ]
}

fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

/// Maps a Raw Input VKey + scancode + extended-key flags to the same key
/// code strings `input_listener.rs::map_key_to_code` produces from rdev, so
/// soundpack timing maps (keyed by these strings) work unchanged regardless
/// of which listener produced the event. VKey alone is ambiguous for
/// Left/Right modifier pairs and numpad-vs-navigation keys sharing a VKey
/// (e.g. VK_RETURN is both Enter and NumpadEnter) - the E0 "extended key"
/// flag disambiguates those, matching how Win32 itself distinguishes them.
fn map_vkey_to_code(vkey: u16, scancode: u16, is_e0: bool) -> Option<String> {
    use winapi::um::winuser::*;

    let code = match vkey as i32 {
        VK_BACK => "Backspace",
        VK_TAB => "Tab",
        VK_RETURN => {
            if is_e0 {
                "NumpadEnter"
            } else {
                "Enter"
            }
        }
        // Ctrl+Pause sends E1 and a different scancode (NumLock's), but
        // still carries VK_PAUSE - maps to Pause either way, same as
        // rdev's Key::Pause.
        VK_PAUSE => "Pause",
        VK_CAPITAL => "CapsLock",
        VK_ESCAPE => "Escape",
        VK_SPACE => "Space",
        VK_PRIOR => "PageUp",
        VK_NEXT => "PageDown",
        VK_END => "End",
        VK_HOME => "Home",
        VK_LEFT => "ArrowLeft",
        VK_UP => "ArrowUp",
        VK_RIGHT => "ArrowRight",
        VK_DOWN => "ArrowDown",
        VK_INSERT => "Insert",
        VK_DELETE => "Delete",

        // VK_0-VK_9 and VK_A-VK_Z are not defined constants in Win32 - per
        // MSDN, alphanumeric virtual-key codes equal their ASCII value
        // ('0'-'9' = 0x30-0x39, 'A'-'Z' = 0x41-0x5A), so match on the ASCII
        // literal directly (winapi crate omits these consts, matching the
        // Win32 header).
        0x30 => "Digit0",
        0x31 => "Digit1",
        0x32 => "Digit2",
        0x33 => "Digit3",
        0x34 => "Digit4",
        0x35 => "Digit5",
        0x36 => "Digit6",
        0x37 => "Digit7",
        0x38 => "Digit8",
        0x39 => "Digit9",

        0x41 => "KeyA",
        0x42 => "KeyB",
        0x43 => "KeyC",
        0x44 => "KeyD",
        0x45 => "KeyE",
        0x46 => "KeyF",
        0x47 => "KeyG",
        0x48 => "KeyH",
        0x49 => "KeyI",
        0x4a => "KeyJ",
        0x4b => "KeyK",
        0x4c => "KeyL",
        0x4d => "KeyM",
        0x4e => "KeyN",
        0x4f => "KeyO",
        0x50 => "KeyP",
        0x51 => "KeyQ",
        0x52 => "KeyR",
        0x53 => "KeyS",
        0x54 => "KeyT",
        0x55 => "KeyU",
        0x56 => "KeyV",
        0x57 => "KeyW",
        0x58 => "KeyX",
        0x59 => "KeyY",
        0x5a => "KeyZ",

        // Numpad digits/operators only fire without E0; E0+these VKeys
        // don't occur from the numpad (navigation cluster uses VK_PRIOR
        // etc, handled above), but guard anyway for safety.
        VK_NUMPAD0 => "Numpad0",
        VK_NUMPAD1 => "Numpad1",
        VK_NUMPAD2 => "Numpad2",
        VK_NUMPAD3 => "Numpad3",
        VK_NUMPAD4 => "Numpad4",
        VK_NUMPAD5 => "Numpad5",
        VK_NUMPAD6 => "Numpad6",
        VK_NUMPAD7 => "Numpad7",
        VK_NUMPAD8 => "Numpad8",
        VK_NUMPAD9 => "Numpad9",
        VK_MULTIPLY => "NumpadMultiply",
        VK_ADD => "NumpadAdd",
        VK_SUBTRACT => "NumpadSubtract",
        VK_DECIMAL => "NumpadDecimal",
        VK_DIVIDE => "NumpadDivide",

        VK_F1 => "F1",
        VK_F2 => "F2",
        VK_F3 => "F3",
        VK_F4 => "F4",
        VK_F5 => "F5",
        VK_F6 => "F6",
        VK_F7 => "F7",
        VK_F8 => "F8",
        VK_F9 => "F9",
        VK_F10 => "F10",
        VK_F11 => "F11",
        VK_F12 => "F12",

        VK_NUMLOCK => "NumLock",
        VK_SCROLL => "ScrollLock",
        VK_SNAPSHOT => "PrintScreen",

        // Modifier pairs: VK_SHIFT/CONTROL/MENU are the ambiguous
        // "either side" codes Windows sends for older apps; the extended
        // (0xA0-0xA5) VKeys disambiguate directly when present. Prefer the
        // extended VKey when Windows provides it (it usually does for Raw
        // Input), fall back to scancode-based E0 check for VK_SHIFT (Shift
        // has no E0 flag distinction the way Ctrl/Alt do - right shift is
        // identified by scancode 0x36 vs left's 0x2A).
        VK_LSHIFT => "ShiftLeft",
        VK_RSHIFT => "ShiftRight",
        VK_LCONTROL => "ControlLeft",
        VK_RCONTROL => "ControlRight",
        VK_LMENU => "AltLeft",
        VK_RMENU => "AltRight",
        VK_SHIFT => {
            if scancode == 0x36 {
                "ShiftRight"
            } else {
                "ShiftLeft"
            }
        }
        VK_CONTROL => {
            if is_e0 {
                "ControlRight"
            } else {
                "ControlLeft"
            }
        }
        VK_MENU => {
            if is_e0 {
                "AltRight"
            } else {
                "AltLeft"
            }
        }
        VK_LWIN => "MetaLeft",
        VK_RWIN => "MetaRight",
        VK_APPS => "ContextMenu",

        VK_OEM_MINUS => "Minus",
        VK_OEM_PLUS => "Equal",
        VK_OEM_COMMA => "Comma",
        VK_OEM_PERIOD => "Period",
        VK_OEM_1 => "Semicolon", // US layout ;:
        VK_OEM_2 => "Slash", // US layout /?
        VK_OEM_3 => "Backquote", // US layout `~
        VK_OEM_4 => "BracketLeft", // US layout [{
        VK_OEM_5 => "Backslash", // US layout \|
        VK_OEM_6 => "BracketRight", // US layout ]}
        VK_OEM_7 => "Quote", // US layout '"
        VK_OEM_102 => "IntlBackslash", // extra key on ISO keyboards

        _ => {
            return None;
        }
    };

    Some(code.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Replays a sequence of `(code, is_up)` transitions and returns what the
    /// sink would emit, as `(code, is_down)` pairs - the same order and
    /// pairing `handle_keyboard` produces.
    fn emitted(events: &[(&str, bool)]) -> Vec<(String, bool)> {
        let mut pressed = HashSet::new();
        let mut out = Vec::new();
        for (code, is_up) in events {
            let Some(transition) = classify_key_transition(&mut pressed, code, *is_up) else {
                continue;
            };
            if transition == KeyTransition::OrphanUp {
                out.push(((*code).to_string(), true));
            }
            out.push(((*code).to_string(), !*is_up));
        }
        out
    }

    #[test]
    fn orphan_up_synthesizes_a_down_so_hotkey_claimed_keys_make_sound() {
        // Another process holds a no-modifier RegisterHotKey on F1, so
        // Windows swallows the down and Raw Input only ever sees the up.
        // Without a synthesized down this emits nothing playable and the key
        // is silent - the reported bug.
        assert_eq!(
            emitted(&[("F1", true)]),
            vec![("F1".to_string(), true), ("F1".to_string(), false)],
            "a swallowed down must be reconstructed, down first, then the real up"
        );
    }

    #[test]
    fn normal_press_release_is_unchanged() {
        assert_eq!(
            emitted(&[("KeyA", false), ("KeyA", true)]),
            vec![("KeyA".to_string(), true), ("KeyA".to_string(), false)],
            "an ordinary key must emit exactly one down and one up"
        );
    }

    #[test]
    fn auto_repeat_downs_still_collapse_to_one_sound() {
        // Raw Input resends the down for a held key; only the first crosses.
        assert_eq!(
            emitted(&[("KeyA", false), ("KeyA", false), ("KeyA", false), ("KeyA", true)]),
            vec![("KeyA".to_string(), true), ("KeyA".to_string(), false)]
        );
    }

    #[test]
    fn a_claimed_key_held_down_yields_one_sound_per_cycle() {
        // Windows swallows every repeated down of a hotkey-claimed key and
        // delivers only the final up, so the whole hold collapses to a single
        // press-release pair. Documented trade-off, not a defect.
        assert_eq!(
            emitted(&[("F1", true), ("F1", true)]),
            vec![
                ("F1".to_string(), true),
                ("F1".to_string(), false),
                ("F1".to_string(), true),
                ("F1".to_string(), false),
            ],
            "each swallowed press-release cycle produces its own single sound"
        );
    }

    #[test]
    fn a_normal_key_never_produces_a_synthesized_down() {
        // The regression this guards: if a real down failed to register in
        // pressed_keys, its up would look like an orphan and every keystroke
        // would fire twice.
        let mut pressed = HashSet::new();
        assert_eq!(classify_key_transition(&mut pressed, "KeyA", false), Some(KeyTransition::Down));
        assert_eq!(
            classify_key_transition(&mut pressed, "KeyA", true),
            Some(KeyTransition::Up),
            "a down we recorded must classify its up as a plain Up"
        );
    }

    #[test]
    fn a_down_dropped_by_a_downstream_filter_leaves_no_orphan() {
        // Both the injected-input filter and the per-device
        // filter (input_worker_host.rs) sit downstream of this bookkeeping,
        // so a down they drop was still recorded here. Its up must therefore
        // be a plain Up - no synthesized down, which would otherwise let a
        // disabled keyboard or an IME correction burst make sound.
        let mut pressed = HashSet::new();

        // The down happens here and is recorded, whatever a later layer does
        // with the event.
        classify_key_transition(&mut pressed, "KeyD", false);

        assert_eq!(
            classify_key_transition(&mut pressed, "KeyD", true),
            Some(KeyTransition::Up),
            "a filtered source must stay silent - synthesizing here would \
             resurrect a down that a downstream filter deliberately dropped"
        );
    }

    #[test]
    fn separate_keys_track_independently() {
        // An orphan up for one key must not disturb another key's held state.
        let mut pressed = HashSet::new();
        classify_key_transition(&mut pressed, "KeyA", false);
        assert_eq!(
            classify_key_transition(&mut pressed, "F1", true),
            Some(KeyTransition::OrphanUp)
        );
        assert_eq!(
            classify_key_transition(&mut pressed, "KeyA", true),
            Some(KeyTransition::Up),
            "the still-held key must be unaffected by the other key's orphan up"
        );
    }

    #[test]
    fn key_up_sounds_still_receive_a_real_up_event() {
        // Soundpacks with distinct key-up sounds depend on the up arriving as
        // normal. The synthesized down is added before it, never instead of
        // it, for both the orphan and the ordinary path.
        for events in [vec![("F1", true)], vec![("F1", false), ("F1", true)]] {
            let out = emitted(&events);
            assert_eq!(
                out.last(),
                Some(&("F1".to_string(), false)),
                "the real up must always be the final emission"
            );
            assert_eq!(out.iter().filter(|(_, is_down)| !*is_down).count(), 1);
        }
    }

    /// One step of a replay that mixes the keyboard hook with Raw Input.
    enum Step {
        /// The hook saw a key-down.
        Hook(&'static str),
        /// The hook saw a key-up.
        HookUp(&'static str),
        /// Raw Input reported the key, `true` for an up.
        Raw(&'static str, bool),
        /// The timer ticked this many ms after the start of the replay.
        TickAt(u64),
    }

    /// Replays hook and Raw Input traffic through `HookKeys` and
    /// `classify_key_transition` the way `handle_hook_key`, `handle_keyboard`
    /// and the timer drive them, and returns what the sink would emit as
    /// `(code, is_down)`. Hook and Raw steps happen at the time of the last
    /// tick.
    fn replay(steps: &[Step]) -> Vec<(String, bool)> {
        let start = Instant::now();
        let mut now = start;
        let mut pressed = HashSet::new();
        let mut hook_keys = HookKeys::default();
        let mut out = Vec::new();
        for step in steps {
            match step {
                Step::Hook(code) => {
                    hook_keys.hook_down(code, false, now, &mut pressed);
                }
                Step::HookUp(code) => {
                    hook_keys.hook_up(code, false, now, &pressed);
                }
                Step::Raw(code, is_up) => {
                    if !hook_keys.raw_event(code, *is_up, now, &mut pressed) {
                        continue;
                    }
                    let Some(transition) = classify_key_transition(&mut pressed, code, *is_up) else {
                        continue;
                    };
                    if transition == KeyTransition::OrphanUp {
                        out.push(((*code).to_string(), true));
                    }
                    out.push(((*code).to_string(), !*is_up));
                }
                Step::TickAt(ms) => {
                    now = start + Duration::from_millis(*ms);
                    for event in hook_keys.take_expired(now) {
                        if apply_swallowed(&mut pressed, &mut hook_keys, &event, now) {
                            out.push((event.code, event.is_down));
                        }
                    }
                }
            }
        }
        out
    }

    fn pairs(list: &[(&str, bool)]) -> Vec<(String, bool)> {
        list.iter()
            .map(|(code, is_down)| ((*code).to_string(), *is_down))
            .collect()
    }

    #[test]
    fn alt_tab_plays_tab_when_pressed_not_when_released() {
        // Measured on Windows 11: the hook sees Tab go down, Raw Input only
        // ever sees Tab come up. The press must play once the grace period
        // ends, long before the user lets go of Tab.
        let out = replay(
            &[
                Step::Hook("AltLeft"),
                Step::Raw("AltLeft", false),
                Step::Hook("Tab"),
                Step::TickAt(10),
                Step::TickAt(30),
            ]
        );
        assert_eq!(out, pairs(&[("AltLeft", true), ("Tab", true)]));

        // Held for a while, then released: a plain up, no second down.
        let out = replay(
            &[
                Step::Hook("AltLeft"),
                Step::Raw("AltLeft", false),
                Step::Hook("Tab"),
                Step::TickAt(30),
                Step::Hook("Tab"), // auto-repeat while the switcher is open
                Step::TickAt(600),
                Step::HookUp("Tab"),
                Step::Raw("Tab", true),
                Step::HookUp("AltLeft"),
                Step::Raw("AltLeft", true),
                Step::TickAt(700),
            ]
        );
        assert_eq!(
            out,
            pairs(&[("AltLeft", true), ("Tab", true), ("Tab", false), ("AltLeft", false)])
        );
    }

    #[test]
    fn a_normal_press_seen_by_both_plays_once() {
        let out = replay(
            &[
                Step::Hook("KeyA"),
                Step::Raw("KeyA", false),
                Step::TickAt(30),
                Step::Hook("KeyA"), // auto-repeat
                Step::Raw("KeyA", false),
                Step::TickAt(60),
                Step::HookUp("KeyA"),
                Step::Raw("KeyA", true),
                Step::TickAt(90),
            ]
        );
        assert_eq!(out, pairs(&[("KeyA", true), ("KeyA", false)]));
    }

    #[test]
    fn raw_input_arriving_first_still_plays_once() {
        let out = replay(
            &[
                Step::Raw("KeyA", false),
                Step::Hook("KeyA"),
                Step::TickAt(30),
                Step::Raw("KeyA", true),
                Step::HookUp("KeyA"),
                Step::TickAt(60),
            ]
        );
        assert_eq!(out, pairs(&[("KeyA", true), ("KeyA", false)]));
    }

    #[test]
    fn a_late_raw_input_down_after_the_grace_period_is_not_a_second_press() {
        let out = replay(
            &[Step::Hook("KeyA"), Step::TickAt(30), Step::Raw("KeyA", false), Step::Raw("KeyA", true)]
        );
        assert_eq!(out, pairs(&[("KeyA", true), ("KeyA", false)]));
    }

    #[test]
    fn a_quick_tap_of_a_swallowed_key_plays_down_and_up_once() {
        // Up arrives inside the grace period: OrphanUp plays the pair and
        // the timer has nothing left to play.
        let out = replay(
            &[Step::Hook("F1"), Step::HookUp("F1"), Step::Raw("F1", true), Step::TickAt(30)]
        );
        assert_eq!(out, pairs(&[("F1", true), ("F1", false)]));
    }

    #[test]
    fn a_key_raw_input_never_sees_is_released_and_plays_again() {
        // Another program's hook eats both halves (a remapper, an input
        // method): Raw Input sees nothing. The release must play from the
        // hook too, or the next real press of the key stays silent.
        let out = replay(
            &[
                Step::Hook("CapsLock"),
                Step::TickAt(30),
                Step::HookUp("CapsLock"),
                Step::TickAt(60),
                Step::Hook("CapsLock"),
                Step::Raw("CapsLock", false),
                Step::HookUp("CapsLock"),
                Step::Raw("CapsLock", true),
                Step::TickAt(90),
            ]
        );
        assert_eq!(
            out,
            pairs(
                &[
                    ("CapsLock", true),
                    ("CapsLock", false),
                    ("CapsLock", true),
                    ("CapsLock", false),
                ]
            )
        );
    }

    #[test]
    fn a_release_nobody_saw_does_not_silence_the_next_press() {
        // Win+L: the release of L lands on the secure desktop, so neither
        // the hook nor Raw Input sees it. The next press after unlocking
        // must still play.
        let out = replay(
            &[
                Step::Hook("KeyL"),
                Step::Raw("KeyL", false),
                Step::TickAt(5000),
                Step::Hook("KeyL"),
                Step::Raw("KeyL", false),
                Step::HookUp("KeyL"),
                Step::Raw("KeyL", true),
                Step::TickAt(5030),
            ]
        );
        assert_eq!(out, pairs(&[("KeyL", true), ("KeyL", true), ("KeyL", false)]));

        // Same without the hook (it could not be installed): Raw Input alone
        // also lets the press through.
        let out = replay(&[Step::Raw("MetaLeft", false), Step::TickAt(5000), Step::Raw("MetaLeft", false)]);
        assert_eq!(out, pairs(&[("MetaLeft", true), ("MetaLeft", true)]));
    }

    #[test]
    fn a_held_key_that_keeps_repeating_is_never_taken_for_released() {
        let mut steps = vec![Step::Hook("KeyA"), Step::Raw("KeyA", false)];
        for ms in (300..=3000).step_by(300) {
            steps.push(Step::TickAt(ms));
            steps.push(Step::Hook("KeyA"));
            steps.push(Step::Raw("KeyA", false));
        }
        steps.push(Step::HookUp("KeyA"));
        steps.push(Step::Raw("KeyA", true));
        steps.push(Step::TickAt(3100));
        assert_eq!(replay(&steps), pairs(&[("KeyA", true), ("KeyA", false)]));
    }

    #[test]
    fn a_late_raw_input_release_after_the_hook_played_it_is_dropped() {
        let out = replay(
            &[
                Step::Hook("KeyX"),
                Step::TickAt(30),
                Step::HookUp("KeyX"),
                Step::TickAt(60),
                Step::Raw("KeyX", true),
            ]
        );
        assert_eq!(out, pairs(&[("KeyX", true), ("KeyX", false)]));
    }

    #[test]
    fn a_press_waits_for_the_full_grace_period() {
        let start = Instant::now();
        let mut hook_keys = HookKeys::default();
        assert!(hook_keys.hook_down("Tab", true, start, &mut HashSet::new()));
        assert!(hook_keys.take_expired(start + Duration::from_millis(19)).is_empty());
        let expired = hook_keys.take_expired(start + SWALLOWED_KEY_GRACE);
        assert_eq!(expired.len(), 1);
        assert!(expired[0].injected, "an injected press must stay marked injected for the device filter");
        assert!(hook_keys.is_empty());
    }

    #[test]
    fn hook_keys_map_to_the_same_codes_as_raw_input() {
        // The hook reports sided modifiers (VK_LMENU), Raw Input the generic
        // VK plus the E0 flag; both must land on one code or the pending
        // entry would never clear and the key would play twice.
        assert_eq!(map_vkey_to_code(VK_LMENU as u16, 0x38, false), map_vkey_to_code(VK_MENU as u16, 0x38, false));
        assert_eq!(map_vkey_to_code(VK_RMENU as u16, 0x38, true), map_vkey_to_code(VK_MENU as u16, 0x38, true));
        assert_eq!(
            map_vkey_to_code(VK_RCONTROL as u16, 0x1d, true),
            map_vkey_to_code(VK_CONTROL as u16, 0x1d, true)
        );
        assert_eq!(map_vkey_to_code(VK_RSHIFT as u16, 0x36, false), map_vkey_to_code(VK_SHIFT as u16, 0x36, false));
        assert_eq!(map_vkey_to_code(VK_TAB as u16, 0x0f, false).as_deref(), Some("Tab"));
    }

    /// `usButtonData` as Windows delivers it: a signed delta in an unsigned field.
    fn wheel_data(delta: i16) -> u16 {
        delta as u16
    }

    #[test]
    fn wheel_turned_away_from_the_user_plays_wheel_up() {
        let mut pressed = HashSet::new();
        assert_eq!(
            classify_mouse_packet(&mut pressed, RI_MOUSE_WHEEL, wheel_data(120)),
            vec![("MouseWheelUp", true)]
        );
    }

    #[test]
    fn wheel_turned_toward_the_user_plays_wheel_down() {
        // A negative delta arrives as a large unsigned value, so reading the
        // field without the signed cast would report every scroll as up.
        let mut pressed = HashSet::new();
        assert_eq!(
            classify_mouse_packet(&mut pressed, RI_MOUSE_WHEEL, wheel_data(-120)),
            vec![("MouseWheelDown", true)]
        );
    }

    #[test]
    fn smooth_wheel_steps_smaller_than_a_notch_still_count() {
        let mut pressed = HashSet::new();
        assert_eq!(classify_mouse_packet(&mut pressed, RI_MOUSE_WHEEL, wheel_data(8)), vec![("MouseWheelUp", true)]);
        assert_eq!(
            classify_mouse_packet(&mut pressed, RI_MOUSE_WHEEL, wheel_data(-8)),
            vec![("MouseWheelDown", true)]
        );
    }

    #[test]
    fn zero_wheel_delta_emits_nothing() {
        let mut pressed = HashSet::new();
        assert!(classify_mouse_packet(&mut pressed, RI_MOUSE_WHEEL, 0).is_empty());
    }

    #[test]
    fn button_data_is_ignored_without_the_wheel_flag() {
        // Horizontal tilt reuses usButtonData under its own flag, which is
        // never read, so a tilt must not play as a vertical scroll.
        let hwheel_flag = 0x0800;
        let mut pressed = HashSet::new();
        assert!(classify_mouse_packet(&mut pressed, hwheel_flag, wheel_data(120)).is_empty());
    }

    #[test]
    fn repeated_scrolls_are_never_treated_as_a_held_button() {
        // The wheel has no release. If a scroll were recorded as pressed, the
        // second one would be dropped as a repeat and stay silent for good.
        let mut pressed = HashSet::new();
        for _ in 0..3 {
            assert_eq!(
                classify_mouse_packet(&mut pressed, RI_MOUSE_WHEEL, wheel_data(120)),
                vec![("MouseWheelUp", true)]
            );
        }
        assert!(pressed.is_empty(), "a wheel step must not be recorded as a held button");
    }

    #[test]
    fn wheel_and_button_in_the_same_packet_both_emit() {
        let mut pressed = HashSet::new();
        assert_eq!(
            classify_mouse_packet(
                &mut pressed,
                RI_MOUSE_LEFT_BUTTON_DOWN | RI_MOUSE_WHEEL,
                wheel_data(-120)
            ),
            vec![("MouseLeft", true), ("MouseWheelDown", true)]
        );
        assert!(pressed.contains("MouseLeft"));
        assert_eq!(pressed.len(), 1, "only the real button is held");

        assert_eq!(
            classify_mouse_packet(
                &mut pressed,
                RI_MOUSE_LEFT_BUTTON_UP | RI_MOUSE_WHEEL,
                wheel_data(120)
            ),
            vec![("MouseLeft", false), ("MouseWheelUp", true)]
        );
        assert!(pressed.is_empty());
    }

    #[test]
    fn buttons_without_the_wheel_behave_as_before() {
        let mut pressed = HashSet::new();
        assert_eq!(
            classify_mouse_packet(&mut pressed, RI_MOUSE_RIGHT_BUTTON_DOWN, 0),
            vec![("MouseRight", true)]
        );
        // A repeated down for a held button is dropped.
        assert!(classify_mouse_packet(&mut pressed, RI_MOUSE_RIGHT_BUTTON_DOWN, 0).is_empty());
        assert_eq!(
            classify_mouse_packet(&mut pressed, RI_MOUSE_RIGHT_BUTTON_UP, 0),
            vec![("MouseRight", false)]
        );
    }
}

