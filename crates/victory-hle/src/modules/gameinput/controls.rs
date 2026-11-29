//! PC controls adapted from Marvisak/VIctory PR #1529 (GPL-3.0-or-later):
//! key/output layouts, read-time mouse rate, inverse stick curve, tap latches
//! and wheel press/release queue. FiveNine/victory-proton supplies the Linux
//! baseline mappings/capture policy; Vertex mouse.rs supplies radial selection
//! and menu stepping. See docs/input.md for provenance and deliberate changes.
#![cfg_attr(not(windows), allow(dead_code))]

use std::collections::{BTreeMap, VecDeque};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};

use serde::Deserialize;

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER,
    RIGHT_STICK, UP, VIEW, X, Y,
};

pub(super) const WHEEL_UP: u8 = 0x0E;
pub(super) const WHEEL_DOWN: u8 = 0x0F;
pub(super) const MOUSE_BUTTONS: [u8; 5] = [1, 2, 4, 5, 6];
const FULL_RATE: f64 = 2000.0;
const MIN_TAKE_US: u64 = 2_000;
const FIRST_TAKE_US: u64 = 16_667;
const MAX_TAKE_US: u64 = 1_000_000;
const WHEEL_QUEUE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Output {
    Button(u32),
    LeftTrigger,
    RightTrigger,
    Stick {
        right: bool,
        x: bool,
        positive: bool,
    },
    Walk,
    ToggleVehicle,
    CycleMode,
}

const fn stick(right: bool, x: bool, positive: bool) -> Output {
    Output::Stick { right, x, positive }
}

const OUTPUTS: &[(&str, Output)] = &[
    ("A", Output::Button(A)),
    ("B", Output::Button(B)),
    ("X", Output::Button(X)),
    ("Y", Output::Button(Y)),
    ("LB", Output::Button(LEFT_SHOULDER)),
    ("RB", Output::Button(RIGHT_SHOULDER)),
    ("LS", Output::Button(LEFT_STICK)),
    ("RS", Output::Button(RIGHT_STICK)),
    ("LT", Output::LeftTrigger),
    ("RT", Output::RightTrigger),
    ("Menu", Output::Button(MENU)),
    ("View", Output::Button(VIEW)),
    ("DpadUp", Output::Button(UP)),
    ("DpadDown", Output::Button(DOWN)),
    ("DpadLeft", Output::Button(LEFT)),
    ("DpadRight", Output::Button(RIGHT)),
    ("LeftUp", stick(false, false, true)),
    ("LeftDown", stick(false, false, false)),
    ("LeftLeft", stick(false, true, false)),
    ("LeftRight", stick(false, true, true)),
    ("RightUp", stick(true, false, true)),
    ("RightDown", stick(true, false, false)),
    ("RightLeft", stick(true, true, false)),
    ("RightRight", stick(true, true, true)),
    ("Walk", Output::Walk),
    ("ToggleVehicle", Output::ToggleVehicle),
    ("CycleMode", Output::CycleMode),
];

const KEYS: &[(&str, u8)] = &[
    ("MouseLeft", 1),
    ("MouseRight", 2),
    ("MouseMiddle", 4),
    ("Mouse4", 5),
    ("Mouse5", 6),
    ("WheelUp", WHEEL_UP),
    ("WheelDown", WHEEL_DOWN),
    ("Backspace", 8),
    ("Back", 8),
    ("Tab", 9),
    ("Enter", 0x0D),
    ("Pause", 0x13),
    ("CapsLock", 0x14),
    ("Esc", 0x1B),
    ("Space", 0x20),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("Left", 0x25),
    ("Up", 0x26),
    ("Right", 0x27),
    ("Down", 0x28),
    ("Insert", 0x2D),
    ("Delete", 0x2E),
    ("NumMultiply", 0x6A),
    ("NumAdd", 0x6B),
    ("NumSubtract", 0x6D),
    ("NumDecimal", 0x6E),
    ("NumDivide", 0x6F),
    ("Shift", 0xA0),
    ("LShift", 0xA0),
    ("RShift", 0xA1),
    ("Ctrl", 0xA2),
    ("LCtrl", 0xA2),
    ("RCtrl", 0xA3),
    ("Alt", 0xA4),
    ("LAlt", 0xA4),
    ("RAlt", 0xA5),
    ("Semicolon", 0xBA),
    ("Equals", 0xBB),
    ("Comma", 0xBC),
    ("Minus", 0xBD),
    ("Period", 0xBE),
    ("Slash", 0xBF),
    ("Grave", 0xC0),
    ("LBracket", 0xDB),
    ("Backslash", 0xDC),
    ("RBracket", 0xDD),
    ("Quote", 0xDE),
];

pub(super) fn key_code(name: &str) -> Option<u8> {
    let name = name.trim();
    if let [c] = name.as_bytes()
        && c.is_ascii_alphanumeric()
    {
        return Some(c.to_ascii_uppercase());
    }
    if let Some((_, vk)) = KEYS.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        return Some(*vk);
    }
    let numbered = |prefix: &str, first: u8, min: u8, max: u8| {
        let rest = name.get(prefix.len()..)?;
        if !name.get(..prefix.len())?.eq_ignore_ascii_case(prefix) {
            return None;
        }
        let n: u8 = rest.parse().ok()?;
        (min..=max).contains(&n).then(|| first + n)
    };
    numbered("Num", 0x60, 0, 9).or_else(|| numbered("F", 0x6F, 1, 24))
}

