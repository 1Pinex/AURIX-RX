//! The window: the rail on the left (the pages, the version, the language), the page, the footer
//! (PLAY and its menu), and the work behind them (the look for a newer version, the downloads)
//! on threads of their own so that the window is never held. This file holds the state and the
//! work; `ui/widgets.rs` the controls, `ui/shell.rs` what is around the pages, `ui/pages.rs` and
//! `ui/library_pages.rs` the pages.
//!
//! AURIX RX's look: a graphite frame around a page a step lighter, and AMD's red for what acts:
//! PLAY, what is picked, and the marks of what is new. Updates come from the project's own GitHub
//! releases (`update.rs`).

mod chrome;
mod cover;
mod library_pages;
mod pad_art;
mod pad_hint;
mod pad_mode;
mod pad_nav;
mod pages;
mod shell;
mod widgets;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::paths::{self, Ask, GameExe, Kind, Root};
use crate::settings::Settings;
use crate::system::{self, Hardware, RES_SIZES};
use crate::texts::{Lang, fmt, text};
use crate::update::{self, Progress, Release};
use crate::{deps, library, news, perf, play, prepare, services};
use shell::gpu_short;
use widgets::{button, paint_text, part_of, work_bar};

/// The palette: a graphite frame, a page a step lighter, an AMD-red accent.
mod ui_colors {
    use eframe::egui::Color32;
    /// The frame: the window's title bar, the rail, the footer (the darkest).
    pub const FRAME: Color32 = Color32::from_rgb(10, 10, 12);
    /// The page, a step lighter than the frame.
    pub const PAGE: Color32 = Color32::from_rgb(18, 18, 21);
    /// Raised things: buttons, the page picked in the rail, the version card, dialogs.
    pub const RAISE: Color32 = Color32::from_rgb(30, 30, 35);
    pub const RAISE_HI: Color32 = Color32::from_rgb(42, 42, 48);
    /// A rail item under the pointer.
    pub const HOVER: Color32 = Color32::from_rgb(22, 22, 26);
    /// Wells: fields, lists, the tracks of switches and of the segmented presets.
    pub const WELL: Color32 = Color32::from_rgb(12, 12, 14);
    pub const WELL_HI: Color32 = Color32::from_rgb(17, 17, 20);
    /// Hairlines on the page, and on the frame.
    pub const LINE: Color32 = Color32::from_rgb(38, 38, 44);
    pub const LINE_FRAME: Color32 = Color32::from_rgb(28, 28, 33);
    pub const TEXT: Color32 = Color32::from_rgb(242, 242, 245);
    pub const MUTED: Color32 = Color32::from_rgb(166, 166, 176);
    /// The notes under each row's name.
    pub const NOTE: Color32 = Color32::from_rgb(136, 136, 147);
    pub const SUBTLE: Color32 = Color32::from_rgb(104, 104, 115);
    pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);
    /// The accent: AMD red (PLAY, switches on, the preset picked, the marks).
    pub const ACCENT: Color32 = Color32::from_rgb(237, 28, 46);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(255, 64, 80);
    pub const ACCENT_DOWN: Color32 = Color32::from_rgb(196, 18, 34);
    /// Text and marks drawn on the accent.
    pub const ACCENT_FG: Color32 = Color32::from_rgb(255, 255, 255);
    /// The accent, faint: the tint of the notes and of the version card's light.
    pub const ACCENT_SOFT: Color32 = Color32::from_rgb(52, 18, 22);
    pub const GOOD: Color32 = Color32::from_rgb(52, 211, 120);
    pub const WARN: Color32 = Color32::from_rgb(251, 191, 36);
    pub const WARN_SOFT: Color32 = Color32::from_rgb(45, 41, 22);
    pub const BAD: Color32 = Color32::from_rgb(248, 113, 113);
}
use ui_colors as c;

fn font(px: f32, family: &str) -> FontId {
    FontId::new(px, FontFamily::Name(family.into()))
}
fn body() -> FontId {
    FontId::new(13.5, FontFamily::Proportional)
}
/// A row's name.
fn title_font() -> FontId {
    font(14.0, "semibold")
}
/// A row's note.
fn desc() -> FontId {
    FontId::new(12.5, FontFamily::Proportional)
}
fn small() -> FontId {
    FontId::new(11.5, FontFamily::Proportional)
}
fn strong() -> FontId {
    font(13.5, "semibold")
}
/// Segoe UI Black: PLAY.
fn cond(px: f32) -> FontId {
    font(px, "cond")
}
/// Segoe UI Bold: the page's title, the section titles.
fn head_font(px: f32) -> FontId {
    font(px, "head")
}
/// Segoe UI Black Italic: the wordmark, the only slanted thing.
fn display(px: f32) -> FontId {
    font(px, "display")
}
fn icon(px: f32) -> FontId {
    font(px, "icons")
}

/// The pages: id, text key, glyph, the key of the line under its title. The rail groups the
/// settings (1 to 5) and the rest (6 on).
const PAGES: [(&str, &str, char, &str); 10] = [
    ("game", "tab_game", '\u{E7FC}', "meta_game"),
    ("display", "tab_display", '\u{E7F4}', "meta_display"),
    ("upscaling", "tab_upscaling", '\u{E740}', "meta_upscaling"),
    ("quality", "tab_quality", '\u{E91B}', "meta_quality"),
    ("controls", "tab_controls", '\u{E962}', "meta_controls"),
    ("advanced", "tab_advanced", '\u{E9E9}', "meta_advanced"),
    ("saves", "tab_saves", '\u{E74E}', "meta_saves"),
    ("mods", "tab_mods", '\u{EA86}', "meta_mods"),
    ("logs", "tab_logs", '\u{E9D9}', "meta_logs"),
    ("tools", "tab_tools", '\u{E90F}', "meta_tools"),
];
/// The settings' pages, first and last.
const P_SETTINGS: (usize, usize) = (1, 5);
const P_ADVANCED: usize = 5;
const P_SAVES: usize = 6;
const P_MODS: usize = 7;
const P_LOGS: usize = 8;
const P_TOOLS: usize = 9;
/// The rail's group titles: before which page, and the text key.
const RAIL_GROUPS: [(usize, &str); 2] = [(1, "rail_settings"), (P_SAVES, "rail_more")];

/// The choices of each settings page, for "changed" and for putting a page back.
const PAGE_KEYS: [(&str, &[&str]); 5] = [
    ("display", &["window_mode", "resolution", "frame_rate", "smooth", "exposure", "lens_flares", "interior_light"]),
    ("upscaling", &["upscaler", "dlss_model", "fsr_version", "sharpening", "frame_generation"]),
    ("quality", &["texture_detail", "anisotropy", "stream_budget", "draw_scale", "crowd_density", "traffic_density"]),
    ("controls", &["input", "prompts", "first_person", "anti_lag", "keyboard", "mouse_sens", "invert_y", "ds_triggers"]),
    ("advanced", &["pipelines_all", "pipeline_wait", "mesh_batch", "pad_mode", "pad_full", "pad_sound", "pad_volume", "perf_panel", "audio_lock", "extra"]),
];

/// The rail's width and the footer's height.
const RAIL_W: f32 = 224.0;
const FOOTER_H: f32 = 72.0;

/// The system fonts the launcher draws with (Segoe UI, its bold, black and black italic,
/// Segoe's icons), egui's own where one is missing.
///
/// `asian`: the languages whose letters are not in Segoe UI, each from Windows' own font, read
/// only when they are shown (tens of MB).
pub fn fonts(ctx: &egui::Context, asian: &[Lang]) {
    let mut defs = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    let mut load = |name: &str, files: &[&str]| -> bool {
        for f in files {
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                defs.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    let ui = load("segoe", &["segoeui.ttf"]);
    let semi = load("segoe-semibold", &["seguisb.ttf"]);
    let bold = load("segoe-bold", &["segoeuib.ttf"]);
    let black = load("segoe-black", &["seguibl.ttf"]);
    let black_italic = load("segoe-black-italic", &["seguibli.ttf", "segoeuiz.ttf"]);
    let icons = load("icons", &["SegoeIcons.ttf", "segmdl2.ttf"]);
    let mut far = Vec::new();
    for l in asian {
        let (name, files): (&str, &[&str]) = match l {
            Lang::Zh => ("zh", &["msyh.ttc", "simsun.ttc"]),
            Lang::Ja => ("ja", &["YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"]),
            Lang::Ko => ("ko", &["malgun.ttf", "gulim.ttc"]),
            _ => continue,
        };
        if load(name, files) {
            far.push(name.to_owned());
        }
    }
    let fallback: Vec<String> = far.into_iter().chain(defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default()).collect();
    let with = |first: &[&str]| -> Vec<String> { first.iter().map(|s| (*s).to_owned()).chain(fallback.iter().cloned()).collect() };
    if ui {
        defs.families.insert(FontFamily::Proportional, with(&["segoe"]));
    }
    let semibold = if semi { with(&["segoe-semibold", "segoe"]) } else { with(&["segoe"]) };
    defs.families.insert(FontFamily::Name("semibold".into()), semibold.clone());
    let heavy = if black { with(&["segoe-black", "segoe"]) } else if bold { with(&["segoe-bold", "segoe"]) } else { semibold.clone() };
    defs.families.insert(FontFamily::Name("display".into()), if black_italic { with(&["segoe-black-italic", "segoe"]) } else { heavy.clone() });
    defs.families.insert(FontFamily::Name("cond".into()), heavy);
    defs.families.insert(FontFamily::Name("head".into()), if bold { with(&["segoe-bold", "segoe"]) } else { semibold });
    defs.families.insert(FontFamily::Name("icons".into()), if icons { with(&["icons"]) } else { fallback.clone() });
    ctx.set_fonts(defs);
}

/// The dark style: the window's colours on egui's widgets (text fields, lists, scroll bars):
/// filled and borderless, one corner radius (8), the accent on what is picked.
pub fn style(ctx: &egui::Context) {
    // Always the dark look, whatever Windows' own (a light Windows gave egui's light lists).
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        let r = CornerRadius::same(8);
        v.panel_fill = c::FRAME;
        v.window_fill = c::RAISE;
        v.window_stroke = Stroke::new(1.0, c::LINE);
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = r;
        v.extreme_bg_color = c::WELL;
        v.faint_bg_color = c::WELL_HI;
        v.override_text_color = Some(c::TEXT);
        v.hyperlink_color = c::ACCENT;
        v.selection.bg_fill = c::ACCENT;
        v.selection.stroke = Stroke::new(1.0, c::ACCENT_FG);
        v.text_cursor.stroke = Stroke::new(2.0, c::ACCENT);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c::LINE);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, c::TEXT);
        v.widgets.noninteractive.corner_radius = r;
        for (w, fill, stroke) in [
            (&mut v.widgets.inactive, c::WELL, Stroke::NONE),
            (&mut v.widgets.hovered, c::WELL_HI, Stroke::new(1.0, c::RAISE_HI)),
            (&mut v.widgets.active, c::WELL, Stroke::new(1.0, c::ACCENT)),
            (&mut v.widgets.open, c::WELL, Stroke::new(1.0, c::ACCENT)),
        ] {
            w.weak_bg_fill = fill;
            w.bg_fill = c::RAISE_HI;
            w.bg_stroke = stroke;
            w.fg_stroke = Stroke::new(1.5, c::TEXT);
            w.corner_radius = r;
            w.expansion = 0.0;
        }
        v.widgets.inactive.fg_stroke = Stroke::new(1.5, c::MUTED);
        s.spacing.item_spacing = vec2(8.0, 4.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size = vec2(40.0, 34.0);
        s.spacing.menu_margin = egui::Margin::same(6);
        s.text_styles.insert(egui::TextStyle::Body, body());
        s.text_styles.insert(egui::TextStyle::Button, body());
        s.text_styles.insert(egui::TextStyle::Small, small());
    });
}

