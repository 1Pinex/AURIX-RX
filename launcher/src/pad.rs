//! A pad in the launcher (AURIX 0.4.32): Xbox pads by XInput, a DualShock 4 or a DualSense by its own HID reports, by cable
//! or Bluetooth. A thread of its own reads them while a window of the launcher's is in front, and only then: a pad's
//! handle is closed as soon as the game (or anything else) is, so nothing is kept from it. What was pressed waits for the
//! window's next frame ([`Pads::take`]), which is asked for; what it does there is `crate::ui`'s (`ui/pad_nav.rs`). In the
//! usual version the only thing told is the middle button pressed twice ([`Key::Home`]), which opens the version for a pad.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const UP: u16 = 1;
pub const DOWN: u16 = 2;
pub const LEFT: u16 = 4;
pub const RIGHT: u16 = 8;
pub const A: u16 = 0x10;
pub const B: u16 = 0x20;
pub const LB: u16 = 0x40;
pub const RB: u16 = 0x80;
pub const START: u16 = 0x100;
pub const VIEW: u16 = 0x200;
pub const X: u16 = 0x400;
pub const Y: u16 = 0x800;
pub const HOME: u16 = 0x1000;
pub const LT: u16 = 0x2000;
pub const RT: u16 = 0x4000;
const DIRECTIONS: u16 = UP | DOWN | LEFT | RIGHT;

/// Whose buttons are shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Make {
    Xbox,
    PlayStation,
}

/// Which pad it is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Model {
    /// One of Xbox's of which no more is known, or another maker's that answers as one.
    #[default]
    Xbox,
    Xbox360,
    XboxOne,
    XboxElite,
    XboxSeries,
    DualShock4,
    DualSense,
    DualSenseEdge,
}

impl Model {
    pub fn make(self) -> Make {
        if matches!(self, Model::DualShock4 | Model::DualSense | Model::DualSenseEdge) { Make::PlayStation } else { Make::Xbox }
    }

    pub fn name(self) -> &'static str {
        match self {
            Model::Xbox => "Xbox",
            Model::Xbox360 => "Xbox 360",
            Model::XboxOne => "Xbox One",
            Model::XboxElite => "Xbox Elite",
            Model::XboxSeries => "Xbox Series X|S",
            Model::DualShock4 => "DualShock 4",
            Model::DualSense => "DualSense",
            Model::DualSenseEdge => "DualSense Edge",
        }
    }

    /// The console it came with, where its name does not say it.
    pub fn console(self) -> Option<&'static str> {
        match self {
            Model::DualShock4 => Some("PS4"),
            Model::DualSense | Model::DualSenseEdge => Some("PS5"),
            _ => None,
        }
    }

    /// By the numbers its maker gave it (0x02ff is Windows' own for every pad of an Xbox One or later).
    fn xbox(vendor: u16, product: u16) -> Model {
        match (vendor, product) {
            (0x045e, 0x028e | 0x028f | 0x0291 | 0x02a0 | 0x02a1 | 0x0719) => Model::Xbox360,
            (0x045e, 0x02d1 | 0x02dd | 0x02e0 | 0x02ea | 0x02fd | 0x0b20) => Model::XboxOne,
            (0x045e, 0x02e3 | 0x0b00 | 0x0b05 | 0x0b22) => Model::XboxElite,
            (0x045e, 0x0b12 | 0x0b13) => Model::XboxSeries,
            _ => Model::Xbox,
        }
    }

    fn sony(product: u16) -> Option<Model> {
        match product {
            0x05c4 | 0x09cc => Some(Model::DualShock4),
            0x0ce6 => Some(Model::DualSense),
            0x0df2 => Some(Model::DualSenseEdge),
            _ => None,
        }
    }
}

/// What a press does, by its place on the pad.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Accept,
    Back,
    Prev,
    Next,
    Start,
    /// The upper one of the four: Y or the triangle.
    Full,
    /// The middle one (PS, Xbox) twice in a row; View, Share or Create twice is the same, as Windows may keep an Xbox pad's
    /// middle one for itself.
    Home,
}

const KEYS: [(u16, Key); 10] = [
    (UP, Key::Up),
    (DOWN, Key::Down),
    (LEFT, Key::Left),
    (RIGHT, Key::Right),
    (A, Key::Accept),
    (B, Key::Back),
    (LB, Key::Prev),
    (RB, Key::Next),
    (START, Key::Start),
    (Y, Key::Full),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Press(Key, Model),
    /// A pad was connected, or the last there was went.
    On(Model),
    Off,
    /// The middle button twice with another window in front, and this one came forward for it.
    Come(Model),
}

/// How full a pad's battery is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Charge {
    Percent(u8),
    /// All that Windows tells of an Xbox pad's: 0 empty, 1 low, 2 half, 3 full.
    Level(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Battery {
    pub charge: Charge,
    pub charging: bool,
}

impl Battery {
    /// Whether it is time to charge it.
    pub fn low(self) -> bool {
        self.phase() == Phase::Low
    }

    pub fn phase(self) -> Phase {
        match self.charge {
            _ if self.charging => Phase::Charging,
            Charge::Percent(90..) | Charge::Level(3..) => Phase::Full,
            Charge::Percent(50..) | Charge::Level(2) => Phase::Good,
            Charge::Percent(20..) => Phase::Half,
            _ => Phase::Low,
        }
    }

    /// How full, from 0 to 1.
    pub fn full(self) -> f32 {
        match self.charge {
            Charge::Percent(p) => f32::from(p) / 100.0,
            Charge::Level(l) => [0.06, 0.25, 0.6, 1.0][usize::from(l.min(3))],
        }
    }
}

/// How a battery is, each with a colour of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Charging,
    Full,
    Good,
    Half,
    Low,
}

/// The pad in use, for the window to show.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Shown {
    pub model: Model,
    /// None: by cable without a battery's word, or not told yet.
    pub battery: Option<Battery>,
    /// By cable or by Bluetooth, where it is known.
    pub cable: Option<bool>,
    /// What it holds now, and its sticks in eighths (left, then right; right and up positive).
    pub held: u16,
    pub sticks: [i8; 4],
}

/// A pad as it is held: its buttons, and its sticks from -1 to 1, up and right positive.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Held {
    buttons: u16,
    left: [f32; 2],
    right: [f32; 2],
    battery: Option<Battery>,
}