#[derive(Clone, Debug, Default)]
struct Layout(BTreeMap<u8, Vec<Output>>);

impl Layout {
    fn outputs(&self, vk: u8) -> &[Output] {
        self.0.get(&vk).map_or(&[], Vec::as_slice)
    }

    fn bind(&mut self, key: &str, names: &[&str]) -> Result<(), String> {
        let vk = key_code(key).ok_or_else(|| format!("unknown key `{key}`"))?;
        // F9 remains reserved for the existing record/replay bookmark facility.
        if vk == super::replay::F9_VK {
            return Err("F9 is reserved for recording bookmarks".into());
        }
        let outputs = names
            .iter()
            .filter(|n| !n.is_empty())
            .map(|name| {
                OUTPUTS
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name))
                    .map(|(_, out)| *out)
                    .ok_or_else(|| format!("unknown output `{name}` for `{key}`"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.0.insert(vk, outputs);
        Ok(())
    }

    fn of(table: &[(&str, &[&str])]) -> Self {
        let mut layout = Self::default();
        for (key, outs) in table {
            layout.bind(key, outs).expect("default bindings");
        }
        layout
    }
}

const COMMON: &[(&str, &[&str])] = &[
    ("F", &["Y"]),
    ("E", &["DpadRight"]),
    ("R", &["B"]),
    ("Q", &["RB"]),
    ("Tab", &["LB"]),
    ("Ctrl", &["LS"]),
    ("RCtrl", &["LS"]),
    ("C", &["LS"]),
    ("V", &["View"]),
    ("H", &["RS"]),
    ("MouseLeft", &["RT"]),
    ("MouseRight", &["LT"]),
    ("MouseMiddle", &["RS"]),
    ("Up", &["DpadUp"]),
    ("Down", &["DpadDown"]),
    ("Left", &["DpadLeft"]),
    ("Right", &["DpadRight"]),
    ("Enter", &["A"]),
    ("Backspace", &["B"]),
    ("Esc", &["Menu"]),
    ("P", &["Menu"]),
    ("F5", &["ToggleVehicle"]),
    ("F6", &["CycleMode"]),
    ("I", &["RightUp"]),
    ("K", &["RightDown"]),
    ("J", &["RightLeft"]),
    ("L", &["RightRight"]),
    ("WheelUp", &["DpadUp"]),
    ("WheelDown", &["DpadDown"]),
];
const ON_FOOT: &[(&str, &[&str])] = &[
    ("W", &["LeftUp"]),
    ("S", &["LeftDown"]),
    ("A", &["LeftLeft"]),
    ("D", &["LeftRight"]),
    ("Shift", &["A"]),
    ("RShift", &["A"]),
    ("Space", &["X"]),
    ("Alt", &["Walk"]),
];
const VEHICLE: &[(&str, &[&str])] = &[
    ("W", &["RT"]),
    ("S", &["LT"]),
    ("A", &["LeftLeft"]),
    ("D", &["LeftRight"]),
    ("Space", &["RB"]),
    ("E", &["LS"]),
    ("C", &["RS"]),
    ("Num8", &["LeftUp"]),
    ("Num2", &["LeftDown"]),
    ("Num4", &["LeftLeft"]),
    ("Num6", &["LeftRight"]),
    ("Num7", &["LB"]),
    ("Num9", &["RB"]),
];
const MENU_KEYS: &[(&str, &[&str])] = &[
    ("W", &["DpadUp"]),
    ("S", &["DpadDown"]),
    ("A", &["DpadLeft"]),
    ("D", &["DpadRight"]),
    ("MouseLeft", &["A"]),
    ("MouseRight", &["B"]),
    ("Q", &["LB"]),
    ("E", &["RB"]),
    ("Space", &["A"]),
];

#[derive(Clone, Debug)]
pub(super) struct Settings {
    pub enabled: bool,
    pub sensitivity: f32,
    pub y_scale: f32,
    pub invert_y: bool,
    pub capture: bool,
    pub carry: bool,
    pub deadzone: f32,
    pub curve: f32,
    pub walk_speed: f32,
    pub capture_key: u8,
    pub map_counts: f32,
    on_foot: Layout,
    vehicle: Layout,
    menu: Layout,
    map: Layout,
}

impl Default for Settings {
    fn default() -> Self {
        let layout = |extra: &[(&str, &[&str])]| {
            let mut l = Layout::of(COMMON);
            for (key, outs) in extra {
                l.bind(key, outs).expect("default layout");
            }
            l
        };
        let menu = layout(MENU_KEYS);
        let mut map = menu.clone();
        for (key, outs) in ON_FOOT.iter().take(4) {
            map.bind(key, outs).unwrap();
        }
        map.bind("WheelUp", &["RT"]).unwrap();
        map.bind("WheelDown", &["LT"]).unwrap();
        Self {
            enabled: true,
            sensitivity: 1.0,
            y_scale: 1.0,
            invert_y: false,
            capture: true,
            carry: false,
            deadzone: 0.13,
            curve: 1.0 / 0.62,
            walk_speed: 0.5,
            capture_key: 0x71,
            map_counts: 1600.0,
            on_foot: layout(ON_FOOT),
            vehicle: layout(VEHICLE),
            menu,
            map,
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Binding {
    One(String),
    Many(Vec<String>),
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct File {
    enabled: Option<bool>,
    mouse_sensitivity: Option<f32>,
    mouse_y_scale: Option<f32>,
    mouse_invert_y: Option<bool>,
    mouse_capture: Option<bool>,
    mouse_carry: Option<bool>,
    stick_deadzone: Option<f32>,
    stick_curve: Option<f32>,
    walk_speed: Option<f32>,
    capture_key: Option<String>,
    map_counts: Option<f32>,
    on_foot: BTreeMap<String, Binding>,
    vehicle: BTreeMap<String, Binding>,
    menu: BTreeMap<String, Binding>,
    map: BTreeMap<String, Binding>,
}

impl Settings {
    pub(super) fn parse(table: &toml::Table) -> Result<Self, String> {
        let file: File = toml::Value::Table(table.clone())
            .try_into()
            .map_err(|e| format!("[controls]: {e}"))?;
        let mut s = Self::default();
        let range = |name, v: Option<f32>, lo, hi, into: &mut f32| {
            if let Some(v) = v {
                if !(lo..=hi).contains(&v) {
                    return Err(format!("[controls] {name}: expected {lo}..={hi}, got {v}"));
                }
                *into = v;
            }
            Ok(())
        };
        range(
            "mouse_sensitivity",
            file.mouse_sensitivity,
            0.01,
            100.0,
            &mut s.sensitivity,
        )?;
        range(
            "mouse_y_scale",
            file.mouse_y_scale,
            0.01,
            100.0,
            &mut s.y_scale,
        )?;
        range(
            "stick_deadzone",
            file.stick_deadzone,
            0.0,
            0.9,
            &mut s.deadzone,
        )?;
        range("stick_curve", file.stick_curve, 0.2, 5.0, &mut s.curve)?;
        range("walk_speed", file.walk_speed, 0.05, 1.0, &mut s.walk_speed)?;
        range(
            "map_counts",
            file.map_counts,
            100.0,
            20000.0,
            &mut s.map_counts,
        )?;
        s.enabled = file.enabled.unwrap_or(s.enabled);
        s.invert_y = file.mouse_invert_y.unwrap_or(s.invert_y);
        s.capture = file.mouse_capture.unwrap_or(s.capture);
        s.carry = file.mouse_carry.unwrap_or(s.carry);
        if let Some(name) = file.capture_key {
            s.capture_key = key_code(&name)
                .filter(|k| *k >= 8 && *k != 0x78 && ![WHEEL_UP, WHEEL_DOWN].contains(k))
                .ok_or_else(|| format!("invalid capture_key `{name}` (F9 is reserved)"))?;
        }
        for (layout, binds, name) in [
            (&mut s.on_foot, file.on_foot, "on_foot"),
            (&mut s.vehicle, file.vehicle, "vehicle"),
            (&mut s.menu, file.menu, "menu"),
            (&mut s.map, file.map, "map"),
        ] {
            for (key, binding) in binds {
                let outs: Vec<&str> = match &binding {
                    Binding::One(o) => vec![o.as_str()],
                    Binding::Many(os) => os.iter().map(String::as_str).collect(),
                };
                layout
                    .bind(&key, &outs)
                    .map_err(|e| format!("[controls.{name}]: {e}"))?;
            }
        }
        Ok(s)
    }
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();

pub fn configure(table: &toml::Table) -> Result<(), String> {
    let s = Settings::parse(table)?;
    tracing::info!(
        enabled = s.enabled,
        sensitivity = s.sensitivity,
        invert_y = s.invert_y,
        deadzone = s.deadzone,
        curve = s.curve,
        "keyboard/mouse controls configured"
    );
    SETTINGS
        .set(s)
        .map_err(|_| "input already configured; restart to change controls".into())
}

pub(super) fn settings() -> Settings {
    SETTINGS.get_or_init(Settings::default).clone()
}

/// FiveNine/PR1529 capture policy, kept pure for focus-transition tests.
#[derive(Default)]
pub(super) struct Capture {
    focus: bool,
    toggle: bool,
    pause: bool,
    click: bool,
}
impl Capture {
    pub(super) fn update(
        &mut self,
        focus: bool,
        toggle: bool,
        pause: bool,
        click: bool,
        current: bool,
        auto: bool,
    ) -> bool {
        let next = if !focus || (pause && !self.pause) {
            false
        } else if toggle && !self.toggle {
            !current
        } else {
            current || (auto && !self.focus) || (click && !self.click)
        };
        self.focus = focus;
        self.toggle = toggle;
        self.pause = pause;
        self.click = click;
        next
    }
}

/// D1's edge capture: a held button crossing a focus/capture boundary is not
/// a shot. Also works for complete Raw Input taps between two host polls.
#[derive(Default)]
pub(super) struct MouseButtons {
    blocked: [bool; 5],
}
impl MouseButtons {
    pub(super) fn update(&mut self, held: [bool; 5], pressed: [bool; 5], start: bool) -> [bool; 5] {
        if start {
            self.blocked = held;
        }
        std::array::from_fn(|i| {
            self.blocked[i] &= held[i];
            !start && !self.blocked[i] && (held[i] || pressed[i])
        })
    }
}

/// Relative counts accumulated on the one Win32 Raw Input thread. The title
/// read, NOT the 125 Hz poll, drains movement.
#[derive(Default)]
pub(super) struct Counts {
    x: AtomicI64,
    y: AtomicI64,
    wheel: AtomicI32,
}
impl Counts {
    pub(super) fn add(&self, x: i64, y: i64) {
        self.x.fetch_add(x, Ordering::Relaxed);
        self.y.fetch_add(y, Ordering::Relaxed);
    }
    pub(super) fn add_wheel(&self, steps: i32) {
        self.wheel.fetch_add(steps, Ordering::Relaxed);
    }
    fn drain(&self) -> (i64, i64) {
        (
            self.x.swap(0, Ordering::Relaxed),
            self.y.swap(0, Ordering::Relaxed),
        )
    }
    pub(super) fn clear(&self) {
        self.drain();
        self.wheel.swap(0, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Look {
    pending: (f64, f64),
    last: Option<u64>,
    value: (f32, f32),
}
#[derive(Clone, Copy)]
struct Tuning {
    sensitivity: f32,
    y_scale: f32,
    invert_y: bool,
    deadzone: f32,
    curve: f32,
    carry: bool,
}
impl From<&Settings> for Tuning {
    fn from(s: &Settings) -> Self {
        Self {
            sensitivity: s.sensitivity,
            y_scale: s.y_scale,
            invert_y: s.invert_y,
            deadzone: s.deadzone,
            curve: s.curve,
            carry: s.carry,
        }
    }
}
impl Look {
    fn take(&mut self, now: u64, delta: (i64, i64), s: &Tuning) -> (f32, f32) {
        self.pending.0 += delta.0 as f64;
        self.pending.1 += delta.1 as f64;
        if self
            .last
            .is_some_and(|last| now.saturating_sub(last) < MIN_TAKE_US)
        {
            return self.value;
        }
        let dt = self.last.map_or(FIRST_TAKE_US, |last| {
            now.saturating_sub(last).min(MAX_TAKE_US)
        }) as f64
            / 1e6;
        self.last = Some(now);
        let full = FULL_RATE / f64::from(s.sensitivity);
        let mut x = self.pending.0 / dt / full;
        let mut y = -self.pending.1 * f64::from(s.y_scale) / dt / full;
        let mut len = x.hypot(y);
        let keep = if len > 1.0 && s.carry {
            1.0 - 1.0 / len
        } else {
            0.0
        };
        self.pending.0 *= keep;
        self.pending.1 *= keep;
        let remaining = self.pending.0.hypot(self.pending.1);
        if remaining > full * 0.1 {
            self.pending.0 *= full * 0.1 / remaining;
            self.pending.1 *= full * 0.1 / remaining;
        }
        if len > 1.0 {
            x /= len;
            y /= len;
            len = 1.0;
        }
        if len > 0.0 {
            let d = f64::from(s.deadzone);
            let shaped = d + (1.0 - d) * len.powf(1.0 / f64::from(s.curve));
            x *= shaped / len;
            y *= shaped / len;
        }
        if s.invert_y {
            y = -y;
        }
        self.value = (x as f32, y as f32);
        self.value
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Foot,
    Vehicle,
    Menu,
    Map,
}

#[derive(Clone, Copy, Default)]
struct Derived {
    pad: PadState,
    left_moved: bool,
    right_moved: bool,
}

/// State is private to the Source. Resulting pad readings (not raw mouse
/// events or bindings) go through the existing recording wrapper.
pub(super) struct Controls {
    pub s: Settings,
    mode: Mode,
    held: Vec<u8>,
    derived: Derived,
    latched: u32,
    triggers: (bool, bool),
    wheel: VecDeque<u8>,
    pulse: Option<u8>,
    gap: bool,
    look: Look,
    radial: (f32, f32),
    menu_delta: (i64, i64),
    menu_gap: bool,
    last_menu_motion: u64,
    left_pad: bool,
    right_pad: bool,
    last_sample: PadState,
}

impl Controls {
    pub(super) fn new(s: Settings) -> Self {
        Self {
            s,
            mode: Mode::Foot,
            held: Vec::new(),
            derived: Derived::default(),
            latched: 0,
            triggers: (false, false),
            wheel: VecDeque::new(),
            pulse: None,
            gap: false,
            look: Look::default(),
            radial: (0.0, 0.0),
            menu_delta: (0, 0),
            menu_gap: false,
            last_menu_motion: 0,
            left_pad: false,
            right_pad: false,
            last_sample: PadState::default(),
        }
    }

    fn layout(&self) -> &Layout {
        match self.mode {
            Mode::Foot => &self.s.on_foot,
            Mode::Vehicle => &self.s.vehicle,
            Mode::Menu => &self.s.menu,
            Mode::Map => &self.s.map,
        }
    }

    fn derive(&self, keys: impl Iterator<Item = u8>) -> Derived {
        let mut d = Derived::default();
        let mut walk = false;
        for vk in keys {
            for &out in self.layout().outputs(vk) {
                match out {
                    Output::Button(b) => d.pad.buttons |= b,
                    Output::LeftTrigger => d.pad.left_trigger = 1.0,
                    Output::RightTrigger => d.pad.right_trigger = 1.0,
                    Output::Walk => walk = true,
                    Output::Stick { right, x, positive } => {
                        let axis = match (right, x) {
                            (false, true) => &mut d.pad.left_x,
                            (false, false) => &mut d.pad.left_y,
                            (true, true) => &mut d.pad.right_x,
                            (true, false) => &mut d.pad.right_y,
                        };
                        *axis += if positive { 1.0 } else { -1.0 };
                        if right {
                            d.right_moved = true;
                        } else {
                            d.left_moved = true;
                        }
                    }
                    Output::ToggleVehicle | Output::CycleMode => {}
                }
            }
        }
        (d.pad.left_x, d.pad.left_y) = round(d.pad.left_x, d.pad.left_y);
        (d.pad.right_x, d.pad.right_y) = round(d.pad.right_x, d.pad.right_y);
        if walk {
            d.pad.left_x *= self.s.walk_speed;
            d.pad.left_y *= self.s.walk_speed;
        }
        d
    }

    pub(super) fn feed(&mut self, held: &[u8], counts: &Counts) {
        let mut mode = self.mode;
        for &vk in held.iter().filter(|vk| !self.held.contains(vk)) {
            for out in self.layout().outputs(vk) {
                match out {
                    Output::ToggleVehicle => {
                        mode = if mode == Mode::Vehicle {
                            Mode::Foot
                        } else {
                            Mode::Vehicle
                        }
                    }
                    Output::CycleMode => {
                        mode = match mode {
                            Mode::Foot => Mode::Vehicle,
                            Mode::Vehicle => Mode::Menu,
                            Mode::Menu => Mode::Map,
                            Mode::Map => Mode::Foot,
                        }
                    }
                    _ => {}
                }
            }
        }
        if mode != self.mode {
            self.reset(counts);
            self.mode = mode;
            tracing::info!(?mode, "keyboard/mouse context (manual)");
        }
        let steps = counts.wheel.swap(0, Ordering::Relaxed);
        for _ in 0..steps.unsigned_abs().min(WHEEL_QUEUE as u32) {
            if self.wheel.len() < WHEEL_QUEUE {
                self.wheel
                    .push_back(if steps > 0 { WHEEL_UP } else { WHEEL_DOWN });
            }
        }
        let before = self.derived.pad;
        self.held = held.to_vec();
        self.derived = self.derive(held.iter().copied());
        self.latched |= self.derived.pad.buttons & !before.buttons;
        self.triggers.0 |= self.derived.pad.left_trigger > before.left_trigger;
        self.triggers.1 |= self.derived.pad.right_trigger > before.right_trigger;
    }

    /// Focus/capture transitions cancel queued motion and taps, without
    /// changing a manually selected context.
    pub(super) fn reset(&mut self, counts: &Counts) {
        counts.clear();
        self.held.clear();
        self.derived = Derived::default();
        self.latched = 0;
        self.triggers = (false, false);
        self.wheel.clear();
        self.pulse = None;
        self.gap = false;
        self.look = Look::default();
        self.radial = (0.0, 0.0);
        self.menu_delta = (0, 0);
        self.menu_gap = false;
        self.left_pad = false;
        self.right_pad = false;
        self.last_sample = PadState::default();
    }

    fn kbm(&self) -> PadState {
        let mut p = self.derived.pad;
        p.buttons |= self.latched;
        if self.triggers.0 {
            p.left_trigger = 1.0;
        }
        if self.triggers.1 {
            p.right_trigger = 1.0;
        }
        if let Some(vk) = self.pulse {
            let wheel = self.derive(std::iter::once(vk)).pad;
            p.buttons |= wheel.buttons;
            p.left_trigger = p.left_trigger.max(wheel.left_trigger);
            p.right_trigger = p.right_trigger.max(wheel.right_trigger);
        }
        if self.mode == Mode::Map {
            (p.left_x, p.left_y) = unit(p.left_x + self.look.value.0, p.left_y + self.look.value.1);
        } else {
            (p.right_x, p.right_y) =
                unit(p.right_x + self.look.value.0, p.right_y + self.look.value.1);
        }
        p
    }

    pub(super) fn peek(&mut self, pad: Option<PadState>) -> PadState {
        let kbm = self.kbm();
        let Some(pad) = pad else {
            return kbm;
        };
        // Ignore resting stick drift for ownership, but preserve an active
        // physical stick's exact unmodified values and return-to-centre.
        if self.derived.left_moved || (self.mode == Mode::Map && self.look.value != (0.0, 0.0)) {
            self.left_pad = false;
        } else if pad.left_x.hypot(pad.left_y) > 0.2 {
            self.left_pad = true;
        }
        if self.derived.right_moved || (self.mode != Mode::Map && self.look.value != (0.0, 0.0)) {
            self.right_pad = false;
        } else if pad.right_x.hypot(pad.right_y) > 0.2 {
            self.right_pad = true;
        }
        PadState {
            buttons: pad.buttons | kbm.buttons,
            left_trigger: pad.left_trigger.max(kbm.left_trigger),
            right_trigger: pad.right_trigger.max(kbm.right_trigger),
            left_x: if self.left_pad {
                pad.left_x
            } else {
                kbm.left_x
            },
            left_y: if self.left_pad {
                pad.left_y
            } else {
                kbm.left_y
            },
            right_x: if self.right_pad {
                pad.right_x
            } else {
                kbm.right_x
            },
            right_y: if self.right_pad {
                pad.right_y
            } else {
                kbm.right_y
            },
        }
    }

    pub(super) fn take(&mut self, now: u64, pad: Option<PadState>, counts: &Counts) -> PadState {
        if self
            .look
            .last
            .is_some_and(|last| now.saturating_sub(last) < MIN_TAKE_US)
        {
            return self.last_sample;
        }
        self.pulse = if self.gap {
            None
        } else {
            self.wheel.pop_front()
        };
        self.gap = self.pulse.is_some();
        let delta = counts.drain();
        let wheel = self.derived.pad.buttons & LEFT_SHOULDER != 0
            && matches!(self.mode, Mode::Foot | Mode::Vehicle);
        if wheel {
            // Vertex WheelStick: retain direction until the radial closes.
            self.radial.0 += delta.0 as f32 * self.s.sensitivity / 95.0;
            self.radial.1 -= delta.1 as f32 * self.s.sensitivity / 95.0;
            self.radial = unit(self.radial.0, self.radial.1);
            self.look.value = if self.radial.0.hypot(self.radial.1) < 0.14 {
                (0.0, 0.0)
            } else {
                self.radial
            };
            self.look.pending = (0.0, 0.0);
            self.look.last = Some(now);
        } else if self.mode == Mode::Menu {
            self.look.last = Some(now);
            self.look.value = (0.0, 0.0);
            if now.saturating_sub(self.last_menu_motion) > 250_000 {
                self.menu_delta = (0, 0);
            }
            self.menu_delta.0 += delta.0;
            self.menu_delta.1 += delta.1;
            if delta != (0, 0) {
                self.last_menu_motion = now;
            }
            // Vertex MenuStepper with an explicit title-observed release gap.
            if !self.menu_gap {
                let (x, y) = self.menu_delta;
                let bit = if y.abs() >= 42 {
                    self.menu_delta.1 -= 42 * y.signum();
                    if y > 0 { DOWN } else { UP }
                } else if x.abs() >= 56 {
                    self.menu_delta.0 -= 56 * x.signum();
                    if x > 0 { RIGHT } else { LEFT }
                } else {
                    0
                };
                self.latched |= bit;
                self.menu_gap = bit != 0;
            } else {
                self.menu_gap = false;
            }
        } else {
            self.radial = (0.0, 0.0);
            if self.mode == Mode::Map {
                // Distance -> rate for the left-stick map cursor. Separate
                // tuning; never apply camera inversion to a UI pointer.
                let mut s = Tuning::from(&self.s);
                s.sensitivity *= (FULL_RATE as f32) / (self.s.map_counts * 0.6);
                s.invert_y = false;
                s.y_scale = 1.0;
                s.deadzone = 0.24;
                s.curve = 1.0;
                s.carry = true;
                self.look.take(now, delta, &s);
            } else {
                self.look.take(now, delta, &Tuning::from(&self.s));
            }
        }
        let result = self.peek(pad);
        self.last_sample = result;
        self.latched = 0;
        self.triggers = (false, false);
        result
    }
}

fn round(x: f32, y: f32) -> (f32, f32) {
    let (x, y) = (x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0));
    unit(x, y)
}

fn unit(x: f32, y: f32) -> (f32, f32) {
    let len = x.hypot(y).max(1.0);
    (x / len, y / len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(names: &[&str]) -> Vec<u8> {
        names.iter().map(|name| key_code(name).unwrap()).collect()
    }
    fn linear() -> Settings {
        Settings {
            deadzone: 0.0,
            curve: 1.0,
            ..Settings::default()
        }
    }
    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-5, "{a} != {b}");
    }

    #[test]
    fn config_defaults_overrides_unbinding_and_validation() {
        let example: toml::Table =
            toml::from_str(include_str!("../../../../../victory.example.toml")).unwrap();
        Settings::parse(example["controls"].as_table().unwrap()).unwrap();
        let table: toml::Table = toml::from_str(
            r#"
            mouse_sensitivity = 2.5
            mouse_invert_y = true
            stick_deadzone = 0.24
            capture_key = 'F3'
            [on_foot]
            R = ['X', 'RB']
            Q = ''
            [vehicle]
            Num8 = 'LeftDown'
        "#,
        )
        .unwrap();
        let s = Settings::parse(&table).unwrap();
        close(s.sensitivity, 2.5);
        assert!(s.invert_y);
        close(s.deadzone, 0.24);
        assert_eq!(s.capture_key, 0x72);
        let mut c = Controls::new(s);
        let counts = Counts::default();
        c.feed(&keys(&["R", "Q"]), &counts);
        assert_eq!(c.take(0, None, &counts).buttons, X | RIGHT_SHOULDER);
        for bad in [
            "mouse_sensitivty = 1.0",
            "mouse_sensitivity = nan",
            "stick_deadzone = 1.0",
            "stick_curve = 0.0",
            "capture_key = 'F9'",
            "[on_foot]\nBanana = 'A'",
            "[map]\nW = 'Nope'",
            "[menu]\nF9 = 'A'",
        ] {
            let table = toml::from_str(bad).unwrap();
            assert!(Settings::parse(&table).is_err(), "accepted {bad}");
        }
        assert_eq!(key_code("Shift"), key_code("LShift"));
        assert_eq!(key_code("Num8"), Some(0x68));
        assert_eq!(key_code("F24"), Some(0x87));
        assert_eq!(key_code("F25"), None);
    }

    #[test]
    fn pc_actions_and_round_wasd_without_a_physical_pad() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.feed(
            &keys(&[
                "W",
                "D",
                "Shift",
                "Space",
                "F",
                "E",
                "R",
                "Q",
                "Ctrl",
                "MouseLeft",
                "MouseRight",
            ]),
            &counts,
        );
        let p = c.take(0, None, &counts);
        assert_eq!(
            p.buttons,
            A | X | Y | RIGHT | B | RIGHT_SHOULDER | LEFT_STICK
        );
        close(p.left_x, std::f32::consts::FRAC_1_SQRT_2);
        close(p.left_y, p.left_x);
        close(p.left_trigger, 1.0);
        close(p.right_trigger, 1.0);
        c.feed(&keys(&["W", "S", "A", "D"]), &counts);
        let p = c.take(20_000, None, &counts);
        close(p.left_x, 0.0);
        close(p.left_y, 0.0);
        c.feed(&keys(&["W", "Alt"]), &counts);
        close(c.take(40_000, None, &counts).left_y, 0.5);
    }

    #[test]
    fn manual_ground_air_and_menu_contexts_do_not_guess_on_interaction() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.feed(&keys(&["F"]), &counts);
        assert_eq!(c.mode, Mode::Foot);
        c.feed(&keys(&["F5", "W", "Space", "Num8", "Num6"]), &counts);
        assert_eq!(c.mode, Mode::Vehicle);
        let p = c.take(0, None, &counts);
        close(p.right_trigger, 1.0);
        assert_eq!(p.buttons, RIGHT_SHOULDER);
        assert!(p.left_x > 0.0 && p.left_y > 0.0);
        c.feed(&[], &counts);
        c.feed(&keys(&["F6", "W", "MouseLeft"]), &counts);
        assert_eq!(c.mode, Mode::Menu);
        assert_eq!(c.take(20_000, None, &counts).buttons, UP | A);
        c.feed(&[], &counts);
        c.feed(&keys(&["F6"]), &counts);
        assert_eq!(c.mode, Mode::Map);
        c.feed(&[], &counts);
        c.feed(&keys(&["F6"]), &counts);
        assert_eq!(c.mode, Mode::Foot);
    }

    #[test]
    fn taps_between_frames_survive_once_and_same_frame_reads_agree() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.feed(&keys(&["Space", "MouseLeft"]), &counts);
        c.feed(&[], &counts);
        let p = c.take(0, None, &counts);
        assert_eq!(p.buttons, X);
        close(p.right_trigger, 1.0);
        assert_eq!(c.take(1_000, None, &counts), p);
        assert_eq!(c.take(20_000, None, &counts), PadState::default());
    }

    #[test]
    fn wheel_is_a_bounded_sequence_of_observed_presses_and_releases() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        counts.add_wheel(2);
        c.feed(&[], &counts);
        for (i, expected) in [UP, 0, UP, 0, 0].into_iter().enumerate() {
            assert_eq!(c.take(i as u64 * 20_000, None, &counts).buttons, expected);
        }
        counts.add_wheel(i32::MAX);
        c.feed(&[], &counts);
        assert_eq!(c.wheel.len(), WHEEL_QUEUE);
    }

    #[test]
    fn delta_rate_is_frame_independent_including_slow_frames() {
        for span in [8_000, 16_000, 32_000, 200_000, 800_000] {
            let counts = Counts::default();
            let mut c = Controls::new(linear());
            c.take(0, None, &counts);
            counts.add((span / 1000) as i64, 0); // 1000 counts/sec
            let p = c.take(span, None, &counts);
            close(p.right_x, 0.5);
            close(c.take(span * 2, None, &counts).right_x, 0.0);
        }
    }

    #[test]
    fn raw_counts_are_not_drained_by_polls_or_same_frame_reads() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.take(0, None, &counts);
        counts.add(8, 0);
        c.feed(&[], &counts);
        c.peek(None);
        c.take(1_000, None, &counts);
        close(c.take(8_000, None, &counts).right_x, 0.5);
    }

    #[test]
    fn inverse_deadzone_curve_inversion_saturation_and_carry() {
        let counts = Counts::default();
        let s = Settings {
            deadzone: 0.2,
            curve: 2.0,
            invert_y: true,
            ..linear()
        };
        let mut c = Controls::new(s);
        c.take(0, None, &counts);
        counts.add(0, 8);
        let p = c.take(16_000, None, &counts);
        close(p.right_y, 0.2 + 0.8 * 0.5);
        close(p.right_x, 0.0);
        counts.add(10000, 10000);
        let p = c.take(32_000, None, &counts);
        close(p.right_x.hypot(p.right_y), 1.0);
        close(c.take(48_000, None, &counts).right_x, 0.0); // no smoothing tail by default
        c.s.carry = true;
        counts.add(100, 0);
        c.take(64_000, None, &counts);
        assert!(c.take(80_000, None, &counts).right_x > 0.0);
    }

    #[test]
    fn radial_holds_direction_and_closes_without_camera_bleed() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.feed(&keys(&["Tab"]), &counts);
        counts.add(95, 0);
        close(c.take(0, None, &counts).right_x, 1.0);
        close(c.take(20_000, None, &counts).right_x, 1.0);
        c.feed(&[], &counts);
        close(c.take(40_000, None, &counts).right_x, 0.0);
        c.feed(&keys(&["Tab"]), &counts);
        close(c.take(60_000, None, &counts).right_x, 0.0);
        counts.add(190, 95);
        let p = c.take(80_000, None, &counts);
        close(p.right_y / p.right_x, -0.5); // saturation preserves selection angle
    }

    #[test]
    fn mouse_map_uses_left_stick_and_menu_emits_release_gaps() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.mode = Mode::Map;
        c.s.invert_y = true;
        c.take(0, None, &counts);
        counts.add(16, -16);
        let p = c.take(20_000, None, &counts);
        assert!(p.left_x > 0.0 && p.left_y > 0.0);
        close(p.right_x, 0.0);
        c.reset(&counts);
        c.mode = Mode::Menu;
        counts.add(0, 84);
        for (i, expected) in [DOWN, 0, DOWN, 0].into_iter().enumerate() {
            assert_eq!(c.take(i as u64 * 20_000, None, &counts).buttons, expected);
        }
    }

    #[test]
    fn focus_capture_reset_cancels_motion_taps_and_wheel_not_context() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.mode = Mode::Vehicle;
        c.feed(&keys(&["MouseLeft", "F"]), &counts);
        counts.add(100, 100);
        counts.add_wheel(2);
        c.reset(&counts);
        c.feed(&[], &counts);
        assert_eq!(c.mode, Mode::Vehicle);
        assert_eq!(c.take(0, None, &counts), PadState::default());
        // Capture release cancels old mouse input but the Esc/P edge from
        // that poll must still reach the title, even if already released.
        c.reset(&counts);
        c.feed(&keys(&["Esc"]), &counts);
        c.feed(&[], &counts);
        assert_eq!(c.take(20_000, None, &counts).buttons, MENU);
    }

    #[test]
    fn capture_focus_escape_toggle_and_recapture_click_never_shoot() {
        let mut capture = Capture::default();
        let mut buttons = MouseButtons::default();
        assert!(capture.update(true, false, false, false, false, true)); // initial focus
        assert!(!capture.update(false, false, false, false, true, true)); // alt-tab
        assert!(capture.update(true, false, false, false, false, true));
        assert!(!capture.update(true, false, true, false, true, true)); // escape
        assert!(!capture.update(true, false, false, false, false, true)); // stays free
        assert!(capture.update(true, false, false, true, false, true)); // click recaptures
        let held = [true, false, false, false, false];
        assert_eq!(buttons.update(held, held, true), [false; 5]);
        assert_eq!(buttons.update(held, [false; 5], false), [false; 5]);
        buttons.update([false; 5], [false; 5], false);
        assert_eq!(buttons.update([false; 5], held, false), held); // short raw tap
        assert!(!capture.update(true, true, false, false, true, true)); // F2 releases
        assert!(!capture.update(true, true, false, false, false, true)); // no repeat toggle
        capture.update(true, false, false, false, false, true);
        assert!(capture.update(true, true, false, false, false, true));
    }

    #[test]
    fn physical_pad_coexists_without_resting_drift_stealing_mouse() {
        let counts = Counts::default();
        let mut c = Controls::new(linear());
        c.take(0, None, &counts);
        counts.add(16, 0);
        let pad = PadState {
            buttons: Y,
            right_x: 0.05,
            left_trigger: 0.3,
            ..Default::default()
        };
        let p = c.take(16_000, Some(pad), &counts);
        close(p.right_x, 0.5);
        assert_eq!(p.buttons, Y);
        close(p.left_trigger, 0.3);
        let pad = PadState {
            right_x: -0.8,
            ..pad
        };
        close(c.take(32_000, Some(pad), &counts).right_x, -0.8);
        close(
            c.take(48_000, Some(PadState::default()), &counts).right_x,
            0.0,
        );
        c.feed(&keys(&["D"]), &counts);
        let p = c.take(
            64_000,
            Some(PadState {
                left_x: -0.9,
                ..pad
            }),
            &counts,
        );
        close(p.left_x, 1.0);
    }
}