/// The window's title bar dark, its caption the frame's colour (Windows 10 20H1 and later;
/// Windows 11 takes the caption colour, so that the title bar and the rail are one).
fn dark_title_bar() {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, IsWindowVisible};
    unsafe extern "system" fn each(hwnd: HWND, _: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: a window of this thread; attributes of four bytes.
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                let on: u32 = 1;
                if DwmSetWindowAttribute(hwnd, 20, (&raw const on).cast(), 4) != 0 {
                    DwmSetWindowAttribute(hwnd, 19, (&raw const on).cast(), 4);
                }
                // COLORREF is 0x00BBGGRR: the frame's (10, 10, 12).
                let caption: u32 = 0x000C_0A0A;
                DwmSetWindowAttribute(hwnd, 35, (&raw const caption).cast(), 4);
            }
        }
        1
    }
    // SAFETY: the windows of this thread, each given to `each`.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(each), 0) };
}

/// The blur of what is behind the window, under its see-through background (Windows 10 and 11:
/// the accent policy `user32` keeps for the taskbar and the Start menu, taken by name). False
/// when it could not be set: the launcher then draws its background opaque.
fn glass_behind() -> bool {
    // 3: ACCENT_ENABLE_BLURBEHIND (the acrylic one, 4, lags when the window is dragged).
    accent(3, 0, 0)
}

/// AURIX 0.4.32: this thread's window, as large as its screen, made a line taller than it. One of exactly the screen's size
/// can be shown by the card's driver on its own, past Windows: what is behind it is then black.
fn past_the_screen() {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, GetWindowRect, IsWindowVisible, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SetWindowPos};
    unsafe extern "system" fn each(hwnd: HWND, _: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: a window of this thread; rectangles of ours to fill.
        unsafe {
            let mut at = RECT::default();
            let mut screen = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if IsWindowVisible(hwnd) != 0 && GetWindowRect(hwnd, &mut at) != 0 && GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut screen) != 0 {
                let s = screen.rcMonitor;
                if (at.left, at.top, at.right, at.bottom) == (s.left, s.top, s.right, s.bottom) {
                    SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, s.right - s.left, s.bottom - s.top + 1, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
                }
            }
        }
        1
    }
    // SAFETY: the windows of this thread, each given to `each`.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(each), 0) };
}

/// AURIX 0.4.31: what is behind the window shown as it is, without blur, where the window is
/// see-through (the opening card's corners): 2, ACCENT_ENABLE_TRANSPARENTGRADIENT, with the
/// gradient (flag 2) wholly see-through.
fn clear_behind() -> bool {
    accent(2, 2, 0)
}

/// Sets the accent policy `state` (with `flags` and the gradient colour `gradient`, 0xAABBGGRR)
/// on this thread's visible windows. False when it could not be set.
fn accent(state: u32, flags: u32, gradient: u32) -> bool {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, IsWindowVisible};
    #[repr(C)]
    struct AccentPolicy {
        state: u32,
        flags: u32,
        gradient: u32,
        animation: u32,
    }
    #[repr(C)]
    struct Attribute {
        kind: u32,
        data: *mut std::ffi::c_void,
        size: usize,
    }
    type Set = unsafe extern "system" fn(HWND, *mut Attribute) -> windows_sys::core::BOOL;
    let user32: Vec<u16> = "user32.dll\0".encode_utf16().collect();
    // SAFETY: a module every window's process has loaded; a terminated name.
    let set = unsafe {
        let module = GetModuleHandleW(user32.as_ptr());
        if module.is_null() {
            return false;
        }
        GetProcAddress(module, c"SetWindowCompositionAttribute".as_ptr().cast())
    };
    let Some(set) = set else { return false };
    // SAFETY: the function's own signature (undocumented, unchanged since Windows 10 1507).
    let set: Set = unsafe { std::mem::transmute(set) };
    struct Found {
        set: Set,
        policy: (u32, u32, u32),
        done: bool,
    }
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: `found` is the `Found` below, alive for the enumeration.
        let found = unsafe { &mut *(found as *mut Found) };
        // SAFETY: a window of this thread; the policy outlives the call.
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                let (state, flags, gradient) = found.policy;
                let mut policy = AccentPolicy { state, flags, gradient, animation: 0 };
                // 19: WCA_ACCENT_POLICY.
                let mut a = Attribute { kind: 19, data: (&raw mut policy).cast(), size: std::mem::size_of::<AccentPolicy>() };
                if (found.set)(hwnd, &mut a) != 0 {
                    found.done = true;
                }
            }
        }
        1
    }
    let mut found = Found { set, policy: (state, flags, gradient), done: false };
    // SAFETY: the windows of this thread, each given to `each` with `found`.
    unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(each), (&raw mut found) as LPARAM) };
    found.done
}

enum Check {
    Idle,
    Checking(Receiver<Result<Option<Release>, String>>),
    Latest,
    New(Release),
    Failed(String),
    Dev,
}

enum Work {
    Deps(Vec<deps::Set>),
    /// AURIX RX's own release, downloaded and unpacked over the folder.
    Update(Release),
}

struct Task {
    work: Work,
    progress: Progress,
    done: Receiver<Result<Vec<String>, String>>,
}