/// A Sony report's sticks, face and shoulders: `at` where the left stick is, `far` whether both triggers come before the
/// buttons (the DualSense's full report).
fn sony(report: &[u8], at: usize, far: bool) -> Option<Held> {
    let faces = at + if far { 7 } else { 4 };
    let (face, shoulder) = (*report.get(faces)?, *report.get(faces + 1)?);
    let axis = |n: usize| (f32::from(report[at + n]) - 127.5) / 127.5;
    // The cross: eight ways clockwise from up, 8 for none.
    let mut buttons = match face & 15 {
        0 => UP,
        1 => UP | RIGHT,
        2 => RIGHT,
        3 => DOWN | RIGHT,
        4 => DOWN,
        5 => DOWN | LEFT,
        6 => LEFT,
        7 => UP | LEFT,
        _ => 0,
    };
    let middle = report.get(faces + 2).copied().unwrap_or(0) & 1;
    let four = [(face & 0x10, X), (face & 0x20, A), (face & 0x40, B), (face & 0x80, Y)];
    let shoulders = [(shoulder & 1, LB), (shoulder & 2, RB), (shoulder & 4, LT), (shoulder & 8, RT)];
    for (on, bit) in four.into_iter().chain(shoulders).chain([(shoulder & 0x20, START), (shoulder & 0x10, VIEW), (middle, HOME)]) {
        if on != 0 {
            buttons |= bit;
        }
    }
    Some(Held { buttons, left: [axis(0), -axis(1)], right: [axis(2), -axis(3)], battery: None })
}

/// A battery's byte of theirs: tenths in its low half, of which each stands for the ten percent from it on.
fn tenths(byte: u8) -> Charge {
    Charge::Percent(((byte & 15) * 10 + 5).min(100))
}

/// A DualShock 4's: a bit says that the cable is in, with which 11 is full.
fn ds4_battery(byte: u8) -> Battery {
    Battery { charge: tenths(byte), charging: byte & 0x10 != 0 && byte & 15 < 11 }
}

/// A DualSense's: what it does is in the high half, 1 charging and 2 full (the others are faults and rest).
fn sense_battery(byte: u8) -> Battery {
    Battery { charge: if byte >> 4 == 2 { Charge::Percent(100) } else { tenths(byte) }, charging: byte >> 4 == 1 }
}

/// A DualShock 4's or (`sense`) a DualSense's input report, by cable or not: none if it is another report.
fn report(r: &[u8], sense: bool, cable: bool) -> Option<Held> {
    // Where the sticks are, whether the triggers come before the buttons, and where the battery is.
    let (at, far, battery) = match (*r.first()?, sense, cable) {
        (1, false, true) => (1, false, Some(30)),
        (1, true, true) => (1, true, Some(53)),
        // By Bluetooth both send this short one until the full one is asked for.
        (1, _, false) => (1, false, None),
        (0x11, false, false) => (3, false, Some(32)),
        (0x31, true, false) => (2, true, Some(54)),
        _ => return None,
    };
    let told = battery.and_then(|b| r.get(b)).map(|&b| if sense { sense_battery(b) } else { ds4_battery(b) });
    Some(Held { battery: told, ..sony(r, at, far)? })
}

/// XInput's buttons as ours.
fn xinput(buttons: u16) -> u16 {
    let four = [(0x1000, A), (0x2000, B), (0x4000, X), (0x8000, Y)];
    [(1, UP), (2, DOWN), (4, LEFT), (8, RIGHT), (0x100, LB), (0x200, RB), (0x10, START), (0x20, VIEW), (0x400, HOME)]
        .iter()
        .chain(&four)
        .filter(|(theirs, _)| buttons & theirs != 0)
        .fold(0, |all, (_, ours)| all | ours)
}

/// The left stick as one of the cross's ways; one held (`was`) stays until the stick is well back.
fn way([x, y]: [f32; 2], was: u16) -> u16 {
    let (far, bit) = if x.abs() > y.abs() { (x.abs(), if x > 0.0 { RIGHT } else { LEFT }) } else { (y.abs(), if y > 0.0 { UP } else { DOWN }) };
    if far > if was & bit != 0 { 0.4 } else { 0.6 } { bit } else { 0 }
}

/// How far a stick asks to scroll: nothing near its middle.
fn pushed(y: f32) -> f32 {
    if y.abs() < 0.22 { 0.0 } else { (y.abs() - 0.22) / 0.78 * y.signum() }
}

const REPEAT_AFTER: Duration = Duration::from_millis(380);
const REPEAT_EVERY: Duration = Duration::from_millis(95);

/// What is held, so that a press counts once and a way held repeats.
#[derive(Default)]
struct Hold {
    held: u16,
    /// What was held as the window came to the front is no press of the launcher's.
    known: bool,
    repeat: Option<(u16, Instant)>,
}

impl Hold {
    /// The presses of a look at the pads, `held` all they hold.
    fn look(&mut self, held: u16, now: Instant) -> u16 {
        let mut pressed = if self.known { held & !self.held } else { 0 };
        (self.held, self.known) = (held, true);
        let ways = pressed & DIRECTIONS;
        if ways != 0 {
            // One way at a time.
            let one = ways & ways.wrapping_neg();
            pressed = pressed & !DIRECTIONS | one;
            self.repeat = Some((one, now + REPEAT_AFTER));
        } else if let Some((one, at)) = self.repeat {
            if held & one == 0 {
                self.repeat = None;
            } else if now >= at {
                pressed |= one;
                self.repeat = Some((one, now + REPEAT_EVERY));
            }
        }
        pressed
    }
}

/// How soon the second press has to follow the first.
const TWICE: Duration = Duration::from_millis(500);

/// The middle button, or View, pressed twice in a row.
#[derive(Default)]
struct Twice(Option<(u16, Instant)>);

impl Twice {
    fn look(&mut self, pressed: u16, now: Instant) -> bool {
        if pressed == 0 {
            return false;
        }
        let one = if pressed & HOME != 0 { HOME } else { pressed & VIEW };
        let twice = one != 0 && self.0.is_some_and(|(was, at)| was == one && now.duration_since(at) <= TWICE);
        self.0 = (one != 0 && !twice).then_some((one, now));
        twice
    }
}

/// What the thread has for the window.
#[derive(Default)]
struct Waiting {
    events: Mutex<Vec<Event>>,
    shown: Mutex<Option<Shown>>,
    /// How far the right stick is pushed (an `f32`'s bits).
    scroll: AtomicU32,
    /// No pad is to be looked at.
    off: AtomicBool,
    /// Everything a pad does is told, not only the way into the version for it.
    all: AtomicBool,
}

/// The pads, as the window sees them.
#[derive(Default)]
pub struct Pads(Arc<Waiting>);

impl Pads {
    /// Starts to read them; `wake` asks for a frame of the window's.
    /// `event`: the name of what the game sets to call it.
    pub fn start(&self, event: String, wake: impl Fn() + Send + 'static) {
        let waiting = self.0.clone();
        // (No thread: no pad, and nothing else is lost.)
        let _ = std::thread::Builder::new().name("aurix pads".into()).spawn(move || run(&waiting, &event, &wake));
    }

