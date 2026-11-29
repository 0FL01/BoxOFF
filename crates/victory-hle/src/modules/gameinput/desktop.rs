//! Win32 host transport used under Windows/Wine/Proton. Adapted from the
//! Raw Input sink in VIctory PR #1529 and FiveNine/victory-proton's focus,
//! cursor confinement and capture-click suppression. No cursor warping,
//! evdev permissions, compositor API or second keyboard handler is needed.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

use super::controls::{Capture, Counts, MOUSE_BUTTONS, MouseButtons};
use super::lock;

static CAPTURED: AtomicBool = AtomicBool::new(false);

pub(super) fn captured() -> bool {
    CAPTURED.load(Ordering::Acquire)
}

pub(super) fn release() {
    if CAPTURED.swap(false, Ordering::AcqRel) {
        // SAFETY: release only a confinement owned by this input backend.
        unsafe {
            wm::ClipCursor(std::ptr::null());
        }
    }
}

fn foreground() -> Option<HWND> {
    let mut pid = 0;
    // SAFETY: plain queries; no foreground window yields pid zero.
    unsafe {
        let hwnd = wm::GetForegroundWindow();
        wm::GetWindowThreadProcessId(hwnd, &mut pid);
        (pid == GetCurrentProcessId()).then_some(hwnd)
    }
}

fn focused() -> bool {
    foreground().is_some()
}

#[derive(Default)]
struct Raw {
    /// Preserve down edges even if the corresponding up precedes a host poll.
    pressed: Vec<u8>,
    wheel_remainder: i32,
}

pub(super) struct Sample {
    pub held: Vec<u8>,
    pub reset: bool,
}

pub(super) struct Desktop {
    pub counts: Arc<Counts>,
    raw: Arc<Mutex<Raw>>,
    auto_capture: bool,
    capture_key: u8,
    capture: Capture,
    sampled: (bool, bool),
    buttons: MouseButtons,
}

impl Desktop {
    pub(super) fn new(auto_capture: bool, capture_key: u8) -> Self {
        let counts = Arc::new(Counts::default());
        let raw = Arc::new(Mutex::new(Raw::default()));
        start_raw(counts.clone(), raw.clone());
        Self {
            counts,
            raw,
            auto_capture,
            capture_key,
            capture: Capture::default(),
            sampled: (false, false),
            buttons: MouseButtons::default(),
        }
    }

    pub(super) fn focus_changed(&mut self) -> bool {
        let focus = focused();
        if !focus {
            release();
        }
        let current = (focus, captured());
        let changed = current != self.sampled;
        self.sampled = current;
        if changed {
            self.counts.clear();
            let mut raw = lock(&self.raw);
            raw.pressed.clear();
            raw.wheel_remainder = 0;
        }
        changed
    }

    pub(super) fn poll(&mut self, keys: &[u8]) -> Sample {
        let hwnd = foreground();
        let focus = hwnd.is_some();
        let focus_transition = focus != self.sampled.0;
        if let Some(hwnd) = hwnd {
            // Reuse the existing hook, including for GPU fallback windows;
            // do not add a second input window procedure.
            super::super::lifecycle::hook(hwnd);
        }
        let pressed = std::mem::take(&mut lock(&self.raw).pressed);
        let on = |vk| keys.contains(&vk) || pressed.contains(&vk);
        let toggle = on(self.capture_key);
        let pause = on(0x1B) || on(b'P');
        let mouse = MOUSE_BUTTONS.map(|vk| {
            // SAFETY: query the current host button state, not the unreliable
            // GetAsyncKeyState low "pressed since query" bit.
            focus && unsafe { GetAsyncKeyState(i32::from(vk)) } < 0
        });
        let wanted = self.capture.update(
            focus,
            toggle,
            pause,
            mouse[0] && in_client(),
            captured(),
            self.auto_capture,
        );
        if wanted {
            CAPTURED.store(true, Ordering::Release);
        } else {
            release();
        }
        if captured() && !confine() {
            tracing::warn!("mouse confinement unavailable; cursor released (try F2 to recapture)");
            release();
        }
        let capture_started = captured() && !self.sampled.1;
        let reset = self.focus_changed();
        let mut held = keys.to_vec();
        held.retain(|vk| *vk != self.capture_key && *vk != super::replay::F9_VK);
        // Releasing capture on Esc/P must not eat the same short key press
        // that pauses the title. Only a focus boundary invalidates key edges.
        if focus && !focus_transition {
            for &vk in &pressed {
                if vk != self.capture_key
                    && vk != super::replay::F9_VK
                    && !MOUSE_BUTTONS.contains(&vk)
                    && !held.contains(&vk)
                {
                    held.push(vk);
                }
            }
        }
        let pressed = MOUSE_BUTTONS.map(|vk| !reset && pressed.contains(&vk));
        let accepted = self.buttons.update(mouse, pressed, capture_started);
        if captured() {
            for (i, vk) in MOUSE_BUTTONS.iter().enumerate() {
                if accepted[i] && !held.contains(vk) {
                    held.push(*vk);
                }
            }
        }
        Sample { held, reset }
    }
}

fn client_rect() -> Option<RECT> {
    let mut rect = RECT::default();
    let hwnd = foreground()?;
    // SAFETY: focused foreground window belongs to this process; all out
    // parameters have their documented sizes. Never clip to a failed query.
    unsafe {
        if wm::GetClientRect(hwnd, &mut rect) == 0 {
            return None;
        }
        let mut a = POINT {
            x: rect.left,
            y: rect.top,
        };
        let mut b = POINT {
            x: rect.right,
            y: rect.bottom,
        };
        if ClientToScreen(hwnd, &mut a) == 0 || ClientToScreen(hwnd, &mut b) == 0 {
            return None;
        }
        (b.x > a.x && b.y > a.y).then_some(RECT {
            left: a.x,
            top: a.y,
            right: b.x,
            bottom: b.y,
        })
    }
}