/// What an answer leads to.
enum Then {
    Nothing,
    /// The DLLs of a new folder.
    Deps(Vec<deps::Set>),
    /// The saves of a folder beside, copied in (`Some`) or declined.
    Saves(Option<PathBuf>),
    /// The last crash, reported (its crash and its time as shown).
    Report(services::Crash, String),
    /// The suggestion's changes, applied.
    Reco(Vec<(&'static str, String)>),
    /// PLAY again from its check number `n` (see [`App::play`]).
    Play(u8),
    /// This folder's game left running (`pids`), ended; then PLAY goes on.
    EndGame(Vec<u32>),
    /// NVIDIA's shader heap: its file shown (true) or declined; then PLAY goes on.
    NvHeap(bool),
    ClearCache(paths::Layer),
    Reset,
}

/// A short note at the bottom of the window, and the choices its "Undo" puts back.
struct Toast {
    text: String,
    undo: Vec<(String, String)>,
    at: std::time::Instant,
}

/// A question or a note, shown in the launcher's own window. Not Windows' message box:
/// called inside a frame, its box never showed (it waits for an idle queue the window's paint
/// never leaves) while it held the window, so that nothing took a click.
struct Dialog {
    text: String,
    kind: Kind,
    ask: Ask,
    yes: Then,
    no: Then,
}

pub struct App {
    /// AURIX 0.4.31: the opening card (see `chrome`): when it started, whether it is over, the
    /// window's own size after it, and the mark it shows.
    opened_at: Option<f64>,
    splash_done: bool,
    /// The window is cut to the card's shape.
    rounded: bool,
    full_size: [f32; 2],
    symbol: Vec<(usize, egui::TextureHandle)>,
    strokes: Vec<([usize; 2], egui::TextureHandle)>,
    root: Root,
    lang: Lang,
    s: Settings,
    saved: Settings,
    has_nvidia: bool,
    hw: Option<Hardware>,
    /// The window was made see-through (`glass` on at the start), and the blur behind it is set:
    /// the frame and the page are drawn see-through.
    transparent: bool,
    glass: bool,
    /// How the window was as that was last set (in front, maximized, put away, the whole screen), and when to try again.
    glass_at: (Option<[bool; 4]>, f64),
    hw_rx: Option<Receiver<Hardware>>,
    page: usize,
    /// AURIX 0.4.36: the cover is there in place of a page (see `cover`), its quick choices are open, and where the
    /// words at its top end (the window is moved by what is left of the strip).
    cover: bool,
    quick: bool,
    nav_end: f32,
    /// The size its rounded corners were last cut for; none while it has the whole screen.
    shape_at: Option<Option<[i32; 2]>>,
    /// Windows 11 rounds them itself.
    round_11: bool,
    /// Where PLAY was last drawn.
    #[cfg(test)]
    play_at: Rect,
    frames: u32,
    check: Check,
    task: Option<Task>,
    cache_mb: Option<u64>,
    reco_pending_first: bool,
    lang_arg: Option<String>,
    /// The questions and notes waiting, the first one shown.
    dialogs: VecDeque<Dialog>,
    /// The folder picker's answer, while it is open (on a thread of its own).
    folder_rx: Option<Receiver<Option<PathBuf>>>,
    /// F10's settings exported (`true`) or imported from here, while its file dialog and
    /// `larp.exe` run (on a thread of their own): the file and how it went, none if cancelled.
    share_rx: Option<(bool, Receiver<Option<(PathBuf, Result<String, Option<String>>)>>)>,
    /// Whether the game ran at the last look ([`App::poll`]), and when that was: when it ends
    /// while the launcher is open, what its F10 menu changed is taken back.
    game_was_running: bool,
    /// What is changed here while it runs, on its way to it; whether the window was in front.
    to_game: crate::live::Live,
    was_front: bool,
    game_checked: Option<std::time::Instant>,
    /// AURIX 0.4.4: STOP pressed, the game closing on a thread of its own: the processes that
    /// could not be ended.
    stopping: Option<Receiver<Vec<u32>>>,
    /// AURIX 0.4.33: the game that is being closed is opened again.
    again: bool,
    /// AURIX's preset adopted from the base launcher's (`extra`) and the game's file not yet
    /// written to match (the game ran): written when it ends, in place of what it holds.
    adopt_unwritten: bool,
    /// `--screenshot`: the picture asked for, if any.
    shot: Option<Shot>,
    /// The window of a newer AURIX RX (opened from the version card, the home page or
    /// Tools): "Update and restart", then the download's progress.
    upd_open: bool,
    /// The frame rate read from the layer's log while the game runs (every two seconds).
    live: Option<perf::Measure>,
    /// "Trim to fit" applied: each key and the value it had, for Undo.
    trim_undo: Option<Vec<(&'static str, String)>>,
    /// The processor's logical cores (the estimate's processor weight).
    threads: usize,
    /// AURIX 0.4.6: how the next start goes (PLAY's menu); back to the usual once started.
    play_mode: play::Mode,
    /// AURIX 0.4.7: the shaders being prepared from here, and whether the next preparation
    /// starts the game once done.
    prep: Option<prepare::Run>,
    prep_then_play: bool,
    /// The shaders kept on disk, read on a thread of their own.
    shaders: Option<library::Shaders>,
    shaders_rx: Option<Receiver<library::Shaders>>,
    /// When the page was opened (the window's time), for what moves in.
    page_at: f64,
    /// What is new: when each row was first on the screen, and those already seen whose tag
    /// stays while the page is open; the row a link led to.
    news_since: HashMap<&'static str, f64>,
    news_shown: HashSet<&'static str>,
    lead: Option<&'static str>,
    /// The settings' search, "changed only", and while they draw: the page, the section waiting
    /// for its first row, whether any row was found.
    find: String,
    find_changed: bool,
    find_page: &'static str,
    find_section: Option<&'static str>,
    find_any: bool,
    /// The Asian letters read so far, and whether a list of languages is open (it shows all).
    letters: Vec<Lang>,
    lang_open: bool,
    toast: Option<Toast>,
    /// AURIX 0.4.32: the launcher by a pad.
    pad: pad_nav::PadNav,
    /// AURIX 0.4.32: its version for a pad.
    mode: pad_mode::PadMode,
    /// `--act menu` and `--act lang`: PLAY's menu or the languages opened for a picture.
    menu_ask: bool,
    lang_ask: bool,
    /// The Logs page.
    log: LogView,
    /// The Saves page: when it was read, the saves, the copies' count.
    saves_seen: Option<(std::time::Instant, Vec<library::Entry>, usize)>,
    /// The Mods page: when it was read, the mods.
    mods_seen: Option<(std::time::Instant, Vec<library::Mod>)>,
}

/// The Logs page: the text last read, when, and its switches.
#[derive(Default)]
struct LogView {
    text: String,
    read_at: Option<std::time::Instant>,
    changed: i64,
    bytes: u64,
    follow: bool,
    problems: bool,
    /// Which log: the run's, the one before, the last preparation's.
    which: usize,
}

impl App {
    pub fn new(root: Root, lang_arg: Option<String>, page_arg: Option<usize>) -> App {
        let first_open = !root.ini().is_file();
        let loaded = Settings::load(&root.ini());
        // What the F10 menu changed in the game's files since the last PLAY (saved as the
        // launcher's own at the first frame: `saved` is the file as it was).
        let mut s = loaded.clone();
        if !paths::game_running() {
            crate::live::settle(&s, root.layer.as_ref());
        }
        play::sync_from_game(&mut s, root.layer.as_ref());
        // AURIX's preset as the base launcher ran it, made AURIX's own choice; the game's file
        // written to match at once (or when the game that runs ends), so that its `fsr` is not
        // taken back as an F10 choice.
        let adopted = s.adopt_old_preset();
        // AURIX 0.4.1: 0.4.0's factory world and streaming, unchanged, become 0.4.1's, the game's
        // files written to match at once; not while the game runs (its files are its own then).
        if !paths::game_running() && s.adopt_aurix_041() {
            play::write_world(&s, root.layer.as_ref());
        }
        // AURIX 0.4.2: 0.4.1's factory world and sharpening, unchanged, become 0.4.2's, the same
        // way (not while the game runs; then at the next open).
        if !paths::game_running() {
            let (world, sharp) = s.adopt_aurix_042();
            if world {
                play::write_world(&s, root.layer.as_ref());
            }
            if sharp {
                play::write_upscaler(&s, root.layer.as_ref());
            }
        }
        // AURIX 0.4.4: the pipeline wait (only the launcher's file: nothing of the game's to write).
        s.adopt_aurix_043();
        s.adopt_aurix_names();
        news::begin(&mut s, first_open, paths::AURIX_VERSION);
        let adopt_unwritten = adopted && (paths::game_running() || !play::write_upscaler(&s, root.layer.as_ref()));
        let lang = Self::lang_of(lang_arg.as_deref().unwrap_or(s.get("ui_language")));
        let page = page_arg.filter(|&p| p < PAGES.len()).unwrap_or_else(|| PAGES.iter().position(|p| p.0 == s.get("last_tab")).unwrap_or(0));
        let layer = root.layer.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(system::hardware(layer.as_ref()));
        });
        let check = if !root.packaged { Check::Dev } else { Check::Idle };
        let shaders_rx = root.layer.clone().map(|l| {
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                let _ = tx.send(library::shaders(&l));
            });
            rx
        });
        App {
            saved: loaded,
            game_was_running: false,
            to_game: crate::live::Live::default(),
            was_front: true,
            game_checked: None,
            stopping: None,
            again: false,
            adopt_unwritten,
            s,
            lang,
            has_nvidia: system::has_nvidia(),
            hw: None,
            transparent: false,
            glass: false,
            glass_at: (None, 0.0),
            opened_at: None,
            splash_done: false,
            rounded: false,
            full_size: [1080.0, 740.0],
            symbol: Vec::new(),
            strokes: Vec::new(),
            hw_rx: Some(rx),
            page,
            cover: page_arg.is_none(),
            quick: false,
            nav_end: 0.0,
            shape_at: None,
            round_11: false,
            #[cfg(test)]
            play_at: Rect::NOTHING,
            frames: 0,
            check,
            task: None,
            cache_mb: None,
            reco_pending_first: first_open,
            lang_arg,
            dialogs: VecDeque::new(),
            folder_rx: None,
            share_rx: None,
            shot: None,
            upd_open: false,
            live: None,
            trim_undo: None,
            threads: std::thread::available_parallelism().map_or(0, std::num::NonZero::get),
            play_mode: play::Mode::Usual,
            prep: None,
            prep_then_play: false,
            shaders: None,
            shaders_rx,
            page_at: 0.0,
            news_since: HashMap::new(),
            news_shown: HashSet::new(),
            lead: None,
            find: String::new(),
            find_changed: false,
            find_page: "",
            find_section: None,
            find_any: false,
            letters: Vec::new(),
            lang_open: false,
            lang_ask: false,
            toast: None,
            pad: pad_nav::PadNav::default(),
            mode: pad_mode::PadMode::default(),
            menu_ask: false,
            log: LogView { follow: true, ..Default::default() },
            saves_seen: None,
            mods_seen: None,
            root,
        }
    }

    pub fn lang_of(code: &str) -> Lang {
        Lang::of_code(code).unwrap_or_else(|| {
            use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
            // SAFETY: a plain query.
            Lang::of_windows(unsafe { GetUserDefaultUILanguage() })
        })
    }

    /// The page `n` opened: what moves in does so again, and the last page's tags go.
    fn go(&mut self, n: usize) {
        if self.page != n || std::mem::take(&mut self.cover) {
            (self.cover, self.quick) = (false, false);
            self.page = n;
            self.page_at = f64::INFINITY;
            self.news_shown.clear();
            self.news_since.clear();
            self.lead = None;
        }
        self.find.clear();
        self.find_changed = false;
    }

    fn t(&self, key: &str) -> &'static str {
        text(self.lang, key)
    }

    /// A note (OK) shown after the ones before it.
    fn say(&mut self, text: impl Into<String>, kind: Kind) {
        self.say_then(text, kind, Then::Nothing);
    }

    fn say_then(&mut self, text: impl Into<String>, kind: Kind, then: Then) {
        self.dialogs.push_back(Dialog { text: text.into(), kind, ask: Ask::Ok, yes: then, no: Then::Nothing });
    }

    /// A question: `yes` follows a Yes, nothing a No.
    fn ask(&mut self, text: impl Into<String>, kind: Kind, yes: Then) {
        self.ask_or(text, kind, yes, Then::Nothing);
    }

    fn ask_or(&mut self, text: impl Into<String>, kind: Kind, yes: Then, no: Then) {
        self.dialogs.push_back(Dialog { text: text.into(), kind, ask: Ask::YesNo, yes, no });
    }

    /// The first dialog waiting, over the window (which takes nothing else meanwhile); what
    /// its answer leads to once answered. Enter is Yes (OK), Escape No, as Windows' box had.
    fn show_dialog(&mut self, ctx: &egui::Context) -> Option<Then> {
        let d = self.dialogs.front()?;
        let (yes_label, no_label) = match d.ask {
            Ask::Ok => (self.t("b_ok"), None),
            Ask::YesNo => (self.t("b_yes"), Some(self.t("b_no"))),
        };
        let (mark, color, tint) = match d.kind {
            Kind::Info => ('\u{E946}', c::ACCENT, c::ACCENT_SOFT),
            Kind::Question => ('\u{E9CE}', c::ACCENT, c::ACCENT_SOFT),
            Kind::Warning => ('\u{E7BA}', c::WARN, c::WARN_SOFT),
            Kind::Error => ('\u{EA39}', c::BAD, Color32::from_rgb(52, 27, 29)),
        };
        let mut answer = None;
        let frame = egui::Frame::new().fill(c::RAISE).stroke(Stroke::new(1.0, c::LINE)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(22));
        let shown = egui::Modal::new(egui::Id::unique("dialog")).frame(frame).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            let w = (ctx.content_rect().width() - 120.0).clamp(280.0, 560.0);
            ui.set_width(w);
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(8), tint);
                paint_text(ui, r.center(), Align2::CENTER_CENTER, &mark.to_string(), icon(16.0), color);
                ui.add_space(8.0);
                ui.add(egui::Label::new(RichText::new(&d.text).font(body()).color(c::TEXT)).wrap());
            });
            ui.add_space(18.0);
            // As tall as the buttons (a layout of its own would take the height left).
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), Layout::right_to_left(Align::Center), |ui| {
                if let Some(no) = no_label
                    && button(ui, no, false, 96.0, 32.0).clicked()
                {
                    answer = Some(false);
                }
                ui.add_space(8.0);
                if button(ui, yes_label, true, 96.0, 32.0).clicked() {
                    answer = Some(true);
                }
            });
        });
        if answer.is_none() {
            let enter = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
            if enter {
                answer = Some(true);
            } else if shown.should_close() && !shown.backdrop_response.clicked() {
                // Escape (a click beside the box does not answer it).
                answer = Some(d.ask == Ask::Ok);
            }
        }
        let yes = answer?;
        let d = self.dialogs.pop_front()?;
        Some(if yes { d.yes } else { d.no })
    }

    /// What an answer leads to.
    fn run(&mut self, then: Then, ctx: &egui::Context) {
        match then {
            Then::Nothing => {}
            Then::Deps(sets) => self.start_task(Work::Deps(sets)),
            Then::Saves(None) => self.s.set("saves_import", "declined"),
            Then::Saves(Some(folder)) => self.import_saves(&folder),
            Then::Report(crash, when) => self.report(&crash, &when),
            Then::Reco(changes) => {
                for (k, v) in changes {
                    self.s.set(k, v);
                }
            }
            Then::Play(n) => self.play(ctx, n),
            Then::EndGame(pids) => {
                let left = paths::end_processes(&pids);
                if left.is_empty() {
                    self.play(ctx, 4);
                } else {
                    self.say(self.t("m_running_stuck").to_owned(), Kind::Error);
                }
            }
            Then::NvHeap(show) => {
                if show {
                    let cmd = self.root.dir.join("nvidia-shader-heap.cmd");
                    if cmd.is_file() {
                        paths::show_in_folder(&cmd);
                    } else {
                        paths::open(&self.root.dir.display().to_string());
                    }
                } else {
                    self.s.set("nv_heap", "declined");
                }
                self.play(ctx, 5);
            }
            Then::ClearCache(layer) => {
                services::clear_cache(&layer);
                self.cache_mb = None;
            }
            Then::Reset => {
                let dir = self.s.get("game_dir").to_owned();
                self.s.reset(&dir);
                // AURIX: back to the settings for this card, not to the defaults alone (full
                // textures, which overflow a card of 8 GB).
                if let Some(hw) = self.hw.clone() {
                    let helixsr = play::helixsr_dll(self.root.layer.as_ref()).is_some();
                    for (k, v) in system::recommendation(&hw, helixsr) {
                        self.s.set(k, v);
                    }
                }
            }
        }
    }

    fn num(&self, v: &str) -> String {
        v.replace('.', &self.lang.marks().1.to_string())
    }

    fn game_state(&self) -> GameExe {
        paths::game_exe(self.s.get("game_dir"))
    }

    fn ok(&self) -> bool {
        let layer = self.root.layer.as_ref();
        layer.is_some() && play::has_agility(layer) && self.game_state() == GameExe::Ok
    }

    fn start_check(&mut self) {
        let Some(repo) = update::repo(&self.root.dir).filter(|_| self.root.packaged) else {
            self.check = Check::Dev;
            return;
        };
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(update::latest(&repo).map_err(|e| e.to_string()));
        });
        self.check = Check::Checking(rx);
    }

    /// The work of the first frames: the window's title bar, the saves of a folder beside, the
    /// last crash, the update check.
    fn first_frames(&mut self, ctx: &egui::Context) {
        self.frames += 1;
        if self.frames == 2 {
            dark_title_bar();
            update::tidy(&self.root);
            if self.shot.is_none() {
                self.start_pads(ctx);
            }
        }
        if self.frames != 3 {
            return;
        }
        self.offer_deps();
        self.offer_saves();
        self.offer_crash();
        // AURIX: always looked for, whatever an older launcher.ini says; without update.txt, nothing is.
        self.start_check();
        ctx.request_repaint();
    }

    /// No Agility SDK in this folder (a new one): the DLLs from their sources, all at once.
    fn offer_deps(&mut self) {
        let layer = self.root.layer.as_ref();
        if layer.is_none() || play::has_agility(layer) {
            return;
        }
        let mut sets = vec![deps::Set::Agility];
        if !play::has_fsr(layer) {
            sets.push(deps::Set::Fsr);
        }
        if self.has_nvidia && !play::has_dlss(layer) {
            sets.push(deps::Set::Dlss);
        }
        self.ask(self.t("m_deps_first"), Kind::Question, Then::Deps(sets));
    }

    fn offer_saves(&mut self) {
        if self.s.get("saves_import") != "ask" {
            return;
        }
        let Some((folder, count, newest)) = services::other_saves(&self.root) else { return };
        let ask = fmt(self.t("m_saves_found"), &[&folder.display().to_string(), &count.to_string(), &paths::local_time(newest)]);
        self.ask_or(ask, Kind::Question, Then::Saves(Some(folder)), Then::Saves(None));
    }

    fn import_saves(&mut self, folder: &std::path::Path) {
        if paths::game_running() {
            self.say(self.t("m_close_game"), Kind::Warning);
            return;
        }
        let Some(layer) = self.root.layer.clone() else { return };
        let code = services::robocopy(&folder.join("data"), &layer.home.join("data"), &["/E"]);
        if code >= 8 {
            self.say(fmt(self.t("m_saves_failed"), &[&format!("robocopy {code}")]), Kind::Warning);
            return;
        }
        self.s.set("saves_import", "done");
        self.say(self.t("m_saves_copied"), Kind::Info);
    }

    fn offer_crash(&mut self) {
        let Some(crash) = services::last_crash(self.root.layer.as_ref()) else { return };
        if self.s.get("crash_seen").parse::<i64>().unwrap_or(0) >= crash.when {
            return;
        }
        // Kept at once: a launcher closed by force or by a crash would ask about it again.
        self.s.set("crash_seen", crash.when.to_string());
        let _ = self.s.save(&self.root.ini());
        self.saved = self.s.clone();
        let mut what = crash.what.clone();
        if what.chars().count() > 300 {
            what = what.chars().take(300).collect::<String>() + "...";
        }
        let when = paths::local_time(crash.when);
        let ask = fmt(self.t("m_crash_found"), &[&when, &what]);
        self.ask(ask, Kind::Warning, Then::Report(crash, when));
    }

    /// The last crash's logs zipped and shown (AURIX's build is modified: nothing goes to the
    /// base's project).
    fn report(&mut self, _crash: &services::Crash, _when: &str) {
        let Some(layer) = self.root.layer.clone() else { return };
        if services::log_zip(&layer).is_none() {
            self.say(self.t("m_no_zip"), Kind::Warning);
        }
    }

    /// The suggestion against the choices now; applied if the player says so. `first`: the
    /// folder's first open (asked once, and only when something would change).
    fn recommend(&mut self, first: bool) {
        let Some(hw) = self.hw.clone() else { return };
        let mut lines = Vec::new();
        let mut changes = Vec::new();
        let helixsr = play::helixsr_dll(self.root.layer.as_ref()).is_some();
        for (key, want) in system::recommendation(&hw, helixsr) {
            let now = self.s.get(key).to_owned();
            if now != want {
                let name = match key {
                    "resolution" => self.t("resolution"),
                    "upscaler" => self.t("upscaler"),
                    "frame_rate" => self.t("rate"),
                    "stream_budget" => self.t("budget"),
                    "anisotropy" => self.t("aniso"),
                    "draw_scale" => self.t("draw_scale"),
                    "crowd_density" => self.t("crowd"),
                    "traffic_density" => self.t("traffic"),
                    "smooth" => self.t("smooth"),
                    "console" => self.t("console"),
                    "frame_generation" => self.t("framegen"),
                    _ => self.t("texture"),
                };
                lines.push(format!("{name}: {}  ->  {}", self.label_of(key, &now), self.label_of(key, &want)));
                changes.push((key, want));
            }
        }
        if hw.ram_gb > 0.0 && hw.ram_gb < 15.5 {
            lines.push(self.t("reco_ram").to_owned());
        }
        // No DLSS on this PC yet: where the cleaner picture is got.
        if !self.has_nvidia && !helixsr {
            lines.push(self.t("reco_helixsr").to_owned());
        }
        let pc = format!("{}, {:.0} GB", hw.gpu, hw.vram_gb);
        if changes.is_empty() {
            if !first {
                self.say(fmt(self.t("m_reco_same"), &[&pc]), Kind::Info);
            }
            return;
        }
        let key = if first { "m_reco_first" } else { "m_reco" };
        self.ask(fmt(self.t(key), &[&pc, &lines.join("\n")]), Kind::Question, Then::Reco(changes));
    }

    /// The label a picker shows for `value` of `key`.
    fn label_of(&self, key: &str, value: &str) -> String {
        let (values, labels) = self.choices(key);
        values.iter().position(|v| v == value).map_or_else(|| value.to_owned(), |i| labels[i].clone())
    }

    /// A picker's values and labels.
    fn choices(&self, key: &str) -> (Vec<String>, Vec<String>) {
        let t = |k| self.t(k).to_owned();
        let pairs: Vec<(String, String)> = match key {
            "console" => vec![("series-x".into(), t("v_series_x")), ("series-s".into(), t("v_series_s"))],
            "language" => [
                ("auto", t("v_lang_auto")),
                ("en", "English".into()),
                ("pt-BR", "Português (Brasil)".into()),
                ("es", "Español".into()),
                ("de", "Deutsch".into()),
                ("fr", "Français".into()),
                ("pl", "Polski".into()),
                ("tr", "Türkçe".into()),
                ("zh-CN", "中文 (简体)".into()),
                ("zh-TW", "中文 (繁體)".into()),
            ]
            .into_iter()
            .map(|(v, l)| (v.to_owned(), l))
            .collect(),
            "prompts" => vec![("xbox".into(), t("v_xbox")), ("auto".into(), t("v_prompts_auto")), ("playstation".into(), t("v_playstation")), ("keys".into(), t("v_keys"))],
            "window_mode" => vec![("windowed".into(), t("v_windowed")), ("fullscreen".into(), t("v_fullscreen")), ("borderless".into(), t("v_borderless"))],
            "resolution" => std::iter::once(("default".to_owned(), t("v_res_default")))
                .chain(RES_SIZES.iter().map(|s| {
                    let note = match *s {
                        "3840x2160" => " (4K)",
                        "5120x2160" | "3840x1600" | "3440x1440" | "2560x1080" => " (21:9)",
                        "5120x1440" | "3840x1080" => " (32:9)",
                        _ => "",
                    };
                    ((*s).to_owned(), format!("{}{note}", s.replace('x', " × ")))
                }))
                .collect(),
            "frame_rate" => ["30", "40", "60"].iter().map(|v| ((*v).to_owned(), format!("{v} FPS"))).collect(),
            "smooth" => [("off".to_owned(), t("v_off")), ("auto".to_owned(), t("v_smooth_auto"))]
                .into_iter()
                .chain(["20", "25", "30", "40", "60"].iter().map(|v| ((*v).to_owned(), format!("{v} FPS"))))
                .collect(),
            "upscaler" => {
                let mut v = Vec::new();
                // HelixSR's DLSS on cards without NVIDIA's: the same modes, marked as its.
                let helixsr = !self.has_nvidia && play::helixsr_dll(self.root.layer.as_ref()).is_some();
                if self.has_nvidia || helixsr {
                    for m in ["native", "quality", "balanced", "performance"] {
                        let key = format!("v_dlss_{m}");
                        let text = self.t(&key).to_owned();
                        // AURIX 0.4.29: no longer "very slow" at native: an earlier HelixSR's DLAA
                        // cost 300 to 400 ms a frame on the RX 5700 XT; its preset M plays as FSR's
                        // native there (`perf::cost`).
                        let label = if helixsr { format!("{text} (HelixSR)") } else { text };
                        v.push((format!("dlss {m}"), label));
                    }
                }
                for m in ["native", "quality", "balanced", "performance"] {
                    let key = format!("v_fsr_{m}");
                    v.push((format!("fsr {m}"), self.t(&key).to_owned()));
                }
                // Intel XeSS (any card with Shader Model 6.4), once its DLL is fetched.
                if play::has_xess_sr(self.root.layer.as_ref()) {
                    for m in ["native", "quality", "balanced", "performance"] {
                        let key = format!("v_xess_{m}");
                        v.push((format!("xess {m}"), self.t(&key).to_owned()));
                    }
                }
                v.push((play::GAME_NATIVE.into(), t("v_game_native")));
                v.push(("game taa".into(), t("v_game_taa")));
                v
            }
            "fsr_version" => vec![("newest".into(), t("v_newest")), ("3.1".into(), "FSR 3.1".into())],
            "dlss_model" => vec![("e".into(), t("v_model_e")), ("k".into(), "Preset K".into())],
            "glass_see" => (0..=8).map(|n| ((n * 10).to_string(), format!("{}%", n * 10))).collect(),
            "pad_volume" => (1..=10).map(|n| ((n * 10).to_string(), format!("{}%", n * 10))).collect(),
            "sharpening" => {
                let mut v = vec![("default".to_owned(), t("v_sharp_default")), ("off".to_owned(), t("v_off_f"))];
                for x in ["0.2", "0.4", "0.6", "0.8"] {
                    v.push((x.to_owned(), self.num(x)));
                }
                v.push(("1".to_owned(), format!("1 ({})", t("v_max"))));
                v
            }
            "frame_generation" => {
                let mut v = vec![("off".to_owned(), t("v_off_f"))];
                for (maker, name) in [("fsr", "FSR"), ("mvfg", "MVFG")] {
                    for n in ["2", "3", "4"] {
                        v.push((format!("{maker} {n}x"), format!("{name} {n}×")));
                    }
                }
                if self.has_nvidia {
                    v.push(("dlss 2x".into(), "DLSS 2×".into()));
                }
                if play::has_xess(self.root.layer.as_ref()) {
                    for n in ["2", "3", "4"] {
                        v.push((format!("xess {n}x"), format!("Intel XeSS {n}×")));
                    }
                }
                v
            }
            "perf_panel" => vec![("off".into(), t("off")), ("small".into(), t("v_perf_small")), ("on".into(), t("v_perf_medium"))],
            "texture_detail" => vec![("full".into(), t("v_full")), ("1 level down".into(), t("v_1down")), ("2 levels down".into(), t("v_2down"))],
            "stream_budget" => vec![("default".into(), t("v_default")), ("3000".into(), "3000 MB".into()), ("2500".into(), "2500 MB".into()), ("2000".into(), "2000 MB".into()), ("4000".into(), "4000 MB".into()), ("5000".into(), "5000 MB".into()), ("6000".into(), "6000 MB".into())],
            "anisotropy" => vec![("game".into(), t("v_aniso_game")), ("4".into(), "4×".into()), ("8".into(), "8×".into()), ("16".into(), "16×".into())],
            "draw_scale" | "crowd_density" | "traffic_density" => {
                let steps = if key == "draw_scale" { play::DRAW_SCALES } else { play::DENSITIES };
                steps.iter().enumerate().map(|(n, v)| ((*v).to_owned(), if n == 0 { format!("{v} ({})", t("v_default")) } else { (*v).to_owned() })).collect()
            }
            "input" => vec![("auto".into(), t("v_auto")), ("mnk".into(), t("v_mnk")), ("pad".into(), t("v_pad"))],
            "keyboard" => vec![
                ("classic".into(), t("v_kb_classic")),
                ("modern".into(), t("v_kb_modern")),
                ("custom".into(), t("v_kb_custom")),
                ("darner".into(), t("v_kb_one_to_one")),
            ],
            "mouse_sens" => ["0.5", "0.75", "1.0", "1.25", "1.5", "2.0"]
                .iter()
                .map(|v| ((*v).to_owned(), if *v == "1.0" { format!("{} ({})", self.num(v), t("v_sens_default")) } else { self.num(v) }))
                .collect(),
            "audio_lock" => vec![("auto".into(), t("v_auto")), ("on".into(), t("v_on")), ("off".into(), t("v_off"))],
            "mesh_batch" => vec![("128".into(), format!("128 ({})", t("v_default"))), ("64".into(), "64".into()), ("32".into(), "32".into())],
            "lens_flares" => vec![("off".into(), t("v_lf_off")), ("soft".into(), t("v_lf_soft")), ("on".into(), t("v_lf_on"))],
            "interior_light" => vec![("game".into(), t("v_int_game")), ("soft".into(), t("v_int_soft")), ("bright".into(), t("v_int_bright"))],
            "pipeline_wait" => vec![("off".into(), t("v_off_f")), ("4".into(), "4 ms".into()), ("8".into(), "8 ms".into()), ("16".into(), "16 ms".into())],
            // AURIX 0.4.34: the opening movie skipped (`AURIX_SKIP_INTRO`), and the game's own ray
            // tracing on a card that has it (off: `LARP_RAY_QUERIES=0`).
            "skip_intro" => vec![("off".into(), t("v_off")), ("on".into(), t("v_on"))],
            "ray_tracing" => vec![("on".into(), t("v_on")), ("off".into(), t("v_off"))],
            _ => Vec::new(),
        };
        pairs.into_iter().unzip()
    }

    // ---- PLAY ----

    /// PLAY from its check `from` on: 0 the game's file, 1 the memory, 2 the Agility SDK, 3
    /// a game already running, 4 NVIDIA's shader heap, 5 the start. A question stops it; its
    /// Yes goes on from the next check.
    fn play(&mut self, ctx: &egui::Context, from: u8) {
        let Some(layer) = self.root.layer.clone() else { return };
        if from == 0 {
            match self.game_state() {
                GameExe::Ok => {}
                other => {
                    self.go(0);
                    let msg = match other {
                        GameExe::Empty(n) => fmt(self.t("m_game_empty"), &[&paths::format_bytes(n)]),
                        GameExe::Cloud => self.t("m_game_cloud").to_owned(),
                        _ => self.t("m_folder").to_owned(),
                    };
                    self.say(msg, Kind::Warning);
                    return;
                }
            }
        }
        if from <= 1
            && let Some(w) = system::memory_warning(self.lang)
        {
            self.ask(w, Kind::Warning, Then::Play(2));
            return;
        }
        if from <= 2 && !play::has_agility(Some(&layer)) {
            self.go(P_TOOLS);
            self.ask(self.t("m_agility"), Kind::Warning, Then::Play(3));
            return;
        }
        if from <= 3 {
            let here = paths::game_processes_of(&layer.exe);
            if !here.is_empty() {
                self.ask(self.t("m_running_here"), Kind::Warning, Then::EndGame(here));
                return;
            }
            if paths::game_running() {
                self.ask(self.t("m_running"), Kind::Warning, Then::Play(4));
                return;
            }
        }
        if from <= 4 && self.nv_heap(&layer) {
            return;
        }
        let _ = self.s.save(&self.root.ini());
        self.saved = self.s.clone();
        let mode = std::mem::take(&mut self.play_mode);
        match play::start(&self.s, &layer, mode) {
            Ok(child) => {
                // PLAY wrote the game's files.
                self.adopt_unwritten = false;
                // AURIX 0.4.36: looked for at once, so that PLAY turns to STOP right away.
                self.game_checked = None;
                ctx.request_repaint();
                if mode == play::Mode::PrepareOnly {
                    self.prep = Some(prepare::Run::new(prepare::file(&layer), child, std::mem::take(&mut self.prep_then_play)));
                } else if self.s.on("close_on_play") {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            Err(e) => {
                self.say(fmt(self.t("m_failed"), &[&e.to_string()]), Kind::Error);
            }
        }
    }

    /// PLAY from its menu: the start `mode`, then PLAY's checks.
    fn play_as(&mut self, ctx: &egui::Context, mode: play::Mode) {
        self.play_mode = mode;
        self.play(ctx, 0);
    }

    /// The shaders prepared from here, with the bar in the footer; then the game, if asked.
    fn prepare(&mut self, ctx: &egui::Context, then_play: bool) {
        if self.prep.is_none() {
            self.prep_then_play = then_play;
            self.play_as(ctx, play::Mode::PrepareOnly);
        }
    }

    /// A look at the preparation under way: its end is told, and starts the game if asked.
    fn poll_prepare(&mut self, ctx: &egui::Context) {
        let Some(run) = &mut self.prep else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        if run.look() == prepare::Look::Going {
            return;
        }
        let Some(run) = self.prep.take() else { return };
        self.read_shaders();
        self.cache_mb = None;
        match run.state.phase {
            prepare::Phase::Done => {
                let made = paths::thousands(run.state.made, self.lang.marks().0);
                self.note(fmt(self.t("prep_done"), &[&made, &duration(run.state.ms)]), Vec::new());
                if run.then_play {
                    self.play_as(ctx, play::Mode::Prepared);
                }
            }
            _ if run.stopping() => self.note(self.t("prep_stopped"), Vec::new()),
            _ => self.say(self.t("prep_ended"), Kind::Error),
        }
    }

    /// The shaders kept on disk read again, on a thread of their own.
    fn read_shaders(&mut self) {
        if self.shaders_rx.is_some() {
            return;
        }
        let Some(l) = self.root.layer.clone() else { return };
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(library::shaders(&l));
        });
        self.shaders_rx = Some(rx);
    }

    /// The shaders' lines: what is ready, the last preparation, and a note while no list is kept.
    fn shader_lines(&self) -> Vec<(String, Color32)> {
        let Some(sh) = &self.shaders else { return vec![(self.t("sh_reading").to_owned(), c::MUTED)] };
        let mut out = Vec::new();
        if sh.pipelines == 0 {
            out.push((self.t("sh_none").to_owned(), c::WARN));
        } else {
            out.push((fmt(self.t("sh_ready"), &[&paths::thousands(sh.pipelines, self.lang.marks().0), &paths::format_bytes(sh.bytes)]), c::GOOD));
        }
        if let Some((made, ms)) = sh.last {
            out.push((fmt(self.t("sh_last"), &[&paths::thousands(made, self.lang.marks().0), &duration(ms)]), c::MUTED));
        }
        if !sh.listed {
            out.push((self.t("sh_unlisted").to_owned(), c::MUTED));
        }
        out
    }

    /// When a Unix time was, in words ("2 h ago").
    fn ago(&self, when: i64) -> String {
        let s = (paths::unix_now() - when).max(0);
        if s < 60 {
            self.t("ago_now").to_owned()
        } else if s < 3600 {
            fmt(self.t("ago_min"), &[&(s / 60).to_string()])
        } else if s < 48 * 3600 {
            fmt(self.t("ago_h"), &[&(s / 3600).to_string()])
        } else {
            fmt(self.t("ago_d"), &[&(s / 86400).to_string()])
        }
    }

    /// AURIX 0.4.4's STOP: this folder's game closed (any game when none is this folder's), on a
    /// thread of its own: asked to close as its window's close button would, ended after 10 s.
    fn stop_game(&mut self) {
        let mut pids = self.root.layer.as_ref().map(|l| paths::game_processes_of(&l.exe)).unwrap_or_default();
        if pids.is_empty() {
            pids = paths::game_processes();
        }
        if pids.is_empty() {
            self.game_checked = None;
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(paths::stop_game(&pids, std::time::Duration::from_secs(10)));
        });
        self.stopping = Some(rx);
    }

    /// AURIX 0.4.33: the game closed as STOP does, then started as PLAY does, with what was changed meanwhile.
    fn restart_game(&mut self) {
        self.stop_game();
        self.again = self.stopping.is_some();
    }

    /// NVIDIA's shader heap for `larp.exe`: asked about while it is under 1 GB (and once more
    /// after a crash with the card stopped, where it was declined). Never blocks the start:
    /// true when it asks, the start going on from either answer.
    fn nv_heap(&mut self, layer: &crate::paths::Layer) -> bool {
        let mut again = false;
        if self.s.get("nv_heap") == "declined"
            && let Some(crash) = services::last_crash(Some(layer))
            && services::is_gpu_crash(&crash.what)
            && self.s.get("nv_heap_crash").parse::<i64>().unwrap_or(0) < crash.when
        {
            self.s.set("nv_heap_crash", crash.when.to_string());
            again = true;
        }
        if (self.s.get("nv_heap") != "ask" && !again) || !self.has_nvidia {
            return false;
        }
        let Some(mb) = services::nv_heap_mb(layer) else { return false };
        if mb >= 1024 {
            self.s.set("nv_heap", "done");
            return false;
        }
        let ask = if again { format!("{}\n\n{}", self.t("m_nv_heap_crash"), self.t("m_nv_heap")) } else { self.t("m_nv_heap").to_owned() };
        self.ask_or(ask, Kind::Info, Then::NvHeap(true), Then::NvHeap(false));
        true
    }

    // ---- background work ----

    /// F10's export (`export`) or import from here: Windows' file dialog, then `larp.exe
    /// settings` ([`play::share`]), on a thread of their own; [`App::poll`] says how it went. An
    /// import waits for the game to be closed (it writes the files the game keeps).
    fn start_share(&mut self, export: bool) {
        if self.share_rx.is_some() {
            return;
        }
        let Some(layer) = self.root.layer.clone() else { return };
        if !export && paths::game_running() {
            self.say(self.t("m_close_game"), Kind::Warning);
            return;
        }
        let game_dir = self.s.get("game_dir").trim().to_owned();
        if paths::title_id(&game_dir).is_none() {
            self.say(self.t("m_share_no_game"), Kind::Warning);
            return;
        }
        let title = self.t(if export { "t_export" } else { "t_import" });
        let lang = self.lang.of_game();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let done = paths::pick_ini(title, "aurix-settings-export.ini", export).map(|file| {
                let result = play::share(&layer, &game_dir, &file, export, lang);
                (file, result)
            });
            let _ = tx.send(done);
        });
        self.share_rx = Some((export, rx));
    }

    fn start_task(&mut self, work: Work) {
        if self.task.is_some() {
            return;
        }
        let progress: Progress = Arc::new(Mutex::new(String::new()));
        let (tx, rx) = channel();
        let p = progress.clone();
        if let Work::Update(rel) = &work {
            let (dir, rel) = (self.root.dir.clone(), rel.clone());
            std::thread::spawn(move || {
                let _ = tx.send(update::install(&dir, &rel, &p).map_err(|e| format!("{e:#}")));
            });
            self.task = Some(Task { work, progress, done: rx });
            return;
        }
        let Some(layer) = self.root.layer.clone() else { return };
        match &work {
            Work::Update(_) => {}
            Work::Deps(sets) => {
                let sets = sets.clone();
                std::thread::spawn(move || {
                    let mut lines = Vec::new();
                    for set in sets {
                        match deps::install(&layer.bin, set, &p) {
                            Ok(mut done) => lines.append(&mut done),
                            Err(e) => {
                                let _ = tx.send(Err(format!("{}{e:#}", lines.iter().map(|l| format!("{l}
")).collect::<String>())));
                                return;
                            }
                        }
                    }
                    let _ = tx.send(Ok(lines));
                });
            }
        }
        self.task = Some(Task { work, progress, done: rx });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        self.poll_prepare(ctx);
        // Every two seconds: the game ended since the last look? Then its F10 menu's changes.
        if self.game_checked.is_none_or(|t| t.elapsed().as_secs() >= 2) {
            self.game_checked = Some(std::time::Instant::now());
            // A preparation is the game's program too: not a game being played.
            // Nor is the same program asked for the card's name, as the launcher opens.
            let asking = self.hw_rx.is_some() && ctx.input(|i| i.time) < 15.0;
            let running = self.prep.is_none() && !asking && paths::game_running();
            self.live = if running { self.root.layer.as_ref().and_then(|l| perf::read_log(&l.home.join("logs").join("play.log"), 0.0, 256 << 10)) } else { None };
            if self.game_was_running && !running {
                self.read_shaders();
                // AURIX 0.4.29: F10's changes first, then the session's measure, so that its cost
                // is the settings it was played with (F10's), not the ones PLAY started it with.
                let before = self.s.clone();
                crate::live::settle(&self.s, self.root.layer.as_ref());
                let changed = play::sync_from_game(&mut self.s, self.root.layer.as_ref());
                // The game was another launcher's run: its file's upscaler is that launcher's.
                if self.adopt_unwritten {
                    self.s.set("upscaler", play::GAME_NATIVE);
                    self.adopt_unwritten = !play::write_upscaler(&self.s, self.root.layer.as_ref());
                }
                self.take_last_session();
                self.tell_from_game(&before, &changed);
            }
            self.game_was_running = running;
            // Closed to be opened again: its own changes are taken by now.
            if !running && self.stopping.is_none() && std::mem::take(&mut self.again) {
                self.play_as(ctx, play::Mode::Usual);
            }
            // launcher.ini changed by another program (a preset applied while the launcher was
            // open): its choices and the game's file taken back, so that PLAY does not write the
            // old ones over them. The preset script writes the game's file first.
            if let Some(read) = Settings::changed_on_disk(&self.root.ini(), &self.saved) {
                self.s = read.clone();
                play::sync_from_game(&mut self.s, self.root.layer.as_ref());
                self.saved = read;
            }
        }
        if let Some(rx) = &self.stopping
            && let Ok(left) = rx.try_recv()
        {
            self.stopping = None;
            // Looked at again at once: STOP goes away and F10's changes are taken back.
            self.game_checked = None;
            ctx.request_repaint();
            if !left.is_empty() {
                self.again = false;
                self.say(self.t("m_stop_stuck").to_owned(), Kind::Error);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(if self.stopping.is_some() { 250 } else { 2000 }));
        if let Some(rx) = &self.shaders_rx
            && let Ok(sh) = rx.try_recv()
        {
            self.shaders_rx = None;
            self.shaders = Some(sh);
        }
        if let Some(rx) = &self.hw_rx
            && let Ok(hw) = rx.try_recv()
        {
            self.hw = Some(hw);
            self.hw_rx = None;
            if !paths::game_running() {
                self.take_last_session();
            }
            if self.reco_pending_first {
                self.reco_pending_first = false;
                self.recommend(true);
            }
        }
        if let Check::Checking(rx) = &self.check
            && let Ok(r) = rx.try_recv()
        {
            let mine = update::version_of(paths::AURIX_VERSION);
            self.check = match r {
                Ok(Some(rel)) if mine.is_some_and(|m| rel.version > m) => Check::New(rel),
                Ok(_) => Check::Latest,
                Err(e) => Check::Failed(e),
            };
        }
        let finished = self.task.as_ref().and_then(|t| t.done.try_recv().ok());
        if let Some(result) = finished {
            let task = self.task.take();
            match (task.map(|t| t.work), result) {
                (Some(Work::Deps(_)), Err(e)) => {
                    self.say(e, Kind::Warning);
                }
                (Some(Work::Update(_)), Err(e)) => {
                    self.upd_open = false;
                    self.say(fmt(self.t("m_update_failed"), &[&e]), Kind::Warning);
                }
                (Some(Work::Update(_)), Ok(_)) => {
                    // The new launcher takes over; this one closes (and lets the folder's lock go
                    // first, so the new one does not take it for a second launcher).
                    crate::single::release();
                    let _ = std::process::Command::new(self.root.dir.join(paths::LAUNCHER_EXE)).arg("--take-over").current_dir(&self.root.dir).spawn();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                (Some(Work::Deps(_)), Ok(lines)) => {
                    self.say(fmt(self.t("m_deps_done"), &[&lines.join("\n")]), Kind::Info);
                }
                (None, _) => {}
            }
        }
        if let Some((export, rx)) = &self.share_rx
            && let Ok(done) = rx.try_recv()
        {
            let export = *export;
            self.share_rx = None;
            match done {
                // The dialog cancelled.
                None => {}
                Some((file, Ok(note))) if export => {
                    paths::show_in_folder(&file);
                    self.say(note, Kind::Info);
                }
                Some((_, Ok(note))) => {
                    // What the files now hold becomes the launcher's, so that PLAY keeps it.
                    play::sync_from_game(&mut self.s, self.root.layer.as_ref());
                    self.say(fmt(self.t("m_imported"), &[&note]), Kind::Info);
                }
                Some((_, Err(None))) => self.say(self.t("m_share_no_game"), Kind::Warning),
                Some((_, Err(Some(e)))) => self.say(fmt(self.t("m_share_failed"), &[&e]), Kind::Warning),
            }
        }
        if let Some(rx) = &self.folder_rx
            && let Ok(picked) = rx.try_recv()
        {
            self.folder_rx = None;
            if let Some(p) = picked {
                self.s.set("game_dir", p.display().to_string().trim_end_matches('\\'));
            }
        }
        if self.task.is_some() || matches!(self.check, Check::Checking(_)) || self.hw_rx.is_some() || self.folder_rx.is_some() || self.share_rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// A newer AURIX RX: its window ("Update and restart"); none known yet, a look for one.
    fn on_update(&mut self) {
        if matches!(self.check, Check::New(_)) {
            self.upd_open = true;
        } else {
            self.start_check();
        }
    }

    /// The window of a newer AURIX RX, while open: the version, what updating does, "Update
    /// and restart" (the download, installed over this folder; the new launcher then opens by
    /// itself, see [`App::poll`]) and "Not now". While it runs, its progress and no buttons.
    fn show_update(&mut self, ctx: &egui::Context) {
        if !self.upd_open || !self.dialogs.is_empty() {
            return;
        }
        let Check::New(rel) = &self.check else {
            self.upd_open = false;
            return;
        };
        let rel = rel.clone();
        let busy = self.task.as_ref().map(|t| match &t.work {
            Work::Update(_) => t.progress.lock().map(|p| p.clone()).unwrap_or_default(),
            Work::Deps(_) => String::new(),
        });
        let updating = matches!(self.task.as_ref().map(|t| &t.work), Some(Work::Update(_)));
        let game = self.game_was_running;
        let (mut go, mut later, mut notes) = (false, false, false);
        let frame = egui::Frame::new().fill(c::RAISE).stroke(Stroke::new(1.0, c::LINE)).corner_radius(CornerRadius::same(12)).inner_margin(egui::Margin::same(22));
        let shown = egui::Modal::new(egui::Id::unique("aurix_update")).frame(frame).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            let w = (ctx.content_rect().width() - 120.0).clamp(300.0, 520.0);
            ui.set_width(w);
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
                ui.painter().rect_filled(r, CornerRadius::same(9), c::ACCENT_SOFT);
                paint_text(ui, r.center(), Align2::CENTER_CENTER, "\u{E896}", icon(17.0), c::ACCENT);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(RichText::new(fmt(self.t("home_upd"), &[&rel.version_text()])).font(head_font(16.0)).color(c::TEXT));
                    ui.label(RichText::new(fmt(self.t("upd_win_have"), &[paths::AURIX_VERSION])).font(small()).color(c::MUTED));
                });
            });
            ui.add_space(14.0);
            ui.add(egui::Label::new(RichText::new(self.t("upd_win_note")).font(body()).color(c::TEXT)).wrap());
            if let Some(p) = &busy {
                ui.add_space(12.0);
                ui.label(RichText::new(fmt(self.t("upd_win_busy"), &[p.as_str()])).font(body()).color(c::MUTED));
                ui.add_space(8.0);
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                work_bar(ui, r, part_of(p));
            } else if game {
                ui.add_space(12.0);
                ui.label(RichText::new(self.t("upd_win_game")).font(body()).color(c::WARN));
            }
            ui.add_space(18.0);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 34.0), Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(busy.is_none(), |ui| {
                    later = button(ui, self.t("b_later"), false, 96.0, 32.0).clicked();
                    ui.add_space(8.0);
                    ui.add_enabled_ui(!game, |ui| {
                        go = button(ui, self.t("b_upd_restart"), true, 170.0, 32.0).clicked();
                    });
                    ui.add_space(8.0);
                    notes = button(ui, self.t("b_upd_notes"), false, 96.0, 32.0).clicked();
                });
            });
        });
        if busy.is_none() {
            if !go && !later && !notes && !game && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                go = true;
            }
            if shown.should_close() && !shown.backdrop_response.clicked() {
                later = true;
            }
        }
        if notes {
            paths::open(&format!("https://github.com/{}/releases/tag/{}", rel.repo, rel.tag));
        }
        if later && !updating {
            self.upd_open = false;
        } else if go && !updating && !game {
            self.start_task(Work::Update(rel));
        }
        if updating {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }

    /// The keys: Ctrl+1 to Ctrl+0 and Ctrl+PgUp/PgDn the pages, / or Ctrl+F the settings' search,
    /// Escape out of it. True for Enter, which is PLAY.
    fn keys(&mut self, ctx: &egui::Context) -> bool {
        use egui::Key;
        let typing = ctx.egui_wants_keyboard_input();
        let busy = egui::Popup::is_any_open(ctx) || !self.dialogs.is_empty() || self.upd_open;
        let (mut play, mut to, mut find, mut out) = (false, None, false, false);
        let n = PAGES.len();
        ctx.input(|i| {
            if i.modifiers.ctrl && !i.modifiers.alt {
                let keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9, Key::Num0];
                to = keys.iter().position(|k| i.key_pressed(*k));
                if i.key_pressed(Key::PageDown) {
                    to = Some((self.page + 1) % n);
                }
                if i.key_pressed(Key::PageUp) {
                    to = Some((self.page + n - 1) % n);
                }
                find = i.key_pressed(Key::F);
            } else if !i.modifiers.any() {
                play = i.key_pressed(Key::Enter) && !typing;
                find = i.key_pressed(Key::Slash) && !typing;
                out = i.key_pressed(Key::Escape);
            }
        });
        // (START on a pad, wherever it is on the window.)
        if busy {
            return false;
        }
        if let Some(p) = to {
            self.go(p);
        }
        if find {
            if !(P_SETTINGS.0..=P_SETTINGS.1).contains(&self.page) {
                self.go(P_SETTINGS.0);
            }
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique("find")));
            // The slash itself is not typed into it.
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(t) if t == "/")));
        }
        if out {
            self.find.clear();
            self.find_changed = false;
        }
        play && self.task.is_none() && self.folder_rx.is_none() && self.prep.is_none()
    }
}