    /// What happened since the last call.
    pub fn take(&self) -> Vec<Event> {
        std::mem::take(&mut *self.0.events.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// As if it had come from a pad.
    #[cfg(test)]
    pub fn put(&self, event: Event, shown: Option<Shown>) {
        self.0.events.lock().unwrap().push(event);
        self.show(shown);
    }

    #[cfg(test)]
    pub fn show(&self, shown: Option<Shown>) {
        *self.0.shown.lock().unwrap() = shown;
    }

    /// The pad in use, if there is one.
    pub fn shown(&self) -> Option<Shown> {
        *self.0.shown.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Whether pads are looked at, and whether for `all` they do.
    pub fn listen(&self, on: bool, all: bool) {
        self.0.off.store(!on, Ordering::Relaxed);
        self.0.all.store(all, Ordering::Relaxed);
    }

    /// How far the right stick is pushed now, up positive.
    pub fn scroll(&self) -> f32 {
        f32::from_bits(self.0.scroll.load(Ordering::Relaxed))
    }
}

/// A pad there is: XInput's slot, or a Sony pad's path.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Who {
    Slot(u32),
    Path(Arc<str>),
}

/// What to say of the pads there are now, `known` those there were: the one that came, or (none) that the last went.
fn news<'a>(known: &[Who], now: &'a [Who]) -> Option<Option<&'a Who>> {
    match now.iter().find(|w| !known.contains(w)) {
        Some(w) => Some(Some(w)),
        None if now.is_empty() && !known.is_empty() => Some(None),
        None => None,
    }
}

const SCAN_EVERY: Duration = Duration::from_millis(1500);
const BATTERY_EVERY: Duration = Duration::from_secs(10);

/// The game's window, while the version for a pad is over it (0: it is not).
static OVER: AtomicUsize = AtomicUsize::new(0);

/// The window in front is the game's: what is opened now is over it.
pub fn over_the_game() {
    if win::game_in_front() {
        OVER.store(win::front(), Ordering::Relaxed);
    }
}

pub fn is_over_the_game() -> bool {
    OVER.load(Ordering::Relaxed) != 0
}

/// It is over the game no more; `back`: the game's window to the front again.
pub fn leave_the_game(back: bool) {
    let window = OVER.swap(0, Ordering::Relaxed);
    win::settle();
    if back && window != 0 {
        win::to_front(window);
    }
}