fn in_client() -> bool {
    let Some(r) = client_rect() else {
        return false;
    };
    let mut p = POINT::default();
    // SAFETY: valid output pointer.
    unsafe {
        wm::GetCursorPos(&mut p) != 0
            && p.x >= r.left
            && p.x < r.right
            && p.y >= r.top
            && p.y < r.bottom
    }
}

fn confine() -> bool {
    let Some(rect) = client_rect() else {
        return false;
    };
    // SAFETY: validated non-empty client rectangle in screen coordinates.
    unsafe { wm::ClipCursor(&rect) != 0 }
}

fn start_raw(counts: Arc<Counts>, raw: Arc<Mutex<Raw>>) {
    let spawned = std::thread::Builder::new().name("victory-input".into()).spawn(move || {
        let class: Vec<u16> = "victory.raw-input\0".encode_utf16().collect();
        // SAFETY: class/window belong to this thread; DefWindowProc handles
        // WM_INPUT cleanup after our message-loop inspection.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = wm::WNDCLASSW {lpfnWndProc: Some(wm::DefWindowProcW), hInstance: instance,
                lpszClassName: class.as_ptr(), ..std::mem::zeroed()};
            wm::RegisterClassW(&wc);
            wm::CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0,
                wm::HWND_MESSAGE, std::ptr::null_mut(), instance, std::ptr::null())
        };
        let devices = [2, 6].map(|usage| RAWINPUTDEVICE {usUsagePage: 1, usUsage: usage,
            dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd});
        // SAFETY: two valid descriptors; no NOLEGACY flag, so the title's own
        // window/keyboard messages continue normally.
        if hwnd.is_null() || unsafe {RegisterRawInputDevices(devices.as_ptr(), 2, size_of::<RAWINPUTDEVICE>() as u32)} == 0 {
            tracing::error!("Raw Input registration failed: mouse look unavailable; keyboard polling remains active");
            return;
        }
        tracing::info!("relative Raw Input mouse and keyboard enabled");
        // SAFETY: standard message loop for this thread's message-only window.
        unsafe {
            let mut msg: wm::MSG = std::mem::zeroed();
            while wm::GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == wm::WM_INPUT {packet(msg.lParam as HRAWINPUT, &counts, &raw);}
                wm::DispatchMessageW(&msg);
            }
            wm::DestroyWindow(hwnd);
        }
    });
    if let Err(error) = spawned {
        tracing::error!(%error, "cannot start Raw Input thread");
    }
}

fn packet(handle: HRAWINPUT, counts: &Counts, shared: &Mutex<Raw>) {
    // SAFETY: zero is a valid initial buffer; GetRawInputData writes only up
    // to size. We accept keyboard/mouse packets, never variable-sized HID.
    let mut input: RAWINPUT = unsafe { std::mem::zeroed() };
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: handle comes from WM_INPUT and the buffer/header sizes match.
    let got = unsafe {
        GetRawInputData(
            handle,
            RID_INPUT,
            (&raw mut input).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if got == u32::MAX || got < size_of::<RAWINPUTHEADER>() as u32 {
        return;
    }
    let mut raw = lock(shared);
    if !focused() {
        raw.pressed.clear();
        raw.wheel_remainder = 0;
        return;
    }
    let mut press = |vk| {
        if !raw.pressed.contains(&vk) {
            raw.pressed.push(vk);
        }
    };
    if input.header.dwType == RIM_TYPEKEYBOARD {
        // SAFETY: the header identifies the union member.
        let key = unsafe { input.data.keyboard };
        if key.Flags & 1 == 0 && key.VKey < 0xFF {
            let vk = match key.VKey {
                0x10 => {
                    if key.MakeCode == 0x36 {
                        0xA1
                    } else {
                        0xA0
                    }
                }
                0x11 => {
                    if key.Flags & 2 != 0 {
                        0xA3
                    } else {
                        0xA2
                    }
                }
                0x12 => {
                    if key.Flags & 2 != 0 {
                        0xA5
                    } else {
                        0xA4
                    }
                }
                vk => vk as u8,
            };
            press(vk);
        }
    } else if input.header.dwType == RIM_TYPEMOUSE {
        if !captured() {
            raw.wheel_remainder = 0;
            return;
        }
        // SAFETY: the header identifies the mouse union member; its button
        // union consists of integer fields with identical initialization.
        let mouse = unsafe { input.data.mouse };
        if mouse.usFlags & 1 == 0 {
            // ignore absolute tablets/RDP, never turn them into huge relative deltas
            counts.add(i64::from(mouse.lLastX), i64::from(mouse.lLastY));
        }
        // SAFETY: integer view of the initialized button union.
        let buttons = unsafe { mouse.Anonymous.Anonymous };
        for (i, vk) in MOUSE_BUTTONS.into_iter().enumerate() {
            if buttons.usButtonFlags & (1 << (i * 2)) != 0 {
                press(vk);
            }
        }
        if buttons.usButtonFlags & 0x0400 != 0 {
            raw.wheel_remainder += i32::from(buttons.usButtonData as i16);
            let steps = raw.wheel_remainder / 120;
            raw.wheel_remainder -= steps * 120;
            counts.add_wheel(steps);
        }
    }
}