/// Milliseconds as seconds or minutes ("45 s", "3 min 20 s").
fn duration(ms: u64) -> String {
    let s = (ms + 500) / 1000;
    if s < 90 { format!("{s} s") } else { format!("{} min {} s", s / 60, s % 60) }
}

// ---- the performance panel (AURIX 0.4.1) ----

impl App {
    /// A number with the language's decimal mark.
    fn dec(&self, v: f64, digits: usize) -> String {
        self.num(&format!("{v:.digits$}"))
    }

    fn screen(&self) -> (u32, u32) {
        self.hw.as_ref().map_or((1920, 1080), |h| (h.screen_w, h.screen_h))
    }

    /// AURIX 0.4.34: whether the card has ray tracing for the game's own (the cards with mesh
    /// shaders: RX 6000 and later, RTX, Arc; the game checks the card's tier itself). Not known
    /// yet: no.
    fn has_ray_tracing(&self) -> bool {
        self.hw.as_ref().is_some_and(|h| system::ray_tracing_card(&h.gpu))
    }

    /// The last session's frame rate, from the layer's log, kept in `perf_last` with the cost of
    /// the settings it was played with (once per log; a session under a minute is not kept).
    fn take_last_session(&mut self) {
        let (Some(layer), Some(hw)) = (self.root.layer.as_ref(), self.hw.as_ref()) else { return };
        let log = layer.home.join("logs").join("play.log");
        let Some(stamp) = std::fs::metadata(&log).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()) else {
            return;
        };
        let known = perf::Last::from_text(self.s.get("perf_last"));
        if known.as_ref().is_some_and(|l| l.stamp == stamp) {
            return;
        }
        let Some(m) = perf::read_log(&log, perf::WARMUP_S, 8 << 20) else { return };
        if m.seconds < 60.0 || m.fps <= 0.0 {
            return;
        }
        let cost = perf::cost(&self.s, (hw.screen_w, hw.screen_h), self.threads);
        let dropped = perf::textures_dropped(&log);
        let last = perf::Last { fps: m.fps, low: m.low, minutes: m.seconds / 60.0, cost, gpu: hw.gpu.clone(), stamp, dropped };
        self.s.set("perf_last", last.to_text());
    }

    /// AURIX 0.4.29: the choices the F10 menu changed in the game that ended, now the launcher's
    /// (`changed`, from [`play::sync_from_game`]; `before`, the launcher's until then), said in a
    /// note: a mode changed in F10 came back as the launcher's at its next open without a word,
    /// and its estimate and video memory looked like the same settings gone wrong.
    fn tell_from_game(&mut self, before: &Settings, changed: &[&'static str]) {
        // The page's title of each choice F10 changes (the same as its row's).
        fn title(key: &str) -> &str {
            match key {
                "language" => "game_language",
                "frame_rate" => "rate",
                "frame_generation" => "framegen",
                "texture_detail" => "texture",
                "stream_budget" => "budget",
                "crowd_density" => "crowd",
                "traffic_density" => "traffic",
                "anti_lag" => "antilag",
                "window_mode" => "window",
                "ds_triggers" => "triggers",
                "mouse_sens" => "sens",
                "invert_y" => "invert",
                "perf_panel" => "perf",
                other => other,
            }
        }
        if changed.is_empty() {
            return;
        }
        let lines: Vec<String> = changed
            .iter()
            .map(|&k| format!("• {}: {} → {}", self.t(title(k)), self.label_of(k, before.get(k)), self.label_of(k, self.s.get(k))))
            .collect();
        self.say(fmt(self.t("m_from_game"), &[&lines.join("\n")]), Kind::Info);
    }
}