fn run(waiting: &Waiting, event: &str, wake: &dyn Fn()) {
    let call = win::Call::new(event);
    let mut hold = Hold::default();
    let mut twice = Twice::default();
    let mut known: Vec<Who> = Vec::new();
    // The pad in use: the last to come or to be pressed.
    let mut used: Option<Who> = None;
    let mut slots: [Option<Model>; 4] = [None; 4];
    let mut cells: [Option<Battery>; 4] = [None; 4];
    let mut sony: Vec<win::Sony> = Vec::new();
    let mut scan_at = Instant::now();
    let mut raise_at = Instant::now();
    let mut cells_at = Instant::now();
    let mut way_was = 0;
    loop {
        let off = waiting.off.load(Ordering::Relaxed);
        // Over the game the taskbar stays behind it, as while it plays; with another program in front, nothing is held.
        match OVER.load(Ordering::Relaxed) {
            game if game != 0 && win::in_front() => {
                if raise_at.elapsed() >= Duration::from_millis(50) {
                    win::raise(game);
                    raise_at = Instant::now();
                }
            }
            _ => win::settle(),
        }
        if off && !known.is_empty() {
            (known, used, slots, cells) = (Vec::new(), None, [None; 4], [None; 4]);
            *waiting.shown.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        // Another window in front: only the middle button is looked for, which brings this one forward. The game in front:
        // nothing, the pad is all the game's.
        let behind = !off && !win::in_front();
        // The game calls: its middle button was pressed twice there.
        if call.wait(0) && !off {
            over_the_game();
            match OVER.load(Ordering::Relaxed) {
                0 => {}
                game => win::raise(game),
            }
            if win::come_forward() {
                let model = waiting.shown.lock().unwrap_or_else(|e| e.into_inner()).map_or_else(Model::default, |s| s.model);
                say(waiting, wake, Event::Come(model));
            }
            continue;
        }
        if off || behind && win::game_in_front() {
            sony.clear();
            (hold, twice) = Default::default();
            waiting.scroll.store(0, Ordering::Relaxed);
            scan_at = Instant::now();
            cells_at = scan_at;
            call.look(150);
            continue;
        }
        let all_told = !behind && waiting.all.load(Ordering::Relaxed);
        let now = Instant::now();
        let scan = now >= scan_at;
        let mut held: Vec<(Who, Held)> = Vec::new();
        // (An empty slot is slow to ask.)
        for (n, there) in slots.iter_mut().enumerate() {
            if there.is_some() || scan {
                let state = win::slot(n as u32);
                match (&state, &there) {
                    (Some(_), None) => (*there, cells_at) = (Some(win::slot_model(n as u32)), now),
                    (None, _) => *there = None,
                    _ => {}
                }
                held.extend(state.map(|s| (Who::Slot(n as u32), s)));
            }
        }
        if now >= cells_at {
            cells_at = now + BATTERY_EVERY;
            for (n, cell) in cells.iter_mut().enumerate() {
                *cell = if slots[n].is_some() { win::slot_battery(n as u32) } else { None };
            }
        }
        sony.retain_mut(|p| p.read());
        if scan {
            scan_at = now + SCAN_EVERY;
            for path in win::sony_paths() {
                if !sony.iter().any(|p| *p.path == *path) {
                    sony.extend(win::Sony::open(path.into()));
                }
            }
        }
        let model = |who: &Who| match who {
            Who::Slot(n) => slots[*n as usize].unwrap_or_default(),
            Who::Path(p) => sony.iter().find(|s| s.path == *p).map_or(Model::DualShock4, |s| s.model),
        };
        if scan {
            let there: Vec<Who> =
                (0..4).filter(|&n| slots[n as usize].is_some()).map(Who::Slot).chain(sony.iter().map(|p| Who::Path(p.path.clone()))).collect();
            if let Some(what) = news(&known, &there) {
                used = what.cloned();
                if all_told {
                    say(waiting, wake, what.map_or(Event::Off, |w| Event::On(model(w))));
                }
            }
            known = there;
        }
        held.extend(sony.iter().map(|p| (Who::Path(p.path.clone()), p.held)));
        for (_, h) in &mut held {
            h.buttons |= way(h.left, way_was);
        }
        let all = held.iter().fold(0, |all, (_, h)| all | h.buttons);
        way_was = all & DIRECTIONS;
        let pressed = hold.look(all, now);
        // Who pressed it. (A Sony pad that another program shows as an Xbox one, too, is the Sony one: the later.)
        let by = |bits: u16| held.iter().rev().find(|(_, h)| h.buttons & bits != 0).map(|(who, _)| who.clone());
        // (View twice is something in other windows: a browser's, another game's.)
        let asked = if behind { pressed & !VIEW } else { pressed };
        if twice.look(asked, now) && let Some(who) = by(HOME | VIEW) {
            if !behind {
                say(waiting, wake, Event::Press(Key::Home, model(&who)));
            } else if win::come_forward() {
                say(waiting, wake, Event::Come(model(&who)));
            }
            used = Some(who);
        }
        for (bit, key) in KEYS.iter().filter(|(bit, _)| all_told && pressed & bit != 0) {
            if let Some(who) = by(*bit) {
                say(waiting, wake, Event::Press(*key, model(&who)));
                used = Some(who);
            }
        }
        let shown = known.iter().find(|w| used.as_ref() == Some(w)).or(known.last()).map(|w| {
            let own = held.iter().find(|(who, _)| who == w).map(|(_, h)| *h).unwrap_or_default();
            let eighths = |v: f32| (v * 8.0).round() as i8;
            Shown {
                model: model(w),
                battery: if let Who::Slot(n) = w { cells[*n as usize] } else { own.battery },
                cable: if let Who::Path(p) = w { sony.iter().find(|s| s.path == *p).map(|s| s.cable) } else { None },
                held: own.buttons,
                sticks: [eighths(own.left[0]), eighths(own.left[1]), eighths(own.right[0]), eighths(own.right[1])],
            }
        });
        let was = std::mem::replace(&mut *waiting.shown.lock().unwrap_or_else(|e| e.into_inner()), shown);
        // (That there is one now, or none any more, is the usual version's to know, too.)
        if was != shown && (all_told || was.is_some() != shown.is_some()) {
            wake();
        }
        let scroll = held.iter().map(|(_, h)| pushed(h.right[1])).find(|y| *y != 0.0).filter(|_| all_told).unwrap_or(0.0);
        if scroll != 0.0 || waiting.scroll.load(Ordering::Relaxed) != 0 {
            waiting.scroll.store(scroll.to_bits(), Ordering::Relaxed);
            wake();
        }
        std::thread::sleep(Duration::from_millis(if held.is_empty() { 120 } else if behind { 16 } else { 8 }));
    }
}

fn say(waiting: &Waiting, wake: &dyn Fn(), event: Event) {
    let mut events = waiting.events.lock().unwrap_or_else(|e| e.into_inner());
    if events.len() < 64 {
        events.push(event);
    }
    drop(events);
    wake();
}

/// What Windows is asked.
mod win {
    use super::{Battery, Charge, Held, LT, Model, RT, report, xinput};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, OnceLock};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW, CR_SUCCESS,
    };
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid, HidD_GetPreparsedData, HidP_GetCaps,
    };
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, GENERIC_READ, GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE, RECT};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile};
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows_sys::Win32::System::Threading::{AttachThreadInput, CreateEventW, GetCurrentProcessId, GetCurrentThreadId, SetEvent, WaitForSingleObject};
    use windows_sys::Win32::UI::Input::XboxController::{
        BATTERY_DEVTYPE_GAMEPAD, BATTERY_TYPE_ALKALINE, BATTERY_TYPE_NIMH, XINPUT_BATTERY_INFORMATION, XINPUT_STATE, XInputGetBatteryInformation, XInputGetState,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, SendInput, VK_MENU};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowExW, GW_HWNDNEXT, GetForegroundWindow, GetTopWindow, GetWindow, GetWindowRect, GetWindowThreadProcessId, HWND_NOTOPMOST, HWND_TOPMOST, IsIconic, SW_RESTORE,
        SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SetForegroundWindow, SetWindowPos, ShowWindowAsync,
    };

    const SONY: u16 = 0x054c;
    /// The DualShock 4 (both), the DualSense and the DualSense Edge.
    const PADS: [u16; 4] = [0x05c4, 0x09cc, 0x0ce6, 0x0df2];
    /// The length of both pads' reports by cable; by Bluetooth they are longer.
    const CABLE: u16 = 64;

    /// Whether the window in front is this process's.
    pub fn in_front() -> bool {
        let mut process = 0;
        // SAFETY: the window may be none, for which the process stays 0.
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), &mut process);
            process == GetCurrentProcessId()
        }
    }

    /// What the game sets to call the launcher.
    pub struct Call(HANDLE);

    impl Call {
        pub fn new(name: &str) -> Call {
            // SAFETY: a terminated name; an event that resets itself, kept as long as the process.
            Call(unsafe { CreateEventW(std::ptr::null(), 0, 0, crate::paths::wide(name).as_ptr()) })
        }

        /// Whether it was set, taking it.
        pub fn wait(&self, ms: u32) -> bool {
            // SAFETY: the event is ours.
            !self.0.is_null() && unsafe { WaitForSingleObject(self.0, ms) } == 0
        }

        /// Waits up to `ms` for it and leaves it set.
        pub fn look(&self, ms: u32) {
            if self.0.is_null() {
                std::thread::sleep(std::time::Duration::from_millis(ms.into()));
            } else if self.wait(ms) {
                // SAFETY: as above.
                unsafe { SetEvent(self.0) };
            }
        }
    }

    /// The window in front.
    pub fn front() -> usize {
        // SAFETY: a plain query.
        unsafe { GetForegroundWindow() as usize }
    }

    /// `window` to the front, asked by who has it.
    pub fn to_front(window: usize) {
        // SAFETY: a window that may be gone, which Windows refuses.
        unsafe { SetForegroundWindow(window as _) };
    }

    /// Whether the window in front is the game's.
    pub fn game_in_front() -> bool {
        // The last process asked about, and whether it is the game: its name is read once.
        static LAST: Mutex<(u32, bool)> = Mutex::new((0, false));
        let mut process = 0;
        // SAFETY: as above.
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if last.0 != process {
            let game = crate::single::program_of(process).is_some_and(|p| p.file_name().is_some_and(|n| crate::paths::is_game_name(&n.to_string_lossy())));
            *last = (process, game);
        }
        last.1
    }

    /// The launcher's window; null: there is none.
    fn own() -> HWND {
        let title = crate::paths::wide(crate::TITLE);
        let mut w = std::ptr::null_mut();
        loop {
            let mut process = 0;
            // SAFETY: a terminated title; windows with it, one after the other, until this process's.
            unsafe {
                w = FindWindowExW(std::ptr::null_mut(), w, std::ptr::null(), title.as_ptr());
                GetWindowThreadProcessId(w, &mut process);
                if w.is_null() || process == GetCurrentProcessId() {
                    return w;
                }
            }
        }
    }

    /// The game's window, while it is held above the taskbar (0: it is not).
    static RAISED: AtomicUsize = AtomicUsize::new(0);

    /// Holds the game's window above the taskbar and the launcher's above both. The taskbar is behind a window that covers
    /// the monitor only while that window is in front: with the launcher in front it came up. A game in a window of its own
    /// is left as it is.
    pub fn raise(game: usize) {
        hold(own(), game as HWND);
    }

    pub(super) fn hold(top: HWND, game: HWND) {
        if top.is_null() || !covers(game) {
            return;
        }
        // Each window is moved by its own thread, whichever is first: with both asked for at once the game's could end
        // above the launcher's, again and again. So the game's only while a taskbar is above it, and the launcher's
        // once it is there.
        for _ in 0..25 {
            let (above_top, above_bar) = order(top, game);
            if above_bar && !above_top {
                return;
            }
            RAISED.store(game as usize, Ordering::Relaxed);
            if above_bar { place(top, HWND_TOPMOST) } else { place(game, HWND_TOPMOST) }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    /// Both windows as they were.
    pub fn settle() {
        if RAISED.load(Ordering::Relaxed) != 0 {
            settle_from(own());
        }
    }

    pub(super) fn settle_from(top: HWND) {
        let game = RAISED.swap(0, Ordering::Relaxed);
        if game != 0 {
            place(game as HWND, HWND_NOTOPMOST);
            if !top.is_null() {
                place(top, HWND_NOTOPMOST);
            }
        }
    }

    fn place(window: HWND, after: HWND) {
        // SAFETY: a window that may be gone, which Windows refuses; its own thread is not waited for.
        unsafe { SetWindowPos(window, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS) };
    }

    /// Whether `window` covers its monitor.
    fn covers(window: HWND) -> bool {
        let mut r = RECT::default();
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: both are ours to be written.
        unsafe {
            if IsIconic(window) != 0 || GetWindowRect(window, &mut r) == 0 || GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut m) == 0 {
                return false;
            }
        }
        let m = m.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }

    /// Whether `game` is above `top`, and above every taskbar.
    pub(super) fn order(top: HWND, game: HWND) -> (bool, bool) {
        let first = |class: &str| {
            let class = crate::paths::wide(class);
            // SAFETY: a terminated name.
            unsafe { FindWindowExW(std::ptr::null_mut(), std::ptr::null_mut(), class.as_ptr(), std::ptr::null()) }
        };
        let bars = [first("Shell_TrayWnd"), first("Shell_SecondaryTrayWnd")];
        let mut top_seen = false;
        // SAFETY: plain queries.
        let mut w = unsafe { GetTopWindow(std::ptr::null_mut()) };
        for _ in 0..2000 {
            if w.is_null() || bars.contains(&w) {
                break;
            }
            if w == game {
                return (!top_seen, true);
            }
            top_seen |= w == top;
            // SAFETY: as above.
            w = unsafe { GetWindow(w, GW_HWNDNEXT) };
        }
        (false, false)
    }

    /// Brings the launcher's window to the front, back from the taskbar where it was there. False: Windows did not let it.
    pub fn come_forward() -> bool {
        let w = own();
        if w.is_null() {
            return false;
        }
        // SAFETY: this process's window; it may be gone, which Windows refuses.
        unsafe {
            if IsIconic(w) != 0 {
                ShowWindowAsync(w, SW_RESTORE);
            }
            for n in 0..30 {
                if IsIconic(w) == 0 && n % 5 == 0 {
                    SetForegroundWindow(w);
                    if !in_front() {
                        // Windows gives the front to who was last typed at, and a pad types nothing: Alt, pressed and let
                        // go, frees it.
                        let key = |flags| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_MENU, wScan: 0, dwFlags: KEYEVENTF_EXTENDEDKEY | flags, time: 0, dwExtraInfo: 0 } } };
                        let keys = [key(0), key(KEYEVENTF_KEYUP)];
                        SendInput(2, keys.as_ptr(), size_of::<INPUT>() as i32);
                        SetForegroundWindow(w);
                    }
                    if !in_front() {
                        // Or as one with who has it, for a moment.
                        let (me, other) = (GetCurrentThreadId(), GetWindowThreadProcessId(GetForegroundWindow(), std::ptr::null_mut()));
                        if other != 0 && AttachThreadInput(me, other, 1) != 0 {
                            SetForegroundWindow(w);
                            AttachThreadInput(me, other, 0);
                        }
                    }
                }
                if in_front() {
                    return true;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            false
        }
    }

    /// XInput's state with four bytes more, as its unnamed function writes it.
    #[repr(C)]
    #[derive(Default)]
    struct State {
        state: XINPUT_STATE,
        more: u32,
    }

    /// The function `number` of XInput's that has no name. (100: a state with the middle button in it; 108: the pad's maker.)
    fn unnamed(number: usize) -> Option<usize> {
        // SAFETY: Windows' own library, never freed; a number in the name's place asks by number.
        unsafe {
            let xinput = LoadLibraryExW(windows_sys::w!("xinput1_4.dll"), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if xinput.is_null() { None } else { GetProcAddress(xinput, number as *const u8).map(|f| f as usize) }
        }
    }

    /// XInput's pad `n`, if there is one.
    pub fn slot(n: u32) -> Option<Held> {
        static WHOLE: OnceLock<Option<usize>> = OnceLock::new();
        let mut state = State::default();
        // SAFETY: a state of ours to fill, of the size each of the two writes.
        let failed = unsafe {
            match *WHOLE.get_or_init(|| unnamed(100)) {
                Some(f) => std::mem::transmute::<usize, unsafe extern "system" fn(u32, *mut State) -> u32>(f)(n, &mut state),
                None => XInputGetState(n, &mut state.state),
            }
        };
        if failed != 0 {
            return None;
        }
        let g = state.state.Gamepad;
        let axis = |v: i16| (f32::from(v) / 32767.0).max(-1.0);
        let triggers = [(g.bLeftTrigger, LT), (g.bRightTrigger, RT)].iter().filter(|(far, _)| *far > 60).fold(0, |all, (_, bit)| all | bit);
        let buttons = xinput(g.wButtons) | triggers;
        Some(Held { buttons, left: [axis(g.sThumbLX), axis(g.sThumbLY)], right: [axis(g.sThumbRX), axis(g.sThumbRY)], battery: None })
    }

    /// Which pad XInput's `n` is.
    pub fn slot_model(n: u32) -> Model {
        // What it can do (20 bytes), its maker's number, its own, and what is not needed.
        let mut told = [0u16; 32];
        let Some(f) = unnamed(108) else { return Model::Xbox };
        // SAFETY: more room than the 32 bytes it writes.
        let failed = unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(u32, u32, u32, *mut u16) -> u32>(f)(1, n, 0, told.as_mut_ptr()) };
        if failed == 0 { Model::xbox(told[10], told[11]) } else { Model::Xbox }
    }

    /// The battery of XInput's pad `n`: none by cable, or where its kind is not known.
    pub fn slot_battery(n: u32) -> Option<Battery> {
        let mut told = XINPUT_BATTERY_INFORMATION::default();
        // SAFETY: an answer of ours to fill.
        let asked = unsafe { XInputGetBatteryInformation(n, BATTERY_DEVTYPE_GAMEPAD, &mut told) } == 0;
        (asked && matches!(told.BatteryType, BATTERY_TYPE_ALKALINE | BATTERY_TYPE_NIMH)).then_some(Battery { charge: Charge::Level(told.BatteryLevel), charging: false })
    }

    /// The paths of the HID devices whose name says Sony and one of the pads.
    pub fn sony_paths() -> Vec<String> {
        // SAFETY: the list's length is asked first, and it is filled no further.
        let list = unsafe {
            let mut guid = std::mem::zeroed();
            HidD_GetHidGuid(&mut guid);
            let mut length = 0;
            if CM_Get_Device_Interface_List_SizeW(&mut length, &guid, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS || length < 2 {
                return Vec::new();
            }
            let mut list = vec![0u16; length as usize];
            // (A device that came in between: the next look has it.)
            if CM_Get_Device_Interface_ListW(&guid, std::ptr::null(), list.as_mut_ptr(), length, CM_GET_DEVICE_INTERFACE_LIST_PRESENT) != CR_SUCCESS {
                return Vec::new();
            }
            list
        };
        list.split(|&c| c == 0).filter(|p| !p.is_empty()).map(String::from_utf16_lossy).filter(|p| named(p)).collect()
    }

    /// Whether a device's path names one of the pads (by cable `vid_054c&pid_09cc`, by Bluetooth `vid&0002054c_pid&09cc`).
    pub(super) fn named(path: &str) -> bool {
        let path = path.to_ascii_lowercase();
        path.contains("054c") && PADS.iter().any(|id| path.contains(&format!("pid_{id:04x}")) || path.contains(&format!("pid&{id:04x}")))
    }

    /// A Sony pad, its next report always asked for.
    pub struct Sony {
        pub path: Arc<str>,
        pub held: Held,
        file: HANDLE,
        /// Windows writes to both while a report is asked for.
        into: Box<[u8]>,
        asked: Box<OVERLAPPED>,
        waits: bool,
        pub model: Model,
        pub cable: bool,
    }

    impl Sony {
        pub fn open(path: Arc<str>) -> Option<Sony> {
            let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
            // SAFETY: a path that ends; the handle is the pad's own from here on, closed with it.
            let file = unsafe {
                CreateFileW(wide.as_ptr(), GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, FILE_FLAG_OVERLAPPED, std::ptr::null_mut())
            };
            if file == INVALID_HANDLE_VALUE {
                return None;
            }
            let mut pad =
                Sony { path, held: Held::default(), file, into: Box::default(), asked: Box::default(), waits: false, model: Model::DualShock4, cable: false };
            let mut names = HIDD_ATTRIBUTES { Size: size_of::<HIDD_ATTRIBUTES>() as u32, ..Default::default() };
            let mut caps = HIDP_CAPS::default();
            // SAFETY: an open device; what is asked of it is freed after.
            let told = unsafe {
                let mut data = 0;
                let told = HidD_GetAttributes(file, &mut names) && HidD_GetPreparsedData(file, &mut data);
                let told = told && HidP_GetCaps(data, &mut caps) == HIDP_STATUS_SUCCESS;
                if data != 0 {
                    HidD_FreePreparsedData(data);
                }
                told
            };
            // A generic desktop's game pad (a DualSense has other parts, too).
            if !told || names.VendorID != SONY || (caps.UsagePage, caps.Usage) != (1, 5) {
                return None;
            }
            pad.model = Model::sony(names.ProductID)?;
            pad.cable = caps.InputReportByteLength == CABLE;
            pad.into = vec![0; usize::from(caps.InputReportByteLength.max(CABLE))].into();
            if !pad.cable {
                // By Bluetooth, being asked for its calibration has the pad send its full reports, the battery in them (the
                // game asks the same of it).
                let mut calibration = vec![0u8; usize::from(caps.FeatureReportByteLength.max(CABLE))];
                calibration[0] = if pad.sense() { 5 } else { 2 };
                // SAFETY: a buffer of ours, as long as said.
                unsafe { HidD_GetFeature(file, calibration.as_mut_ptr().cast(), calibration.len() as u32) };
            }
            Some(pad)
        }

        /// A DualSense, whose reports are others.
        fn sense(&self) -> bool {
            self.model != Model::DualShock4
        }

        /// Takes the reports there are; false once the pad is gone.
        pub fn read(&mut self) -> bool {
            // (A pad sends up to a thousand a second.)
            for _ in 0..64 {
                let mut length = 0;
                // SAFETY: the buffer and the request live as long as the pad, whose drop waits for the last one.
                unsafe {
                    if self.waits {
                        if GetOverlappedResult(self.file, &*self.asked, &mut length, 0) == 0 {
                            return GetLastError() == ERROR_IO_INCOMPLETE;
                        }
                        self.waits = false;
                        if let Some(held) = report(&self.into[..(length as usize).min(self.into.len())], self.sense(), self.cable) {
                            self.held = held;
                        }
                    }
                    *self.asked = OVERLAPPED::default();
                    if ReadFile(self.file, self.into.as_mut_ptr(), self.into.len() as u32, std::ptr::null_mut(), &mut *self.asked) == 0
                        && GetLastError() != ERROR_IO_PENDING
                    {
                        return false;
                    }
                    self.waits = true;
                }
            }
            true
        }
    }

    impl Drop for Sony {
        fn drop(&mut self) {
            let mut length = 0;
            // SAFETY: nothing is written to the buffer past the wait; the handle is ours.
            unsafe {
                if self.waits && CancelIoEx(self.file, &*self.asked) != 0 {
                    GetOverlappedResult(self.file, &*self.asked, &mut length, 1);
                }
                CloseHandle(self.file);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A report `long`, its sticks at rest, `set` put at the places given.
    fn sent(long: usize, id: u8, sticks: usize, none: usize, set: &[(usize, u8)]) -> Vec<u8> {
        let mut r = vec![0; long];
        r[0] = id;
        r[sticks..sticks + 4].fill(128);
        r[none] = 8;
        for &(at, v) in set {
            r[at] = v;
        }
        r
    }

    #[test]
    fn sony_reports_are_read_by_cable_and_bluetooth() {
        // (long, id, the sticks, the faces, a DualSense, by cable)
        let kinds = [(64, 1, 1, 5, false, true), (547, 1, 1, 5, false, false), (547, 0x11, 3, 7, false, false), (64, 1, 1, 8, true, true), (78, 1, 1, 5, true, false), (78, 0x31, 2, 9, true, false)];
        for (long, id, sticks, faces, sense, cable) in kinds {
            let read = |set: &[(usize, u8)]| report(&sent(long, id, sticks, faces, set), sense, cable).expect("a pad's report");
            assert_eq!(read(&[]).buttons, 0, "{id:#x}");
            assert!(read(&[]).left[0].abs() < 0.01);
            assert_eq!(read(&[(faces, 0x20 | 8)]).buttons, A);
            assert_eq!(read(&[(faces, 0x40 | 4)]).buttons, B | DOWN);
            assert_eq!(read(&[(faces, 7)]).buttons, UP | LEFT);
            assert_eq!(read(&[(faces + 1, 0x23)]).buttons, LB | RB | START);
            assert_eq!(read(&[(faces, 0x90 | 8), (faces + 1, 0x1c), (faces + 2, 1)]).buttons, X | Y | LT | RT | VIEW | HOME);
            // The touch pad's own press, beside the middle one, is nothing.
            assert_eq!(read(&[(faces + 2, 2)]).buttons, 0);
            // Up is their lesser.
            assert_eq!(read(&[(sticks, 255), (sticks + 1, 0)]).left, [1.0, 1.0]);
            assert_eq!(read(&[(sticks + 3, 255)]).right[1], -1.0);
        }
        // Another report, a cut one, none.
        assert_eq!(report(&sent(64, 5, 1, 5, &[]), false, true), None);
        assert_eq!(report(&[1, 128, 128, 128, 128, 8], false, true), None);
        assert_eq!(report(&[], true, true), None);
    }

    #[test]
    fn batteries_are_read() {
        let of = |long, id, sticks, faces, sense, cable, at: usize, v: u8| report(&sent(long, id, sticks, faces, &[(at, v)]), sense, cable).unwrap().battery;
        let is = |p, charging| Some(Battery { charge: Charge::Percent(p), charging });
        // A DualShock 4: by cable (charging, then full), by Bluetooth.
        assert_eq!(of(64, 1, 1, 5, false, true, 30, 0x18), is(85, true));
        assert_eq!(of(64, 1, 1, 5, false, true, 30, 0x1b), is(100, false));
        assert_eq!(of(547, 0x11, 3, 7, false, false, 32, 0x03), is(35, false));
        // A DualSense: at rest, charging, full.
        assert_eq!(of(64, 1, 1, 8, true, true, 53, 0x14), is(45, true));
        assert_eq!(of(78, 0x31, 2, 9, true, false, 54, 0x0a), is(100, false));
        assert_eq!(of(78, 0x31, 2, 9, true, false, 54, 0x29), is(100, false));
        assert_eq!(of(78, 0x31, 2, 9, true, false, 54, 0x01), is(15, false));
        // The short report says nothing of it.
        assert_eq!(of(78, 1, 1, 5, true, false, 54, 0x01), None);
        assert!(is(15, false).unwrap().low() && !is(15, true).unwrap().low() && !is(25, false).unwrap().low());
        assert!(Battery { charge: Charge::Level(1), charging: false }.low());
        assert_eq!(Battery { charge: Charge::Level(3), charging: false }.full(), 1.0);
    }

    #[test]
    fn xinput_buttons_are_ours() {
        assert_eq!(xinput(0x1000 | 0x2 | 0x100), A | DOWN | LB);
        assert_eq!(xinput(0x20 | 0x40 | 0x4000 | 0x8000), VIEW | X | Y);
        assert_eq!(xinput(0x400), HOME);
    }

    #[test]
    fn a_battery_has_a_phase_for_each_colour() {
        let of = |charge, charging| Battery { charge, charging }.phase();
        let all = [(5, Phase::Low), (15, Phase::Low), (25, Phase::Half), (45, Phase::Half), (55, Phase::Good), (85, Phase::Good), (95, Phase::Full), (100, Phase::Full)];
        for (p, phase) in all {
            assert_eq!((of(Charge::Percent(p), false), of(Charge::Percent(p), true)), (phase, Phase::Charging), "{p}%");
        }
        assert_eq!([0, 1, 2, 3].map(|l| of(Charge::Level(l), false)), [Phase::Low, Phase::Low, Phase::Good, Phase::Full]);
    }

    #[test]
    fn the_middle_button_counts_as_it_is_pressed_twice_in_a_row() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        for one in [HOME, VIEW] {
            let mut twice = Twice::default();
            // Once, and again too late: nothing; then soon enough. A third is the first of another two.
            for (ms, pressed, counts) in [(0, one, false), (100, 0, false), (900, one, false), (1200, one, true), (1400, one, false), (1600, one, true)] {
                assert_eq!(twice.look(pressed, at(ms)), counts, "{ms}");
            }
            // Another one between them, or the other of the two: not in a row.
            assert!(!twice.look(one, at(5000)) && !twice.look(A, at(5100)) && !twice.look(one, at(5200)));
            assert!(!twice.look((HOME | VIEW) & !one, at(5300)));
        }
    }

    #[test]
    fn pads_are_told_apart() {
        for (vendor, product, model) in [(0x045e, 0x028e, Model::Xbox360), (0x045e, 0x02ea, Model::XboxOne), (0x045e, 0x0b12, Model::XboxSeries), (0x045e, 0x0b22, Model::XboxElite), (0x045e, 0x02ff, Model::Xbox), (0x2dc8, 0x028e, Model::Xbox)] {
            assert_eq!((Model::xbox(vendor, product), model.make()), (model, Make::Xbox), "{product:04x}");
        }
        for (product, name, console) in [(0x09cc, "DualShock 4", "PS4"), (0x0ce6, "DualSense", "PS5"), (0x0df2, "DualSense Edge", "PS5")] {
            let model = Model::sony(product).unwrap();
            assert_eq!((model.name(), model.console(), model.make()), (name, Some(console), Make::PlayStation));
        }
        assert_eq!(Model::sony(0x0268), None);
    }

    #[test]
    fn a_press_counts_once_and_a_way_held_repeats() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut hold = Hold::default();
        // Held as the window came to the front.
        assert_eq!(hold.look(A | DOWN, at(0)), 0);
        assert_eq!(hold.look(A | DOWN, at(900)), 0);
        assert_eq!(hold.look(0, at(910)), 0);
        assert_eq!(hold.look(A, at(920)), A);
        assert_eq!(hold.look(A, at(2000)), 0);
        assert_eq!(hold.look(A | DOWN, at(2010)), DOWN);
        assert_eq!(hold.look(DOWN, at(2300)), 0);
        assert_eq!(hold.look(DOWN, at(2400)), DOWN);
        assert_eq!(hold.look(DOWN, at(2450)), 0);
        assert_eq!(hold.look(DOWN, at(2500)), DOWN);
        assert_eq!(hold.look(0, at(2510)), 0);
        assert_eq!(hold.look(0, at(3000)), 0);
        // A corner of the cross is one way.
        assert_eq!(hold.look(UP | RIGHT, at(3100)), UP);
    }

    #[test]
    fn a_stick_is_a_way_only_well_out() {
        assert_eq!(way([0.5, 0.1], 0), 0);
        assert_eq!(way([0.7, 0.1], 0), RIGHT);
        assert_eq!(way([0.5, 0.1], RIGHT), RIGHT);
        assert_eq!(way([0.3, 0.1], RIGHT), 0);
        assert_eq!(way([0.2, -0.9], RIGHT), DOWN);
        assert_eq!((pushed(0.1), pushed(-1.0), pushed(1.0)), (0.0, -1.0, 1.0));
    }

    #[test]
    fn a_pad_is_told_of_when_it_comes_and_the_last_when_it_goes() {
        let (one, two) = (Who::Slot(0), Who::Path("x".into()));
        assert_eq!(news(&[], &[]), None);
        assert_eq!(news(&[], std::slice::from_ref(&one)), Some(Some(&one)));
        assert_eq!(news(std::slice::from_ref(&one), &[one.clone(), two.clone()]), Some(Some(&two)));
        assert_eq!(news(&[one.clone(), two], std::slice::from_ref(&one)), None);
        assert_eq!(news(&[one], &[]), Some(None));
    }

    #[test]
    fn sony_pads_are_known_by_their_paths() {
        assert!(win::named(r"\\?\HID#VID_054C&PID_09CC&MI_03#8&1&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}"));
        assert!(win::named(r"\\?\hid#{00001124-0000-1000-8000-00805f9b34fb}_vid&0002054c_pid&0ce6#9&1&0&0000#{4d1e55b2}"));
        assert!(!win::named(r"\\?\hid#vid_046d&pid_c08b&mi_01#8&1"));
        assert!(!win::named(r"\\?\hid#vid_054c&pid_0268#8&1"));
    }

    /// What this PC has is asked for without a fault (there may be no pad).
    /// A window over the whole monitor, of a process of its own as the game's is, and a small one in front of it: the
    /// taskbar comes up, goes behind while they are held, and both are let go after. It shows them for three seconds,
    /// so only when asked for.
    #[test]
    #[ignore = "shows windows"]
    fn the_taskbar_stays_behind_the_game() {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{KEYEVENTF_KEYUP, VK_MENU, keybd_event};
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        const NAME: &str = "AURIX test: as the game";
        let class = crate::paths::wide("STATIC");
        // SAFETY: windows of this thread, destroyed here.
        unsafe {
            let make = |name: &str, x, y, w, h| {
                // (SS_NOTIFY: found by a point.)
                CreateWindowExW(0, class.as_ptr(), crate::paths::wide(name).as_ptr(), WS_POPUP | WS_VISIBLE | 0x100, x, y, w, h, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null())
            };
            let pump = |ms: u64, each: &dyn Fn()| {
                let since = Instant::now();
                while since.elapsed() < Duration::from_millis(ms) {
                    let mut m = MSG::default();
                    while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&m);
                    }
                    each();
                    std::thread::sleep(Duration::from_millis(8));
                }
            };
            let front = |w| {
                SetForegroundWindow(w);
                if GetForegroundWindow() != w {
                    keybd_event(VK_MENU as u8, 0, 0, 0);
                    keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0);
                    SetForegroundWindow(w);
                }
            };
            if std::env::var_os("AURIX_TEST_AS_GAME").is_some() {
                front(make(NAME, 0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)));
                return pump(4000, &|| {});
            }
            let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["the_taskbar_stays_behind_the_game", "--ignored"])
                .env("AURIX_TEST_AS_GAME", "1")
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap();
            pump(900, &|| {});
            let game = FindWindowExW(std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null(), crate::paths::wide(NAME).as_ptr());
            let bar = FindWindowExW(std::ptr::null_mut(), std::ptr::null_mut(), crate::paths::wide("Shell_TrayWnd").as_ptr(), std::ptr::null());
            let mut r = RECT::default();
            GetWindowRect(bar, &mut r);
            let at = POINT { x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 };
            let seen = || if WindowFromPoint(at) == game { "the game" } else if GetAncestor(WindowFromPoint(at), GA_ROOT) == bar { "the bar" } else { "another" };
            let playing = (GetForegroundWindow() == game, seen());
            let top = make("STATIC", 300, 200, 500, 300);
            front(top);
            pump(700, &|| {});
            let opened = (GetForegroundWindow() == top, seen());
            let since = Instant::now();
            win::hold(top, game);
            while seen() != "the game" && since.elapsed().as_millis() < 500 {
                pump(8, &|| win::hold(top, game));
            }
            let took = since.elapsed().as_millis();
            let hidden = std::cell::Cell::new(0);
            pump(900, &|| {
                win::hold(top, game);
                hidden.set(hidden.get() + u32::from(WindowFromPoint(POINT { x: 500, y: 350 }) != top));
            });
            let hidden = hidden.get();
            let held = (win::order(top, game) == (false, true), seen());
            let menu = WindowFromPoint(POINT { x: 500, y: 350 }) == top;
            win::settle_from(top);
            pump(200, &|| {});
            let loose = [top, game].iter().all(|w| GetWindowLongPtrW(*w, GWL_EXSTYLE) & WS_EX_TOPMOST as isize == 0);
            DestroyWindow(top);
            let _ = child.kill();
            let _ = child.wait();
            println!("playing {playing:?}, opened {opened:?}, held {held:?} after {took} ms, the menu seen {menu}, hidden in {hidden} looks, let go {loose}");
            assert_eq!(opened, (true, "the bar"), "what is mended is there");
            assert_eq!(held, (true, "the game"));
            assert!(menu && hidden == 0, "the menu is over the game all along");
            assert!(loose, "both are let go");
        }
    }

    #[test]
    fn windows_is_asked_and_a_pad_there_opens_and_closes() {
        for path in win::sony_paths() {
            let _ = win::Sony::open(path.into()).map(|mut p| p.read());
        }
        for n in 0..4 {
            win::slot(n);
            win::slot_model(n);
            win::slot_battery(n);
        }
        win::in_front();
    }
}