impl eframe::App for App {
    /// The frame's colour where the page's rounded corner leaves the window bare.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // AURIX 0.4.31: the opening card's corners show the desktop.
        if self.glass || (self.transparent && !self.splash_done) { [0.0; 4] } else { c::FRAME.to_normalized_gamma_f32() }
    }

    /// AURIX 0.4.32: what a pad did, as the keys it stands for.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.pad_input(ctx, raw_input);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

impl App {
    /// A frame of the window.
    fn draw(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.first_frames(&ctx);
        self.keep_glass(&ctx);
        self.poll(&ctx);
        if self.splash(&ctx) {
            return;
        }
        self.screenshot(&ctx);
        // The chosen language's own letters first (the same sign is drawn differently in Chinese
        // and in Japanese), the others' only while the list shows their names.
        let mut letters: Vec<Lang> = Some(self.lang).filter(|l| l.asian()).into_iter().collect();
        if std::mem::take(&mut self.lang_open) {
            letters.extend([Lang::Zh, Lang::Ja, Lang::Ko].into_iter().filter(|l| *l != self.lang));
        }
        if letters != self.letters {
            fonts(&ctx, &letters);
            self.letters = letters;
            ctx.request_repaint();
        }
        if self.mode_screen(ui, &ctx) {
            // The window takes another size: the dark until it has it.
            ctx.request_repaint();
        } else if !self.draw_pad_version(ui, &ctx) {
            if self.cover {
                self.draw_cover(ui, &ctx);
            } else {
                self.draw_pages(ui, &ctx);
            }
        }
        self.show_toast(&ctx);
        if !self.mode_full() {
            self.title_bar(&ctx);
        }
        self.shape(&ctx);
        self.show_update(&ctx);
        if let Some(then) = self.show_dialog(&ctx) {
            self.run(then, &ctx);
            ctx.request_repaint();
        }
        self.pad_after(&ctx);
        if self.s != self.saved {
            if self.game_was_running {
                self.to_game.changed(&self.saved);
            }
            let _ = self.s.save(&self.root.ini());
            self.saved = self.s.clone();
        }
        self.with_the_game(&ctx);
    }

    /// AURIX 0.4.32: while the game runs, what is changed here goes to it, and what F10 changed
    /// there shows here as the window comes to the front.
    fn with_the_game(&mut self, ctx: &egui::Context) {
        let front = ctx.input(|i| i.focused);
        let came = front && !std::mem::replace(&mut self.was_front, front);
        if !self.game_was_running {
            self.to_game = Default::default();
            return;
        }
        if let Some(told) = self.to_game.step(&self.s, self.root.layer.as_ref()) {
            // (Not over a note whose button puts choices back.)
            if self.toast.as_ref().is_none_or(|t| t.undo.is_empty()) {
                self.note(self.t(if told == crate::live::Told::Now { "live_now" } else { "live_next" }), Vec::new());
                ctx.request_repaint();
            }
        }
        if !self.to_game.idle() {
            ctx.request_repaint_after(crate::live::STILL / 2);
        } else if came && !self.adopt_unwritten && !play::sync_from_game(&mut self.s, self.root.layer.as_ref()).is_empty() {
            let _ = self.s.save(&self.root.ini());
            self.saved = self.s.clone();
            ctx.request_repaint();
        }
    }

    /// The usual version: the rail, the page and the footer.
    fn draw_pages(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let whole = ui.max_rect();
        let enter = self.keys(ctx) && !self.pad_version();
        if self.page_at == f64::INFINITY {
            self.page_at = ui.input(|i| i.time);
        }
        let (frame, page_fill) = if self.glass { self.glass_fill() } else { (c::FRAME, c::PAGE) };
        egui::Panel::bottom("footer").exact_size(FOOTER_H).show_separator_line(false).frame(egui::Frame::new().fill(frame)).show(ui, |ui| self.footer(ui, ctx));
        egui::Panel::left("rail").exact_size(RAIL_W).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(frame)).show(ui, |ui| self.rail(ui));
        egui::Panel::top("gap").exact_size(chrome::BAR_H).show_separator_line(false).frame(egui::Frame::new().fill(frame)).show(ui, |_| {});
        // AURIX 0.4.32: what the page's rounded corner leaves is the frame's (a see-through window showed the desktop there).
        const ROUND: f32 = 14.0;
        let corner = pos2(whole.left() + RAIL_W, whole.top() + chrome::BAR_H);
        let mut wedge = egui::Mesh::default();
        wedge.colored_vertex(corner, frame);
        for n in 0..=12u32 {
            let a = std::f32::consts::FRAC_PI_2 * n as f32 / 12.0;
            // (Half a point under the page's smooth edge.)
            wedge.colored_vertex(corner + vec2(ROUND - (ROUND - 0.5) * a.cos(), ROUND - (ROUND - 0.5) * a.sin()), frame);
            if n > 0 {
                wedge.add_triangle(0, n, n + 1);
            }
        }
        ui.painter().add(wedge);
        let page = egui::Frame::new().fill(page_fill).corner_radius(CornerRadius { nw: ROUND as u8, ne: 0, sw: 0, se: 0 });
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            // Each page keeps where it was scrolled to; the search has its own place.
            let place = if self.filtering() { PAGES.len() } else { self.page };
            let mut area = egui::ScrollArea::vertical().id_salt(("page", place)).auto_shrink([false, false]);
            if let Some(s) = self.shot.as_ref().filter(|s| s.scroll > 0.0) {
                area = area.vertical_scroll_offset(s.scroll);
            }
            area.show(ui, |ui| {
                // The page comes in: a fifth of a second, from a little below.
                let t = self.entered(ui, 0.2);
                ui.set_opacity(t);
                egui::Frame::new().inner_margin(egui::Margin { left: 36, right: 32, top: 24, bottom: 28 }).show(ui, |ui| {
                    ui.set_width((ui.available_width()).clamp(360.0, 920.0));
                    ui.add_space(8.0 * (1.0 - t));
                    self.page_head(ui);
                    match self.page {
                        0 => self.page_game(ui),
                        P_SAVES => self.page_saves(ui),
                        P_MODS => self.page_mods(ui),
                        P_LOGS => self.page_logs(ui, ctx),
                        P_TOOLS => self.page_tools(ui),
                        _ if self.filtering() => self.page_found(ui, ctx),
                        p => self.settings_page(ui, ctx, p),
                    }
                });
            });
        });
        self.s.set("last_tab", PAGES[self.page].0);
        if enter && self.root.layer.is_some() {
            self.play_as(ctx, play::Mode::Usual);
        }
        // The version for a pad is coming: its card over all of this.
        if self.pad_version() {
            let now = ui.input(|i| i.time);
            self.presentation(ui, whole, whole.min, now);
        }
    }
}

/// The window's icon: AURIX's symbol in white over red on a dark rounded square (64 x 64, raw
/// RGBA in `assets/icon64.rgba`); `assets/aurix.ico` is the same for the executable, its smallest
/// sizes drawn with a larger symbol.
pub fn window_icon() -> egui::IconData {
    let rgba = include_bytes!("../assets/icon64.rgba").to_vec();
    egui::IconData { rgba, width: 64, height: 64 }
}

/// `--screenshot <file>`: a picture of the window once it has settled, written as the raw pixels
/// (two little-endian u32, width and height, then RGBA) for the AURIX kit's previews; then the
/// window closes. The launcher runs as it always does otherwise.
pub struct Shot {
    pub file: PathBuf,
    /// Seconds before it is taken, and what is done first: `menu`, `lang`, `prepare`,
    /// `prepare play`, `find <text>`, `changed`.
    pub wait: f64,
    pub act: String,
    /// How far down the page is.
    pub scroll: f32,
    asked: bool,
    done: Arc<std::sync::atomic::AtomicBool>,
}

impl Shot {
    pub fn new(file: PathBuf) -> Shot {
        Shot { file, wait: 1.0, act: String::new(), scroll: 0.0, asked: false, done: Arc::new(std::sync::atomic::AtomicBool::new(false)) }
    }
}

impl App {
    /// AURIX 0.4.32: the blur behind the window as `glass` says, from the frame after the opening card on. It is set again as
    /// the window comes to the front, back from the taskbar or to another size (Windows can lose it there, and the page
    /// was then drawn over plain black), and tried again where it was refused.
    fn keep_glass(&mut self, ctx: &egui::Context) {
        if !self.transparent || !self.splash_done || self.frames < 2 || self.mode_turning() {
            return;
        }
        let now = ctx.input(|i| i.time);
        let want = self.s.on("glass");
        let is = ctx.input(|i| {
            let v = i.viewport();
            [i.focused, v.maximized == Some(true), v.minimized == Some(true), self.mode_full()]
        });
        let moved = self.glass_at.0 != Some(is);
        if !moved && (want == self.glass || now < self.glass_at.1) {
            return;
        }
        self.glass_at = (Some(is), now + 1.0);
        let was = self.glass;
        self.glass = want && glass_behind();
        if !want && was {
            accent(0, 0, 0);
        }
        if want && self.mode_full() {
            past_the_screen();
        }
        if want && !self.glass {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        } else if was != self.glass {
            ctx.request_repaint();
        }
    }

    /// The see-through window's frame and page: `glass_see` in a hundred of what is behind shows.
    fn glass_fill(&self) -> (Color32, Color32) {
        let see = self.s.get("glass_see").parse::<f32>().unwrap_or(20.0).clamp(0.0, 90.0) / 100.0;
        let of = |rgb: [f32; 3], k: f32| {
            let [r, g, b] = rgb.map(|v| (v * k).round() as u8);
            Color32::from_rgba_premultiplied(r, g, b, (255.0 * k).round() as u8)
        };
        (of([31.0, 31.0, 35.0], 1.0 - see), of([18.0, 18.0, 21.0], 1.0 - see * 0.85))
    }

    /// Started for a pad: its version is there after the opening card.
    pub fn with_pad(mut self, asked: bool) -> App {
        self.pad.come = asked.then(std::time::Instant::now);
        self
    }

    /// The window was made see-through: its background drawn so once the blur is set.
    pub fn with_glass(mut self, transparent: bool) -> App {
        self.transparent = transparent;
        self
    }

    /// AURIX 0.4.31: the window's size after the opening card.
    pub fn with_full_size(mut self, size: [f32; 2]) -> App {
        self.full_size = size;
        self
    }

    pub fn with_shot(mut self, shot: Option<Shot>) -> App {
        self.shot = shot;
        self
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else { return };
        ctx.request_repaint();
        if shot.done.load(std::sync::atomic::Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // Past the first frames' work (fonts, the hardware's answer, the dialogs' check).
        let act = if self.frames >= 20 { std::mem::take(&mut shot.act) } else { String::new() };
        let soon = shot.asked || self.frames < 30 || ctx.input(|i| i.time) < shot.wait;
        match act.split_once(' ').unwrap_or((act.as_str(), "")) {
            ("menu", _) => self.menu_ask = true,
            ("lang", _) => self.lang_ask = true,
            ("prepare", then) => self.prepare(ctx, then == "play"),
            ("find", text) => text.clone_into(&mut self.find),
            ("changed", _) => self.find_changed = true,
            _ => {}
        }
        let Some(shot) = &mut self.shot else { return };
        if soon {
            return;
        }
        shot.asked = true;
        let (file, done) = (shot.file.clone(), shot.done.clone());
        ctx.request_screenshot(move |image| {
            let [w, h] = image.resolution();
            let mut bytes = Vec::with_capacity(8 + w * h * 4);
            bytes.extend_from_slice(&(w as u32).to_le_bytes());
            bytes.extend_from_slice(&(h as u32).to_le_bytes());
            for p in image.pixels() {
                bytes.extend_from_slice(&p.to_array());
            }
            let _ = std::fs::write(&file, bytes);
            done.store(true, std::sync::atomic::Ordering::SeqCst);
        });
    }
}
