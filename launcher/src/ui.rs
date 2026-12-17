//! The window: the header (name, version, status, language), the pages on the left (Game,
//! Display, Quality, Controls, Advanced, Saves, Mods, Logs, System), the footer (PLAY and its menu), as
//! `launcher.ps1` drew them, and the work behind them (the base's release check, the downloads)
//! on threads of their own so that the window is never held.
//!
//! AURIX RX's look (v0.3): a graphite frame (the rail on the left, the footer with PLAY) around a
//! lighter page, a store-like banner on the game page and an AMD-red accent. Updates come from
//! the project's own GitHub releases (`update.rs`).

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use eframe::egui::{self, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Layout, Rect, RichText, Sense, Stroke, StrokeKind, pos2, vec2};

use crate::paths::{self, Ask, GameExe, Kind, Root};
use crate::settings::Settings;
use crate::system::{self, Hardware, RES_SIZES};
use crate::texts::{Lang, fmt, text};
use crate::update::{self, Progress, Release};
use crate::{deps, library, perf, play, services};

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
    /// The see-through look (AURIX 0.4.5), over the blur of what is behind the window: a grey
    /// frame and a page a step darker, as AMD's own panel (premultiplied).
    pub const GLASS_FRAME: Color32 = Color32::from_rgba_premultiplied(25, 25, 28, 200);
    pub const GLASS_PAGE: Color32 = Color32::from_rgba_premultiplied(15, 15, 18, 216);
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

/// Text in upper case with room between the letters (the section titles, the "by" pill).
fn spaced(s: &str, font: FontId, color: Color32, spacing: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(&s.to_uppercase(), 0.0, egui::TextFormat { font_id: font, color, extra_letter_spacing: spacing, ..Default::default() });
    job
}

/// The pages: id, text key, glyph, the key of the line under its title. AURIX 0.4.6: Saves,
/// Mods and Logs; the rail groups the settings (1 to 4) and the rest (5 on).
const PAGES: [(&str, &str, char, &str); 9] = [
    ("game", "tab_game", '\u{E7FC}', "meta_game"),
    ("display", "tab_display", '\u{E7F4}', "meta_display"),
    ("quality", "tab_quality", '\u{E91B}', "meta_quality"),
    ("controls", "tab_controls", '\u{E962}', "meta_controls"),
    ("advanced", "tab_advanced", '\u{E9E9}', "meta_advanced"),
    ("saves", "tab_saves", '\u{E74E}', "meta_saves"),
    ("mods", "tab_mods", '\u{EA86}', "meta_mods"),
    ("logs", "tab_logs", '\u{E9D9}', "meta_logs"),
    ("tools", "tab_tools", '\u{E90F}', "meta_tools"),
];
const P_ADVANCED: usize = 4;
const P_SAVES: usize = 5;
const P_MODS: usize = 6;
const P_LOGS: usize = 7;
/// The rail's group titles: before which page, and the text key.
const RAIL_GROUPS: [(usize, &str); 2] = [(1, "rail_settings"), (P_SAVES, "rail_more")];

/// The rail's width and the footer's height.
const RAIL_W: f32 = 224.0;
const FOOTER_H: f32 = 72.0;

/// The system fonts the launcher draws with (Segoe UI, its bold, black and black italic,
/// Segoe's icons), egui's own where one is missing.
pub fn fonts(ctx: &egui::Context) {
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
    let fallback: Vec<String> = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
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
        done: bool,
    }
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: `found` is the `Found` below, alive for the enumeration.
        let found = unsafe { &mut *(found as *mut Found) };
        // SAFETY: a window of this thread; the policy outlives the call.
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                // 3: ACCENT_ENABLE_BLURBEHIND (the acrylic one, 4, lags when the window is dragged).
                let mut policy = AccentPolicy { state: 3, flags: 0, gradient: 0, animation: 0 };
                // 19: WCA_ACCENT_POLICY.
                let mut a = Attribute { kind: 19, data: (&raw mut policy).cast(), size: std::mem::size_of::<AccentPolicy>() };
                if (found.set)(hwnd, &mut a) != 0 {
                    found.done = true;
                }
            }
        }
        1
    }
    let mut found = Found { set, done: false };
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
    hw_rx: Option<Receiver<Hardware>>,
    page: usize,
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
    game_checked: Option<std::time::Instant>,
    /// AURIX 0.4.4: STOP pressed, the game closing on a thread of its own: the processes that
    /// could not be ended.
    stopping: Option<Receiver<Vec<u32>>>,
    /// AURIX's preset adopted from the LumeGX launcher's (`extra`) and the game's file not yet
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
    /// A "prepare shaders only" run is under way: its end is told.
    prep_running: bool,
    /// The shaders kept on disk, read on a thread of their own, and whether the end of a
    /// preparation waits on the next reading to be told.
    shaders: Option<library::Shaders>,
    shaders_rx: Option<Receiver<library::Shaders>>,
    prep_report: bool,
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
    previous: bool,
}

impl App {
    pub fn new(root: Root, lang_arg: Option<String>, page_arg: Option<usize>) -> App {
        let first_open = !root.ini().is_file();
        let loaded = Settings::load(&root.ini());
        // What the F10 menu changed in the game's files since the last PLAY (saved as the
        // launcher's own at the first frame: `saved` is the file as it was).
        let mut s = loaded.clone();
        play::sync_from_game(&mut s, root.layer.as_ref());
        // AURIX's preset as the LumeGX launcher ran it, made AURIX's own choice; the game's file
        // written to match at once (or when the game that runs ends), so that its `fsr` is not
        // taken back as an F10 choice.
        let adopted = s.adopt_lumegx_preset();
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
            game_checked: None,
            stopping: None,
            adopt_unwritten,
            s,
            lang,
            has_nvidia: system::has_nvidia(),
            hw: None,
            transparent: false,
            glass: false,
            hw_rx: Some(rx),
            page,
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
            prep_running: false,
            shaders: None,
            shaders_rx,
            prep_report: false,
            log: LogView { follow: true, ..Default::default() },
            saves_seen: None,
            mods_seen: None,
            root,
        }
    }

    fn lang_of(code: &str) -> Lang {
        match code {
            "pt" => Lang::Pt,
            "en" => Lang::En,
            _ => {
                use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
                // SAFETY: a plain query.
                let id = unsafe { GetUserDefaultUILanguage() };
                if id & 0x3ff == 0x16 { Lang::Pt } else { Lang::En }
            }
        }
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
        if self.lang == Lang::Pt { v.replace('.', ",") } else { v.to_owned() }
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
            if self.transparent {
                self.glass = glass_behind();
            }
            update::tidy(&self.root);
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
            "window_mode" => vec![("borderless".into(), t("v_borderless")), ("fullscreen".into(), t("v_fullscreen")), ("windowed".into(), t("v_windowed"))],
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
            "upscaler" => {
                let mut v = Vec::new();
                // HelixSR's DLSS on cards without NVIDIA's: the same modes, marked as its.
                let helixsr = !self.has_nvidia && play::helixsr_dll(self.root.layer.as_ref()).is_some();
                if self.has_nvidia || helixsr {
                    for m in ["native", "quality", "balanced", "performance"] {
                        let key = format!("v_dlss_{m}");
                        let text = self.t(&key).to_owned();
                        // HelixSR's native (DLAA) cost 300 to 400 ms a frame on the RX 5700 XT: said so.
                        let label = match (helixsr, m) {
                            (true, "native") => format!("{text} (HelixSR, {})", self.t("v_very_slow")),
                            (true, _) => format!("{text} (HelixSR)"),
                            _ => text,
                        };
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
            "sharpening" => {
                let mut v = vec![("default".to_owned(), t("v_sharp_default")), ("off".to_owned(), t("v_off_f"))];
                for x in ["0.2", "0.4", "0.6", "0.8"] {
                    v.push((x.to_owned(), self.num(x)));
                }
                v.push(("1".to_owned(), format!("1 ({})", t("v_max"))));
                v
            }
            "frame_generation" => {
                let mut v = vec![
                    ("off".to_owned(), t("v_off_f")),
                    ("fsr 2x".to_owned(), "FSR 2×".to_owned()),
                ];
                for n in ["2", "3", "4"] {
                    v.push((format!("mvfg {n}x"), format!("MVFG {n}×")));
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
                ("darner".into(), t("v_kb_darner")),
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
                    self.page = 0;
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
            self.page = 0;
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
            Ok(()) => {
                // PLAY wrote the game's files.
                self.adopt_unwritten = false;
                if mode == play::Mode::PrepareOnly {
                    // The launcher stays open to tell when the shaders are made.
                    self.prep_running = true;
                    self.say(self.t("prep_started"), Kind::Info);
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
            out.push((fmt(self.t("sh_ready"), &[&thousands(sh.pipelines), &paths::format_bytes(sh.bytes)]), c::GOOD));
        }
        if let Some((made, ms)) = sh.last {
            out.push((fmt(self.t("sh_last"), &[&thousands(made), &duration(ms)]), c::MUTED));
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
        let lang = match self.lang {
            Lang::Pt => "pt-BR",
            Lang::En => "en",
        };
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
        // Every two seconds: the game ended since the last look? Then its F10 menu's changes.
        if self.game_checked.is_none_or(|t| t.elapsed().as_secs() >= 2) {
            self.game_checked = Some(std::time::Instant::now());
            let running = paths::game_running();
            self.live = if running { self.root.layer.as_ref().and_then(|l| perf::read_log(&l.home.join("logs").join("play.log"), 0.0, 256 << 10)) } else { None };
            if self.game_was_running && !running {
                // AURIX 0.4.6: the shaders read again; a preparation's end told once read.
                if std::mem::take(&mut self.prep_running) {
                    self.prep_report = true;
                }
                self.read_shaders();
                self.take_last_session();
                play::sync_from_game(&mut self.s, self.root.layer.as_ref());
                // The game was another launcher's run: its file's upscaler is that launcher's.
                if self.adopt_unwritten {
                    self.s.set("upscaler", play::GAME_NATIVE);
                    self.adopt_unwritten = !play::write_upscaler(&self.s, self.root.layer.as_ref());
                }
            }
            self.game_was_running = running;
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
            if !left.is_empty() {
                self.say(self.t("m_stop_stuck").to_owned(), Kind::Error);
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(if self.stopping.is_some() { 250 } else { 2000 }));
        if let Some(rx) = &self.shaders_rx
            && let Ok(sh) = rx.try_recv()
        {
            self.shaders_rx = None;
            if std::mem::take(&mut self.prep_report) {
                let msg = match sh.last.filter(|_| sh.last_newest) {
                    Some((made, ms)) => fmt(self.t("prep_done"), &[&thousands(made), &duration(ms)]),
                    None => self.t("prep_ended").to_owned(),
                };
                self.say(msg, Kind::Info);
            }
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
                    // The new launcher takes over; this one closes.
                    let _ = std::process::Command::new(self.root.dir.join(paths::LAUNCHER_EXE)).current_dir(&self.root.dir).spawn();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                (Some(Work::Deps(_)), Ok(lines)) => {
                    self.say(fmt(self.t("m_deps_done"), &[&lines.join("
")]), Kind::Info);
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
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(14.0).color(c::ACCENT));
                    ui.add_space(6.0);
                    ui.label(RichText::new(fmt(self.t("upd_win_busy"), &[p.as_str()])).font(body()).color(c::MUTED));
                });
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
            if !go && !game && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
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

    fn keys(&mut self, ctx: &egui::Context) -> bool {
        let mut play = false;
        ctx.input(|i| {
            if i.modifiers.ctrl && !i.modifiers.alt {
                let keys = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5, egui::Key::Num6, egui::Key::Num7, egui::Key::Num8, egui::Key::Num9];
                for (n, k) in keys.iter().enumerate() {
                    if i.key_pressed(*k) {
                        self.page = n;
                    }
                }
                if i.key_pressed(egui::Key::PageDown) {
                    self.page = (self.page + 1) % PAGES.len();
                }
                if i.key_pressed(egui::Key::PageUp) {
                    self.page = (self.page + PAGES.len() - 1) % PAGES.len();
                }
            } else if i.key_pressed(egui::Key::Enter) && !i.modifiers.any() {
                play = true;
            }
        });
        play && !egui::Popup::is_any_open(ctx) && self.task.is_none() && self.dialogs.is_empty() && self.folder_rx.is_none()
    }
}

// ---- widgets ----

fn paint_text(ui: &egui::Ui, pos: egui::Pos2, anchor: Align2, s: &str, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos, anchor, s, font, color)
}

/// A section title: upper case, spaced, subtle, a hairline under it.
fn head(ui: &mut egui::Ui, s: &str, first: bool) {
    ui.add_space(if first { 2.0 } else { 26.0 });
    ui.horizontal(|ui| {
        // The accent's mark before each section's name.
        let (mark, _) = ui.allocate_exact_size(vec2(3.0, 14.0), Sense::hover());
        ui.painter().rect_filled(mark, CornerRadius::same(2), c::ACCENT);
        ui.add_space(5.0);
        ui.label(spaced(s, head_font(11.5), c::MUTED, 1.1));
    });
    ui.add_space(6.0);
    let y = ui.cursor().top();
    ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, c::LINE));
    ui.add_space(1.0);
}

/// A row: the name and its note on the left, the control on the right, a hairline under it.
fn card(ui: &mut egui::Ui, title: &str, note: &str, enabled: bool, control: impl FnOnce(&mut egui::Ui)) {
    let r = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(2, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(38.0);
            egui::Sides::new().shrink_left().spacing(28.0).show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        if note.is_empty() {
                            // A name alone, level with the control.
                            ui.add_space(8.0);
                        }
                        ui.label(RichText::new(title).font(title_font()).color(if enabled { c::TEXT } else { c::SUBTLE }));
                        if !note.is_empty() {
                            ui.add(egui::Label::new(RichText::new(note).font(desc()).color(c::NOTE)).wrap());
                        }
                    });
                },
                |ui| {
                    ui.add_enabled_ui(enabled, control);
                },
            );
        })
        .response
        .rect;
    ui.painter().hline(ui.max_rect().x_range(), r.bottom() + 0.5, Stroke::new(1.0, c::LINE));
    ui.add_space(1.0);
}

/// An on/off switch (42 x 24) with "On"/"Off" beside it; true when it changed.
fn toggle(ui: &mut egui::Ui, value: &mut bool, on: &str, off: &str) -> bool {
    let enabled = ui.is_enabled();
    let word = if *value { on } else { off };
    let word_w = ui.fonts_mut(|f| f.layout_no_wrap(on.to_owned(), strong(), c::TEXT).size().x.max(f.layout_no_wrap(off.to_owned(), strong(), c::TEXT).size().x));
    let (rect, resp) = ui.allocate_exact_size(vec2(42.0 + 12.0 + word_w + 4.0, 32.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *value = !*value;
        changed = true;
    }
    let hover = enabled && resp.hovered();
    let sw = Rect::from_min_size(pos2(rect.right() - 42.0, rect.center().y - 12.0), vec2(42.0, 24.0));
    switch_track(ui, sw, *value, enabled, hover);
    let color = if !enabled {
        c::SUBTLE
    } else if *value {
        c::TEXT
    } else {
        c::MUTED
    };
    paint_text(ui, pos2(sw.left() - 12.0, rect.center().y), Align2::RIGHT_CENTER, word, strong(), color);
    if resp.has_focus() {
        ui.painter().rect_stroke(sw.expand(3.0), CornerRadius::same(15), Stroke::new(2.0, c::ACCENT), StrokeKind::Outside);
    }
    changed
}

/// The switch itself: the accent's track and a white knob when on, a raised track when off.
fn switch_track(ui: &egui::Ui, sw: Rect, on: bool, enabled: bool, hover: bool) {
    let p = ui.painter();
    let track = match (enabled, on, hover) {
        (false, _, _) => c::RAISE,
        (true, true, false) => c::ACCENT,
        (true, true, true) => c::ACCENT_HOVER,
        (true, false, false) => c::RAISE_HI,
        (true, false, true) => Color32::from_rgb(52, 63, 58),
    };
    p.rect_filled(sw, CornerRadius::same(12), track);
    let d = 18.0;
    let x = if on { sw.right() - 3.0 - d } else { sw.left() + 3.0 };
    let knob = if !enabled {
        c::SUBTLE
    } else if on {
        c::WHITE
    } else if hover {
        c::TEXT
    } else {
        c::MUTED
    };
    p.circle_filled(pos2(x + d / 2.0, sw.center().y + 0.6), d / 2.0, Color32::from_black_alpha(60));
    p.circle_filled(pos2(x + d / 2.0, sw.center().y), d / 2.0, knob);
}

/// A list of choices (`width` wide); true when it changed.
fn picker(ui: &mut egui::Ui, id: &str, values: &[String], labels: &[String], current: &mut String, width: f32) -> bool {
    let index = values.iter().position(|v| v == current).unwrap_or(0);
    let shown = labels.get(index).cloned().unwrap_or_default();
    let mut picked = index;
    egui::ComboBox::from_id_salt(id).width(width).height(420.0).selected_text(RichText::new(shown).font(strong()).color(c::TEXT)).show_ui(ui, |ui| {
        ui.spacing_mut().button_padding = vec2(10.0, 7.0);
        for (i, l) in labels.iter().enumerate() {
            ui.selectable_value(&mut picked, i, RichText::new(l).font(body()));
        }
    });
    if (picked != index || values.get(index) != Some(current)) && picked < values.len() {
        *current = values[picked].clone();
        return true;
    }
    false
}

/// What PLAY's menu was asked for: a start, or a page.
#[derive(Clone, Copy)]
enum MenuPick {
    Start(play::Mode),
    Page(usize),
}

/// A row of PLAY's menu: a glyph, a name and a line under it.
fn menu_row(ui: &mut egui::Ui, glyph: &str, title: &str, note: &str) -> egui::Response {
    let w = ui.available_width();
    let note_galley = ui.painter().layout(note.to_owned(), small(), c::MUTED, w - 50.0);
    let h = 34.0 + note_galley.size().y;
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, CornerRadius::same(6), c::RAISE_HI);
    }
    let ink = if resp.hovered() { c::ACCENT } else { c::MUTED };
    paint_text(ui, pos2(r.left() + 20.0, r.top() + 19.0), Align2::CENTER_CENTER, glyph, icon(15.0), ink);
    paint_text(ui, pos2(r.left() + 40.0, r.top() + 9.0), Align2::LEFT_TOP, title, strong(), c::TEXT);
    ui.painter().galley(pos2(r.left() + 40.0, r.top() + 28.0), note_galley, c::MUTED);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A count with its thousands apart ("23.410").
fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

/// Milliseconds as seconds or minutes ("45 s", "3 min 20 s").
fn duration(ms: u64) -> String {
    let s = (ms + 500) / 1000;
    if s < 90 { format!("{s} s") } else { format!("{} min {} s", s / 60, s % 60) }
}

/// A button, filled and borderless: the accent's (`primary`) or a raised one.
fn button(ui: &mut egui::Ui, s: &str, primary: bool, min_width: f32, height: f32) -> egui::Response {
    let enabled = ui.is_enabled();
    let f = if primary { head_font(14.0) } else { strong() };
    let galley = ui.painter().layout_no_wrap(s.to_owned(), f, Color32::PLACEHOLDER);
    let w = (galley.size().x + 32.0).max(min_width);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    let down = resp.is_pointer_button_down_on();
    let hover = resp.hovered();
    let (fill, ink) = match (enabled, primary) {
        (false, _) => (c::RAISE, c::SUBTLE),
        (true, true) => (
            if down {
                c::ACCENT_DOWN
            } else if hover {
                c::ACCENT_HOVER
            } else {
                c::ACCENT
            },
            c::ACCENT_FG,
        ),
        (true, false) => (
            if down {
                c::RAISE
            } else if hover {
                Color32::from_rgb(54, 54, 62)
            } else {
                c::RAISE_HI
            },
            c::TEXT,
        ),
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), fill);
    p.galley(rect.center() - galley.size() / 2.0, galley, ink);
    if resp.has_focus() {
        p.rect_stroke(rect.expand(2.0), CornerRadius::same(10), Stroke::new(2.0, c::ACCENT), StrokeKind::Outside);
    }
    resp
}

/// The presets as one segmented control: a well, the picked one in the accent. The index
/// clicked, if any. Each item: its label, picked, enabled, its tip.
fn segmented(ui: &mut egui::Ui, salt: &str, items: &[(String, bool, bool, String)]) -> Option<usize> {
    let f = strong();
    let widths: Vec<f32> = items.iter().map(|i| ui.painter().layout_no_wrap(i.0.clone(), f.clone(), c::TEXT).size().x + 26.0).collect();
    let total = widths.iter().sum::<f32>() + 6.0 + 2.0 * (items.len().saturating_sub(1)) as f32;
    let (outer, _) = ui.allocate_exact_size(vec2(total, 36.0), Sense::hover());
    ui.painter().rect_filled(outer, CornerRadius::same(8), c::WELL);
    let mut x = outer.left() + 3.0;
    let mut clicked = None;
    for (n, (label, picked, enabled, tip)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, outer.top() + 3.0), vec2(widths[n], 30.0));
        x += widths[n] + 2.0;
        let sense = if *enabled { Sense::click() } else { Sense::hover() };
        // Each control's own ids (`salt`): rows share their `Ui`'s id, and a repeated id keeps only the
        // last row's button of that place clickable.
        let resp = ui.interact(r, ui.make_persistent_id(("seg", salt, n)), sense);
        let p = ui.painter();
        let (fill, ink, f) = if *picked {
            (Some(c::ACCENT), c::ACCENT_FG, head_font(13.5))
        } else if !*enabled {
            (None, c::SUBTLE, strong())
        } else if resp.hovered() {
            (Some(c::RAISE), c::TEXT, strong())
        } else {
            (None, c::MUTED, strong())
        };
        if let Some(fill) = fill {
            p.rect_filled(r, CornerRadius::same(6), fill);
        }
        paint_text(ui, r.center(), Align2::CENTER_CENTER, label, f, ink);
        let resp = if tip.is_empty() { resp } else { resp.on_hover_text(tip.as_str()) };
        if resp.clicked() {
            clicked = Some(n);
        }
    }
    clicked
}

/// A note in a tinted box (`warn`: the warning's colour and glyph).
fn banner(ui: &mut egui::Ui, s: &str, warn: bool) {
    ui.add_space(8.0);
    let (tint, mark, color) = if warn { (c::WARN_SOFT, "\u{E7BA}", c::WARN) } else { (c::ACCENT_SOFT, "\u{E946}", c::ACCENT) };
    egui::Frame::new().fill(tint).corner_radius(CornerRadius::same(8)).inner_margin(egui::Margin { left: 42, right: 16, top: 11, bottom: 11 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(s).font(desc()).color(c::TEXT)).wrap());
        let r = ui.min_rect();
        paint_text(ui, pos2(r.left() - 22.0, r.top() + 8.0), Align2::CENTER_CENTER, mark, icon(14.0), color);
    });
    ui.add_space(4.0);
}

/// A row of rounded chips (text, fill, ink), left to right; those past the row's end left out.
fn chip_row(ui: &mut egui::Ui, chips: &[(String, Color32, Color32)]) {
    let w = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
    let mut x = row.left();
    for (text, fill, ink) in chips {
        let g = ui.painter().layout_no_wrap(text.clone(), small(), *ink);
        let chip = Rect::from_min_size(pos2(x, row.top() + 1.0), vec2(g.size().x + 20.0, 24.0));
        if chip.right() > row.right() {
            break;
        }
        ui.painter().rect_filled(chip, CornerRadius::same(12), *fill);
        ui.painter().galley(chip.center() - g.size() / 2.0, g, *ink);
        x = chip.right() + 8.0;
    }
}

/// A dot of a state's colour, with a soft ring around it.
fn status_dot(ui: &egui::Ui, at: egui::Pos2, color: Color32) {
    ui.painter().circle_filled(at, 7.0, color.gamma_multiply(0.18));
    ui.painter().circle_filled(at, 4.0, color);
}

impl App {
    fn toggle_card(&mut self, ui: &mut egui::Ui, key: &str, title: &str, note: &str, enabled: bool) {
        let (on, off) = (self.t("on"), self.t("off"));
        let mut v = self.s.on(key);
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            if toggle(ui, &mut v, on, off) {}
        });
        self.s.set(key, if v { "on" } else { "off" });
    }

    fn picker_card(&mut self, ui: &mut egui::Ui, key: &str, title: &str, note: &str, enabled: bool) -> bool {
        let (values, labels) = self.choices(key);
        let mut cur = self.s.get(key).to_owned();
        let mut changed = false;
        // A few short choices: one segmented control (each in view, one click), as the presets;
        // more, or longer, a list.
        let seg_w = labels.iter().map(|l| ui.painter().layout_no_wrap(l.clone(), strong(), c::TEXT).size().x + 28.0).sum::<f32>() + 6.0;
        let seg = (2..=4).contains(&values.len()) && seg_w <= ui.available_width() * 0.52;
        card(ui, self.t(title), if note.is_empty() { "" } else { self.t(note) }, enabled, |ui| {
            if seg {
                let on = ui.is_enabled();
                let items: Vec<(String, bool, bool, String)> = values.iter().zip(&labels).map(|(v, l)| (l.clone(), *v == cur, on, String::new())).collect();
                if let Some(n) = segmented(ui, key, &items)
                    && values[n] != cur
                {
                    cur = values[n].clone();
                    changed = true;
                }
            } else {
                changed = picker(ui, key, &values, &labels, &mut cur, 236.0);
            }
        });
        if changed || !values.contains(&cur) {
            // An unknown value (an older one, a DLSS choice on another card) is the first.
            if !values.contains(&cur) && !values.is_empty() {
                cur = values[0].clone();
            }
            self.s.set(key, cur);
        }
        changed
    }

    /// The rail: the wordmark (AURIX, by Pinex), the pages, the version card and the language.
    fn rail(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let x = rect.left() + 22.0;
        // The wordmark: the only slanted thing.
        let name = paint_text(ui, pos2(x - 1.0, rect.top() + 14.0), Align2::LEFT_TOP, "AURIX", display(34.0), c::TEXT);
        paint_text(ui, pos2(name.right() + 6.0, rect.top() + 14.0), Align2::LEFT_TOP, "RX", display(34.0), c::ACCENT);
        let by = ui.painter().layout_job(spaced("by Pinex", head_font(10.5), c::ACCENT_FG, 1.2));
        let pill = Rect::from_min_size(pos2(x + 1.0, name.bottom() + 4.0), vec2(by.size().x + 14.0, by.size().y + 3.0));
        ui.painter().rect_filled(pill, CornerRadius::same(4), c::ACCENT);
        ui.painter().galley(pill.center() - by.size() / 2.0 + vec2(0.6, 0.0), by, c::ACCENT_FG);
        // The pages, the settings and the rest under a small title each; on a short window
        // closer together, then without the titles, then over the version card.
        let top = pill.bottom() + 20.0;
        let lang_y = rect.bottom() - 16.0 - 34.0;
        let card_top = lang_y - 12.0 - 70.0;
        let n_pages = PAGES.len() as f32;
        let group_h = 24.0;
        let fits = |bottom: f32, groups: bool| (bottom - 8.0 - top - if groups { group_h * RAIL_GROUPS.len() as f32 } else { 0.0 }) / n_pages;
        let (step, groups, show_card) = if fits(card_top, true) >= 36.0 {
            (fits(card_top, true).min(45.0), true, true)
        } else if fits(lang_y, true) >= 34.0 {
            (fits(lang_y, true).min(45.0), true, false)
        } else {
            (fits(lang_y, false).max(28.0), false, false)
        };
        let mut y = top;
        for (n, (_, key, glyph, _)) in PAGES.iter().enumerate() {
            if groups && let Some((_, g)) = RAIL_GROUPS.iter().find(|(at, _)| *at == n) {
                let job = spaced(self.t(g), head_font(10.0), c::SUBTLE, 1.1);
                let galley = ui.painter().layout_job(job);
                ui.painter().galley(pos2(rect.left() + 24.0, y + group_h - galley.size().y - 5.0), galley, c::SUBTLE);
                y += group_h;
            }
            let r = Rect::from_min_size(pos2(rect.left() + 12.0, y), vec2(rect.width() - 24.0, step - 3.0));
            y += step;
            let resp = ui.interact(r, ui.scope_id().with(("nav", n)), Sense::click()).on_hover_text(fmt(self.t("nav_tip"), &[&format!("Ctrl+{}", n + 1)]));
            if resp.clicked() {
                self.page = n;
            }
            let sel = self.page == n;
            let hover = resp.hovered();
            let p = ui.painter();
            if sel {
                p.rect_filled(r, CornerRadius::same(8), c::RAISE);
                p.rect_filled(Rect::from_min_size(pos2(r.left(), r.center().y - 10.0), vec2(3.0, 20.0)), CornerRadius::same(2), c::ACCENT);
            } else if hover {
                p.rect_filled(r, CornerRadius::same(8), c::HOVER);
            }
            let (ink, mark) = if sel {
                (c::TEXT, c::ACCENT)
            } else if hover {
                (c::TEXT, c::TEXT)
            } else {
                (c::MUTED, c::SUBTLE)
            };
            paint_text(ui, pos2(r.left() + 24.0, r.center().y), Align2::CENTER_CENTER, &glyph.to_string(), icon(16.0), mark);
            paint_text(ui, pos2(r.left() + 46.0, r.center().y), Align2::LEFT_CENTER, self.t(key), font(14.5, "semibold"), ink);
        }
        // The language, at the bottom.
        paint_text(ui, pos2(x, lang_y + 17.0), Align2::LEFT_CENTER, self.t("lang"), strong(), c::SUBTLE);
        let mut lang_value = match self.lang {
            Lang::Pt => "pt".to_owned(),
            Lang::En => "en".to_owned(),
        };
        let langs = ["en".to_owned(), "pt".to_owned()];
        let names = ["English".to_owned(), "Português".to_owned()];
        let lang_rect = Rect::from_min_size(pos2(rect.right() - 12.0 - 118.0, lang_y), vec2(118.0, 34.0));
        let mut changed = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(lang_rect), |ui| {
            changed = picker(ui, "ui_language", &langs, &names, &mut lang_value, 102.0);
        })
        .response
        .on_hover_text(self.t("lang_tip"));
        if changed {
            self.s.set("ui_language", lang_value.as_str());
            self.lang = App::lang_of(&lang_value);
            self.lang_arg = None;
        }
        // The version card above it: AURIX's version, by Pinex, the base's (a newer one told of).
        if !show_card {
            return;
        }
        let card = Rect::from_min_size(pos2(rect.left() + 12.0, card_top), vec2(rect.width() - 24.0, 70.0));
        let newer = matches!(self.check, Check::New(_));
        let tip = if newer { self.t("ver_tip_new") } else { self.t("ver_tip") };
        let resp = ui.interact(card, ui.scope_id().with("version"), Sense::click()).on_hover_text(tip);
        if newer {
            resp.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        let (light, base, base_ink) = match &self.check {
            Check::New(r) => (c::WARN, fmt(self.t("upd_banner_click"), &[&r.version_text()]), c::WARN),
            Check::Checking(_) => (c::MUTED, self.t("upd_checking").trim().to_owned(), c::MUTED),
            _ => (c::ACCENT, fmt(self.t("ver_base"), &[paths::AURIX_VERSION]), c::MUTED),
        };
        let p = ui.painter();
        p.rect_filled(card, CornerRadius::same(8), if resp.hovered() { c::RAISE_HI } else { c::RAISE });
        status_dot(ui, pos2(card.left() + 18.0, card.top() + 19.0), light);
        let tx = card.left() + 34.0;
        paint_text(ui, pos2(tx, card.top() + 10.0), Align2::LEFT_TOP, &format!("AURIX RX v{}", paths::AURIX_VERSION), head_font(13.5), c::TEXT);
        paint_text(ui, pos2(tx, card.top() + 30.0), Align2::LEFT_TOP, "by Pinex", font(11.5, "semibold"), c::ACCENT);
        let room = card.right() - 24.0 - tx;
        let mut job = egui::text::LayoutJob::simple_singleline(base, small(), base_ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(tx, card.top() + 47.0), galley, base_ink);
        paint_text(ui, pos2(card.right() - 14.0, card.center().y), Align2::CENTER_CENTER, "\u{E76C}", icon(10.0), if resp.hovered() { c::TEXT } else { c::SUBTLE });
        if resp.clicked() {
            if newer {
                self.upd_open = true;
            } else {
                self.page = PAGES.len() - 1;
            }
        }
    }

    /// The page's title and the line under it.
    fn page_head(&self, ui: &mut egui::Ui) {
        if self.page == 0 {
            self.hero(ui);
            return;
        }
        let (_, key, _, meta) = PAGES[self.page];
        ui.label(RichText::new(self.t(key)).font(head_font(30.0)).color(c::TEXT));
        ui.add_space(2.0);
        ui.add(egui::Label::new(RichText::new(self.t(meta)).font(body()).color(c::MUTED)).wrap());
        ui.add_space(12.0);
        self.strip(ui);
        ui.add_space(16.0);
    }

    /// The chips under a page's title: the state, the card and its memory, the RAM, the screen.
    fn strip(&self, ui: &mut egui::Ui) {
        let pt = matches!(self.lang, Lang::Pt);
        let ready = self.root.layer.is_some() && self.game_state() == GameExe::Ok;
        let mut chips = vec![(
            if ready { if pt { "● Pronto para jogar" } else { "● Ready to play" } } else if pt { "● Falta configurar" } else { "● Setup needed" }.to_owned(),
            if ready { Color32::from_rgb(18, 52, 34) } else { c::WARN_SOFT },
            if ready { c::GOOD } else { c::WARN },
        )];
        if let Some(h) = &self.hw {
            let gpu = h.gpu.trim_start_matches("AMD ").trim_start_matches("NVIDIA ").trim_start_matches("Radeon ").to_owned();
            chips.push((gpu, c::RAISE, c::TEXT));
            chips.push((format!("{:.0} GB VRAM", h.vram_gb), c::RAISE, c::TEXT));
            chips.push((format!("{:.0} GB RAM", h.ram_gb), c::RAISE, c::MUTED));
            if h.screen_w > 0 {
                chips.push((format!("{} × {} · {} Hz", h.screen_w, h.screen_h, h.hz), c::RAISE, c::MUTED));
            }
        }
        chip_row(ui, &chips);
    }

    /// The game page's banner, as a store shows a game: a red-to-dark field with AMD-red
    /// slants, the name, the line under it and chips (version, card, state).
    fn hero(&self, ui: &mut egui::Ui) {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 190.0), Sense::hover());
        let p = ui.painter().with_clip_rect(r);
        let mut mesh = egui::Mesh::default();
        let (dark, deep) = (Color32::from_rgb(16, 14, 18), Color32::from_rgb(92, 10, 20));
        mesh.colored_vertex(r.left_top(), dark);
        mesh.colored_vertex(r.right_top(), deep);
        mesh.colored_vertex(r.right_bottom(), Color32::from_rgb(44, 8, 14));
        mesh.colored_vertex(r.left_bottom(), dark);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(mesh);
        // The slants on the right.
        for (i, a) in [(0.0f32, 0.55f32), (1.0, 0.35), (2.0, 0.2)] {
            let x0 = r.right() - 250.0 + i * 62.0;
            let pts = vec![pos2(x0, r.bottom()), pos2(x0 + 70.0, r.top()), pos2(x0 + 104.0, r.top()), pos2(x0 + 34.0, r.bottom())];
            p.add(egui::Shape::convex_polygon(pts, c::ACCENT.gamma_multiply(a), Stroke::NONE));
        }
        p.rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0, c::LINE), egui::StrokeKind::Inside);
        let pt = matches!(self.lang, Lang::Pt);
        let x = r.left() + 28.0;
        paint_text(ui, pos2(x, r.top() + 24.0), Align2::LEFT_TOP, if pt { "BIBLIOTECA" } else { "LIBRARY" }, head_font(11.0), c::ACCENT);
        let name = paint_text(ui, pos2(x - 1.0, r.top() + 42.0), Align2::LEFT_TOP, "AURIX", display(50.0), c::WHITE);
        paint_text(ui, pos2(name.right() + 8.0, r.top() + 42.0), Align2::LEFT_TOP, "RX", display(50.0), c::ACCENT);
        paint_text(ui, pos2(x, name.bottom() + 4.0), Align2::LEFT_TOP, self.t("subtitle"), body(), c::MUTED);
        let ready = self.root.layer.is_some();
        let chips = [
            (format!("v{}", paths::AURIX_VERSION), c::RAISE_HI, c::TEXT),
            (
                self.hw.as_ref().map_or_else(|| "RDNA 1 · RX 5700 XT".to_owned(), |h| {
                    let name = h.gpu.trim_start_matches("AMD ").trim_start_matches("NVIDIA ").to_owned();
                    format!("{name} · {:.0} GB", h.vram_gb)
                }),
                c::RAISE_HI,
                c::TEXT,
            ),
            (
                if ready { if pt { "● Pronto para jogar" } else { "● Ready to play" } } else if pt { "● Falta o bin\\aurix.exe" } else { "● bin\\aurix.exe missing" }.to_owned(),
                if ready { Color32::from_rgb(18, 52, 34) } else { c::WARN_SOFT },
                if ready { c::GOOD } else { c::WARN },
            ),
        ];
        let mut cx = x;
        for (text, fill, ink) in chips {
            let g = ui.painter().layout_no_wrap(text, small(), ink);
            let chip = Rect::from_min_size(pos2(cx, r.bottom() - 42.0), vec2(g.size().x + 20.0, 24.0));
            ui.painter().rect_filled(chip, CornerRadius::same(12), fill);
            ui.painter().galley(chip.center() - g.size() / 2.0, g, ink);
            cx = chip.right() + 8.0;
        }
        ui.add_space(20.0);
    }

    /// The footer: the state on the left, "close on play", Enter and PLAY on the right.
    fn footer(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let rect = ui.max_rect();
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, c::LINE_FRAME));
        // PLAY, bottom right.
        let play_label = self.t("play");
        // AURIX 0.4.6: PLAY is two parts, the start and, on its right, an arrow that opens the
        // other ways to start (PLAY's menu).
        const ARROW_W: f32 = 40.0;
        let main_w = (ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(16.0), c::TEXT).size().x) + 76.0).max(176.0);
        let play_w = main_w + ARROW_W;
        let play_rect = Rect::from_min_size(pos2(rect.right() - 20.0 - play_w, rect.center().y - 23.0), vec2(play_w, 46.0));
        let enabled = self.root.layer.is_some() && self.task.is_none();
        let mut clicked = false;
        let mut menu_pick: Option<MenuPick> = None;
        let shader_lines = self.shader_lines();
        let menu_texts: Vec<(&'static str, &'static str, &'static str)> = vec![
            ("\u{E768}", self.t("pm_now"), self.t("pm_now_note")),
            ("\u{E9F5}", self.t("pm_prepared"), self.t("pm_prepared_note")),
            ("\u{E896}", self.t("pm_only"), self.t("pm_only_note")),
            ("\u{E713}", self.t("pm_options"), self.t("pm_options_note")),
            ("\u{EA86}", self.t("pm_mods"), self.t("pm_mods_note")),
        ];
        let more_tip = self.t("play_more_tip");
        let mut menu_opened = false;
        ui.scope_builder(egui::UiBuilder::new().max_rect(play_rect), |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                let (whole, _) = ui.allocate_exact_size(vec2(play_w, 46.0), Sense::hover());
                let r = Rect::from_min_size(whole.min, vec2(main_w, 46.0));
                let arrow = Rect::from_min_max(pos2(r.right(), whole.top()), whole.max);
                let resp = ui.interact(r, ui.scope_id().with("play_main"), Sense::click());
                let arrow_resp = ui.interact(arrow, ui.scope_id().with("play_more"), Sense::click()).on_hover_text(more_tip);
                let on = ui.is_enabled();
                let fill = if !on {
                    c::RAISE
                } else if resp.is_pointer_button_down_on() {
                    c::ACCENT_DOWN
                } else if resp.hovered() {
                    c::ACCENT_HOVER
                } else {
                    c::ACCENT
                };
                if on {
                    // A soft light under it.
                    for (grow, alpha) in [(10.0, 10u8), (6.0, 18), (3.0, 28)] {
                        ui.painter().rect_filled(r.expand(grow), CornerRadius::same(8 + grow as u8), Color32::from_rgba_unmultiplied(237, 28, 46, alpha));
                    }
                }
                ui.painter().rect_filled(whole, CornerRadius::same(8), fill);
                let arrow_fill = if !on {
                    c::RAISE
                } else if arrow_resp.is_pointer_button_down_on() {
                    c::ACCENT_DOWN
                } else if arrow_resp.hovered() {
                    c::ACCENT_HOVER
                } else {
                    c::ACCENT
                };
                ui.painter().rect_filled(arrow, CornerRadius { nw: 0, sw: 0, ne: 8, se: 8 }, arrow_fill);
                ui.painter().vline(arrow.left(), arrow.y_range().shrink(9.0), Stroke::new(1.0, if on { c::ACCENT_DOWN } else { c::LINE }));
                let ink = if on { c::ACCENT_FG } else { c::SUBTLE };
                let ac = arrow.center();
                ui.painter().add(egui::Shape::convex_polygon(vec![pos2(ac.x - 5.0, ac.y + 3.0), pos2(ac.x + 5.0, ac.y + 3.0), pos2(ac.x, ac.y - 3.0)], ink, Stroke::NONE));
                if resp.has_focus() {
                    ui.painter().rect_stroke(r.shrink(3.0), CornerRadius::same(6), Stroke::new(1.5, c::ACCENT_FG), StrokeKind::Inside);
                }
                let popup = egui::Popup::menu(&arrow_resp).align(egui::RectAlign::TOP_END).gap(8.0).width(360.0).show(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (n, (glyph, title, note)) in menu_texts.iter().enumerate() {
                        if menu_row(ui, glyph, title, note).clicked() {
                            menu_pick = Some(match n {
                                0 => MenuPick::Start(play::Mode::Now),
                                1 => MenuPick::Start(play::Mode::Prepared),
                                2 => MenuPick::Start(play::Mode::PrepareOnly),
                                3 => MenuPick::Page(P_ADVANCED),
                                _ => MenuPick::Page(P_MODS),
                            });
                        }
                        if n == 2 {
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);
                        }
                    }
                    ui.add_space(4.0);
                    ui.separator();
                    egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 10, top: 6, bottom: 8 }).show(ui, |ui| {
                        for (line, color) in &shader_lines {
                            ui.add(egui::Label::new(RichText::new(line).font(small()).color(*color)).wrap());
                        }
                    });
                });
                menu_opened = popup.is_some();
                let tw = ui.fonts_mut(|f| f.layout_no_wrap(play_label.to_owned(), cond(16.0), c::TEXT).size().x);
                let left = r.center().x - (12.0 + 11.0 + tw) / 2.0;
                let cy = r.center().y;
                let h = 12.0 * 0.6;
                let color = if on { c::ACCENT_FG } else { c::SUBTLE };
                ui.painter().add(egui::Shape::convex_polygon(vec![pos2(left, cy - h), pos2(left + 12.0, cy), pos2(left, cy + h)], color, Stroke::NONE));
                paint_text(ui, pos2(left + 23.0, cy), Align2::LEFT_CENTER, play_label, cond(16.0), color);
                clicked = resp.on_hover_text(self.t("play_tip")).clicked();
            });
        });
        // AURIX 0.4.4: STOP, left of PLAY, only while the game runs: closes the game, not the
        // launcher.
        let mut anchor = play_rect.left();
        if self.game_was_running || self.stopping.is_some() {
            let busy = self.stopping.is_some();
            let stop_label = if busy { self.t("stopping") } else { self.t("stop") };
            let stop_w = (ui.fonts_mut(|f| f.layout_no_wrap(stop_label.to_owned(), cond(16.0), c::TEXT).size().x) + 64.0).max(140.0);
            let stop_rect = Rect::from_min_size(pos2(play_rect.left() - 12.0 - stop_w, rect.center().y - 23.0), vec2(stop_w, 46.0));
            anchor = stop_rect.left();
            let resp = ui.interact(stop_rect, ui.scope_id().with("stop"), if busy { Sense::hover() } else { Sense::click() });
            let fill = if busy {
                c::RAISE
            } else if resp.is_pointer_button_down_on() {
                c::RAISE
            } else if resp.hovered() {
                c::RAISE_HI
            } else {
                c::RAISE
            };
            ui.painter().rect_filled(stop_rect, CornerRadius::same(8), fill);
            ui.painter().rect_stroke(stop_rect, CornerRadius::same(8), Stroke::new(1.5, c::ACCENT), StrokeKind::Inside);
            let tw = ui.fonts_mut(|f| f.layout_no_wrap(stop_label.to_owned(), cond(16.0), c::TEXT).size().x);
            let left = stop_rect.center().x - (11.0 + 10.0 + tw) / 2.0;
            let cy = stop_rect.center().y;
            let color = if busy { c::SUBTLE } else { c::ACCENT_FG };
            // A square, the stop sign.
            ui.painter().rect_filled(Rect::from_min_size(pos2(left, cy - 5.5), vec2(11.0, 11.0)), CornerRadius::same(2), if busy { c::SUBTLE } else { c::ACCENT });
            paint_text(ui, pos2(left + 21.0, cy), Align2::LEFT_CENTER, stop_label, cond(16.0), color);
            if !busy && resp.on_hover_text(self.t("stop_tip")).clicked() {
                self.stop_game();
            }
        }
        // The state, bottom left (a click on "something is missing" opens Game).
        let ok = self.ok();
        let label = if ok { self.t("ready") } else { self.t("missing") };
        let label_w = ui.fonts_mut(|f| f.layout_no_wrap(label.to_owned(), strong(), c::TEXT).size().x);
        let state = Rect::from_min_size(pos2(rect.left() + 14.0, rect.center().y - 20.0), vec2(label_w + 44.0, 40.0));
        let resp = ui.interact(state, ui.scope_id().with("state"), if ok { Sense::hover() } else { Sense::click() });
        if !ok && resp.hovered() {
            ui.painter().rect_filled(state, CornerRadius::same(8), c::RAISE);
        }
        status_dot(ui, pos2(state.left() + 16.0, state.center().y), if ok { c::GOOD } else { c::WARN });
        paint_text(ui, pos2(state.left() + 32.0, state.center().y), Align2::LEFT_CENTER, label, strong(), if ok { c::MUTED } else { c::TEXT });
        if !ok && resp.on_hover_text(self.t("missing_tip")).clicked() {
            self.page = 0;
        }
        // "Close on play" and the Enter keycap, left of PLAY; dropped, in that order, when the
        // window is too narrow for them.
        let kw = ui.fonts_mut(|f| f.layout_no_wrap("Enter".to_owned(), small(), c::MUTED).size().x) + 16.0;
        let key = Rect::from_min_size(pos2(anchor - 16.0 - kw, rect.center().y - 12.0), vec2(kw, 24.0));
        let cap = self.t("close_on_play");
        let cap_w = ui.fonts_mut(|f| f.layout_no_wrap(cap.to_owned(), body(), c::TEXT).size().x);
        let toggle_w = 42.0 + 10.0 + cap_w;
        let free_left = state.right() + 24.0;
        let (show_key, tx) = if key.left() - 24.0 - toggle_w >= free_left {
            (true, key.left() - 24.0 - toggle_w)
        } else if anchor - 20.0 - toggle_w >= free_left {
            (false, anchor - 20.0 - toggle_w)
        } else {
            (false, f32::NAN)
        };
        if show_key {
            ui.painter().rect_filled(key, CornerRadius::same(6), c::RAISE);
            ui.painter().hline(key.x_range().shrink(3.0), key.bottom() - 0.5, Stroke::new(1.0, c::RAISE_HI));
            paint_text(ui, key.center(), Align2::CENTER_CENTER, "Enter", small(), c::MUTED);
        }
        let mut close = self.s.on("close_on_play");
        if tx.is_finite() {
            let tr = Rect::from_min_size(pos2(tx, rect.center().y - 16.0), vec2(toggle_w, 32.0));
            let resp = ui.interact(tr, ui.scope_id().with("close_on_play"), Sense::click());
            if resp.clicked() {
                close = !close;
            }
            let sw = Rect::from_min_size(pos2(tr.left(), tr.center().y - 12.0), vec2(42.0, 24.0));
            switch_track(ui, sw, close, true, resp.hovered());
            paint_text(ui, pos2(sw.right() + 10.0, tr.center().y), Align2::LEFT_CENTER, cap, body(), if resp.hovered() { c::TEXT } else { c::MUTED });
        }
        self.s.set("close_on_play", if close { "on" } else { "off" });
        if menu_opened && self.shaders.is_none() {
            self.read_shaders();
        }
        if clicked {
            self.play_as(ctx, play::Mode::Usual);
        }
        if let Some(mode) = menu_pick {
            match mode {
                MenuPick::Start(m) => self.play_as(ctx, m),
                MenuPick::Page(p) => self.page = p,
            }
        }
    }

    // ---- pages ----

    fn page_game(&mut self, ui: &mut egui::Ui) {
        if let Check::New(r) = &self.check {
            let title = fmt(self.t("home_upd"), &[&r.version_text()]);
            let b = fmt(self.t("b_update"), &[&r.version_text()]);
            let mut go = false;
            card(ui, &title, self.t("home_upd_note"), self.task.is_none(), |ui| {
                go = button(ui, &b, true, 120.0, 34.0).clicked();
            });
            if go {
                self.on_update();
            }
            if let Some(task) = &self.task
                && let Work::Update(_) = task.work
            {
                let p = task.progress.lock().map(|p| p.clone()).unwrap_or_default();
                banner(ui, &format!("… {p}"), false);
            }
        }
        self.perf_panel(ui);
        head(ui, self.t("grp_game"), false);
        // The game folder: its name and note, then a field and Browse.
        let mut dir = self.s.get("game_dir").to_owned();
        let mut browse = false;
        let r = egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(self.t("game_folder")).font(title_font()));
            ui.add(egui::Label::new(RichText::new(self.t("browse_desc")).font(desc()).color(c::NOTE)).wrap());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let bw = ui.fonts_mut(|f| f.layout_no_wrap(self.t("browse").to_owned(), strong(), c::TEXT).size().x) + 32.0;
                ui.add_sized(vec2(ui.available_width() - bw - 10.0, 36.0), egui::TextEdit::singleline(&mut dir).font(body()).align(Align2::LEFT_CENTER).margin(vec2(12.0, 8.0)));
                browse = button(ui, self.t("browse"), false, bw, 36.0).clicked();
            });
        });
        ui.painter().hline(ui.max_rect().x_range(), r.response.rect.bottom() + 0.5, Stroke::new(1.0, c::LINE));
        ui.add_space(1.0);
        if browse && self.folder_rx.is_none() {
            let (tx, rx) = channel();
            let (title, start) = (self.t("browse_desc"), dir.clone());
            std::thread::spawn(move || {
                let _ = tx.send(paths::pick_folder(title, &start));
            });
            self.folder_rx = Some(rx);
        }
        self.s.set("game_dir", dir.trim_end_matches('\\'));
        // The suggestion for this PC.
        let note = match &self.hw {
            Some(hw) => fmt(
                self.t("reco_note"),
                &[&hw.gpu, &format!("{:.0}", hw.vram_gb), &hw.screen_w.to_string(), &hw.screen_h.to_string(), &hw.hz.to_string(), &format!("{:.0}", hw.ram_gb)],
            ),
            None => self.t("reco_wait").to_owned(),
        };
        let mut reco = false;
        let has_hw = self.hw.is_some();
        card(ui, self.t("reco"), &note, true, |ui| {
            ui.add_enabled_ui(has_hw, |ui| reco = button(ui, self.t("b_reco"), false, 120.0, 34.0).clicked());
        });
        if reco {
            self.recommend(false);
        }
        self.picker_card(ui, "console", "console", "console_note", true);
        self.picker_card(ui, "language", "game_language", "game_language_note", true);
        self.picker_card(ui, "prompts", "prompts", "prompts_note", true);
        head(ui, self.t("grp_status"), false);
        self.status(ui);
    }

    fn status(&mut self, ui: &mut egui::Ui) {
        let layer = self.root.layer.clone();
        let l = layer.as_ref();
        if self.cache_mb.is_none() && let Some(layer) = l {
            self.cache_mb = Some(paths::folder_mb(&layer.home.join("cache")));
        }
        #[derive(Clone, Copy, PartialEq)]
        enum Dot {
            Good,
            Warn,
            Bad,
        }
        let mut rows: Vec<(&str, Dot, String, String, Option<deps::Set>)> = Vec::new();
        let found = self.t("found").to_owned();
        match l {
            Some(layer) => rows.push(("st_layer", Dot::Good, found.clone(), layer.exe.display().to_string(), None)),
            None => rows.push(("st_layer", Dot::Bad, self.t("not_found").to_owned(), String::new(), None)),
        }
        if play::has_agility(l) {
            rows.push(("st_agility", Dot::Good, found.clone(), l.map(|l| l.bin.join("D3D12").join("D3D12Core.dll").display().to_string()).unwrap_or_default(), None));
        } else {
            rows.push(("st_agility", Dot::Bad, self.t("agility_missing").to_owned(), String::new(), Some(deps::Set::Agility)));
        }
        if play::has_fsr(l) {
            rows.push(("st_fsr", Dot::Good, found.clone(), l.map(|l| l.bin.join("fsr").display().to_string()).unwrap_or_default(), None));
        } else {
            rows.push(("st_fsr", Dot::Warn, self.t("fsr_missing").to_owned(), String::new(), Some(deps::Set::Fsr)));
        }
        if self.has_nvidia {
            if play::has_dlss(l) {
                rows.push(("st_dlss", Dot::Good, found.clone(), l.map(|l| l.bin.join("dlss").display().to_string()).unwrap_or_default(), None));
            } else {
                rows.push(("st_dlss", Dot::Warn, self.t("dlss_missing").to_owned(), String::new(), Some(deps::Set::Dlss)));
            }
        } else {
            // DLSS on another card: HelixSR's, built on this PC when asked.
            match play::helixsr_dll(l) {
                Some(dll) => rows.push(("st_helixsr", Dot::Good, found.clone(), dll.display().to_string(), None)),
                None => rows.push(("st_helixsr", Dot::Warn, self.t("helixsr_missing").to_owned(), String::new(), Some(deps::Set::Helixsr))),
            }
        }
        if play::has_xess(l) && play::has_xess_sr(l) {
            rows.push(("st_xess", Dot::Good, found.clone(), l.map(|l| l.bin.join("xess").display().to_string()).unwrap_or_default(), None));
        } else {
            rows.push(("st_xess", Dot::Warn, self.t("xess_missing").to_owned(), String::new(), Some(deps::Set::Xess)));
        }
        let dir = self.s.get("game_dir").trim().to_owned();
        let game = match self.game_state() {
            GameExe::Ok => (Dot::Good, self.t("game_ok").to_owned()),
            GameExe::Empty(n) => (Dot::Bad, fmt(self.t("game_empty"), &[&paths::format_bytes(n)])),
            GameExe::Cloud => (Dot::Bad, self.t("game_cloud").to_owned()),
            GameExe::Missing => (Dot::Bad, if dir.is_empty() { self.t("game_none") } else { self.t("game_wrong") }.to_owned()),
        };
        rows.push(("st_game", game.0, game.1, dir, None));
        match (l, self.cache_mb) {
            (Some(layer), Some(mb)) => rows.push((
                "st_cache",
                Dot::Good,
                if mb == 0 { self.t("cache_empty").to_owned() } else { fmt(self.t("cache_mb"), &[&mb.to_string()]) },
                layer.home.join("cache").display().to_string(),
                None,
            )),
            _ => rows.push(("st_cache", Dot::Bad, "-".to_owned(), String::new(), None)),
        }
        let busy = self.task.is_some();
        let mut get: Option<deps::Set> = None;
        egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 0)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let name_w = rows.iter().map(|r| ui.fonts_mut(|f| f.layout_no_wrap(self.t(r.0).to_owned(), strong(), c::TEXT).size().x)).fold(0.0, f32::max) + 24.0;
            for (key, dot, value, tip, set) in &rows {
                let row = ui.horizontal(|ui| {
                    ui.set_min_height(40.0);
                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 40.0), Sense::hover());
                    status_dot(ui, r.center(), match dot {
                        Dot::Good => c::GOOD,
                        Dot::Warn => c::WARN,
                        Dot::Bad => c::BAD,
                    });
                    ui.add_space(4.0);
                    let w = name_w.min(ui.available_width() * 0.45);
                    ui.allocate_ui_with_layout(vec2(w, 40.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_min_width(w);
                        ui.add(egui::Label::new(RichText::new(self.t(key)).font(strong())).truncate());
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(set) = set {
                            let url = match set {
                                deps::Set::Agility => paths::AGILITY_PAGE,
                                deps::Set::Fsr => paths::FSR_PAGE,
                                deps::Set::Dlss => paths::DLSS_PAGE,
                                deps::Set::Xess => paths::XESS_PAGE,
                                deps::Set::Helixsr => paths::HELIXSR_PAGE,
                            };
                            let tip = if *set == deps::Set::Helixsr { "helixsr_tip" } else { "get_it_tip" };
                            let r = ui.add_enabled_ui(!busy && self.root.layer.is_some(), |ui| button(ui, self.t("get_it"), false, 64.0, 28.0)).inner;
                            if r.on_hover_text(format!("{}\n{url}", self.t(tip))).clicked() {
                                get = Some(*set);
                            }
                        }
                        let resp = ui.add(egui::Label::new(RichText::new(value).font(body()).color(c::MUTED)).truncate());
                        if !tip.is_empty() {
                            resp.on_hover_text(tip);
                        }
                    });
                });
                ui.painter().hline(ui.max_rect().x_range(), row.response.rect.bottom() + 2.0, Stroke::new(1.0, c::LINE));
            }
        });
        ui.add_space(4.0);
        if let Some(task) = &self.task
            && let Work::Deps(_) = task.work
        {
            let p = task.progress.lock().map(|p| p.clone()).unwrap_or_default();
            banner(ui, &format!("… {p}"), false);
        }
        if let Some(set) = get {
            if set == deps::Set::Helixsr {
                // Someone else's program, NVIDIA's DLL under NVIDIA's license, a long build: asked first.
                self.ask(self.t("m_helixsr"), Kind::Question, Then::Deps(vec![set]));
            } else {
                self.start_task(Work::Deps(vec![set]));
            }
        }
    }

    fn page_display(&mut self, ui: &mut egui::Ui) {
        head(ui, self.t("grp_window"), true);
        self.picker_card(ui, "window_mode", "window", "window_note", true);
        self.picker_card(ui, "resolution", "resolution", "resolution_note", true);
        head(ui, self.t("grp_frame"), false);
        self.picker_card(ui, "frame_rate", "rate", "rate_note", true);
        let mut tenths = (self.s.get("exposure").parse::<f64>().unwrap_or(0.0) * 10.0).round() as i32;
        let lang = self.lang;
        card(ui, self.t("exposure"), self.t("exposure_note"), true, |ui| {
            let v = f64::from(tenths) / 10.0;
            let mut shown = if tenths == 0 { "0.0".to_owned() } else { format!("{v:+.1}") };
            if lang == Lang::Pt {
                shown = shown.replace('.', ",");
            }
            ui.label(RichText::new(shown).font(strong()));
            let r = ui.add_sized(vec2(196.0, 32.0), egui::Slider::new(&mut tenths, -20..=20).show_value(false).handle_shape(egui::style::HandleShape::Circle).trailing_fill(true));
            if r.double_clicked() {
                tenths = 0;
            }
        });
        let v = f64::from(tenths) / 10.0;
        self.s.set("exposure", if tenths == 0 { "0".to_owned() } else { format!("{v:.1}") });
        head(ui, self.t("grp_image"), false);
        self.picker_card(ui, "lens_flares", "lens_flares", "lens_flares_note", true);
        banner(ui, self.t("live_note"), false);
    }

    fn page_quality(&mut self, ui: &mut egui::Ui) {
        let fsr = play::has_fsr(self.root.layer.as_ref());
        // The presets, one segmented control: AURIX's own "Visual nativo" (the game's own TAA at
        // 100%) first, then the base's three; frame generation is left as it is, as the base's
        // presets leave it.
        let base = [("pre_fps", "fsr performance", "v_fsr_performance"), ("pre_balanced", "fsr quality", "v_fsr_quality"), ("pre_best", "fsr native", "v_fsr_native")];
        let mut items = vec![(self.t("pre_aurix").to_owned(), self.s.get("upscaler") == play::GAME_NATIVE, true, self.t("pre_aurix_tip").to_owned())];
        for (key, value, label) in base {
            let sel = self.s.get("upscaler") == value && self.s.get("fsr_version") == "newest" && self.s.get("sharpening") == "default";
            items.push((self.t(key).to_owned(), sel, fsr, fmt(self.t("pre_tip"), &[self.t(label)])));
        }
        // AURIX: one click for the 4 to 6 GB cards (RX 5500, 5600) and the six-core processors.
        const LIGHT: &[(&str, &str)] = &[
            ("upscaler", "fsr performance"),
            ("fsr_version", "newest"),
            ("sharpening", "0.4"),
            ("frame_generation", "off"),
            ("texture_detail", "2 levels down"),
            ("stream_budget", "2000"),
            ("anisotropy", "4"),
            ("draw_scale", "40%"),
            ("crowd_density", "25%"),
            ("traffic_density", "25%"),
        ];
        items.push((self.t("pre_light").to_owned(), LIGHT.iter().all(|&(k, v)| self.s.get(k) == v), fsr, self.t("pre_light_tip").to_owned()));
        head(ui, self.t("grp_perf"), true);
        self.perf_panel(ui);
        head(ui, self.t("presets"), false);
        let mut picked = None;
        // The picked preset's own line under its name (Vodka shows one); the general one when
        // none is picked.
        let note = items.iter().find(|i| i.1).map_or_else(|| self.t("presets_note").to_owned(), |i| i.3.clone());
        card(ui, self.t("presets_row"), &note, true, |ui| picked = segmented(ui, "presets", &items));
        match picked {
            Some(0) => self.s.set("upscaler", play::GAME_NATIVE),
            Some(n) if n > base.len() => {
                for &(k, v) in LIGHT {
                    self.s.set(k, v);
                }
            }
            Some(n) => {
                self.s.set("upscaler", base[n - 1].1);
                self.s.set("fsr_version", "newest");
                self.s.set("sharpening", "default");
            }
            None => {}
        }
        head(ui, self.t("grp_aa"), false);
        // No DLSS on this card yet: where HelixSR's is got.
        let note = if !self.has_nvidia && play::helixsr_dll(self.root.layer.as_ref()).is_none() { "upscaler_note_hx" } else { "upscaler_note" };
        self.picker_card(ui, "upscaler", "upscaler", note, true);
        // HelixSR's Preset K, once its setup built it: which of HelixSR's networks runs DLSS.
        if !self.has_nvidia && play::helixsr_k_dll(self.root.layer.as_ref()).is_some() {
            let uses_dlss = self.s.get("upscaler").starts_with("dlss ");
            let _ = uses_dlss; // AURIX: nada travado; a escolha vale quando o DLSS (HelixSR) roda
            self.picker_card(ui, "dlss_model", "dlss_model", "dlss_model_note", true);
        }
        let uses_fsr = fsr && !matches!(self.s.get("upscaler"), "game taa" | play::GAME_NATIVE);
        // AURIX: nada travado (pedido do usuário); com o TAA do jogo estas três não fazem efeito.
        let _ = uses_fsr;
        self.picker_card(ui, "fsr_version", "fsr_version", "fsr_version_note", true);
        self.picker_card(ui, "sharpening", "sharpening", "sharpening_note", true);
        // Frame generation runs over AURIX's game native too (FSR's or Intel XeSS's).
        let game_native = self.s.get("upscaler") == play::GAME_NATIVE;
        let _ = game_native;
        self.picker_card(ui, "frame_generation", "framegen", "framegen_note", true);
        let up = self.s.get("upscaler");
        if !fsr {
            banner(ui, self.t("no_fsr"), true);
        } else if !up.ends_with(" native") && up != "game taa" {
            banner(ui, self.t("upscaling_note"), false);
        }
        head(ui, self.t("grp_memory"), false);
        self.picker_card(ui, "texture_detail", "texture", "texture_note", true);
        self.picker_card(ui, "stream_budget", "budget", "budget_note", true);
        self.picker_card(ui, "anisotropy", "aniso", "aniso_note", true);
        head(ui, self.t("grp_world"), false);
        self.picker_card(ui, "draw_scale", "draw_scale", "draw_scale_note", true);
        self.picker_card(ui, "crowd_density", "crowd", "crowd_note", true);
        self.picker_card(ui, "traffic_density", "traffic", "traffic_note", true);
        self.picker_card(ui, "interior_light", "interior", "interior_note", true);
    }

    fn page_controls(&mut self, ui: &mut egui::Ui) {
        head(ui, self.t("grp_input"), true);
        self.picker_card(ui, "input", "input", "input_note", true);
        self.picker_card(ui, "keyboard", "keyboard", "keyboard_note", true);
        self.toggle_card(ui, "first_person", "first_person", "first_person_note", true);
        head(ui, self.t("grp_mouse"), false);
        self.picker_card(ui, "mouse_sens", "sens", "", true);
        self.toggle_card(ui, "invert_y", "invert", "invert_note", true);
        head(ui, self.t("grp_pad"), false);
        self.toggle_card(ui, "ds_triggers", "triggers", "triggers_note", true);
        banner(ui, self.t("pad_note"), false);
    }

    fn page_advanced(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        head(ui, self.t("grp_debug"), true);
        self.picker_card(ui, "perf_panel", "perf", "perf_note", true);
        head(ui, self.t("grp_audio"), false);
        self.picker_card(ui, "audio_lock", "audio_lock", "audio_lock_note", true);
        head(ui, self.t("grp_pipelines"), false);
        self.toggle_card(ui, "pipelines_all", "all_pipes", "all_pipes_note", true);
        self.picker_card(ui, "pipeline_wait", "wait", "wait_note", true);
        // AURIX 0.4.6: what is prepared, and a preparation alone (PLAY's menu has it too).
        if self.shaders.is_none() {
            self.read_shaders();
        }
        let note = self.shader_lines().into_iter().map(|(l, _)| l).collect::<Vec<_>>().join("\n");
        let can = self.root.layer.is_some() && self.task.is_none() && !self.game_was_running;
        let label = self.t("b_prepare");
        let mut go = false;
        card(ui, self.t("t_shaders"), &note, can, |ui| {
            if button(ui, label, false, 124.0, 34.0).clicked() {
                go = true;
            }
        });
        if go {
            self.play_as(ctx, play::Mode::PrepareOnly);
        }
        head(ui, self.t("grp_draws"), false);
        self.picker_card(ui, "mesh_batch", "mesh_batch", "mesh_batch_note", true);
        head(ui, self.t("grp_extra"), false);
        let mut extra = self.s.get("extra").to_owned();
        let r = egui::Frame::new().inner_margin(egui::Margin::symmetric(2, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(self.t("extra_title")).font(title_font()));
            ui.add(egui::Label::new(RichText::new(self.t("extra")).font(desc()).color(c::NOTE)).wrap());
            ui.add_space(8.0);
            ui.add_sized(vec2(ui.available_width(), 36.0), egui::TextEdit::singleline(&mut extra).font(body()).align(Align2::LEFT_CENTER).margin(vec2(12.0, 8.0)));
        });
        ui.painter().hline(ui.max_rect().x_range(), r.response.rect.bottom() + 0.5, Stroke::new(1.0, c::LINE));
        self.s.set("extra", extra.trim());
    }

    /// AURIX 0.4.6: the game's saves, and copies of them.
    fn page_saves(&mut self, ui: &mut egui::Ui) {
        let Some(layer) = self.root.layer.clone() else {
            ui.label(RichText::new(self.t("m_no_layer")).font(body()).color(c::MUTED));
            return;
        };
        let id = paths::title_id(self.s.get("game_dir"));
        let Some(dir) = library::saves_dir(&layer, id.as_deref()) else {
            ui.label(RichText::new(self.t("sv_no_game")).font(body()).color(c::MUTED));
            return;
        };
        let backups = library::backups_dir(&layer);
        if self.saves_seen.as_ref().is_none_or(|(t, _, _)| t.elapsed().as_secs() >= 5) {
            self.saves_seen = Some((std::time::Instant::now(), library::entries(&dir), library::entries(&backups).len()));
        }
        let (list, copies) = self.saves_seen.as_ref().map(|(_, l, n)| (l.clone(), *n)).unwrap_or_default();
        let bw = ["b_open", "b_backup", "b_open_backups"].iter().map(|k| ui.fonts_mut(|f| f.layout_no_wrap(self.t(k).to_owned(), strong(), c::TEXT).size().x) + 32.0).fold(110.0, f32::max);
        let mut act = "";
        head(ui, self.t("sv_folder"), true);
        card(ui, self.t("sv_folder"), &dir.display().to_string(), true, |ui| {
            if button(ui, self.t("b_open"), false, bw, 34.0).clicked() {
                act = "open";
            }
        });
        card(ui, self.t("sv_backup"), &fmt(self.t("sv_backup_note"), &[&copies.to_string()]), true, |ui| {
            if button(ui, self.t("b_open_backups"), false, bw, 34.0).clicked() {
                act = "copies";
            }
            if button(ui, self.t("b_backup"), true, bw, 34.0).clicked() {
                act = "backup";
            }
        });
        head(ui, self.t("tab_saves"), false);
        if list.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(self.t("sv_none")).font(body()).color(c::MUTED));
        }
        for e in &list {
            let line = format!("{} · {}", paths::format_bytes(e.bytes), self.ago(e.changed));
            card(ui, &e.name, "", true, |ui| {
                ui.label(RichText::new(line).font(desc()).color(c::NOTE));
            });
        }
        match act {
            "open" | "copies" => {
                let d = if act == "open" { &dir } else { &backups };
                let _ = std::fs::create_dir_all(d);
                paths::open(&d.display().to_string());
            }
            "backup" => {
                if paths::game_running() {
                    self.say(self.t("m_close_game"), Kind::Warning);
                } else {
                    match library::back_up(&dir, &backups, &paths::stamp_now()) {
                        Ok(to) => self.say(fmt(self.t("m_backup_done"), &[&to.display().to_string()]), Kind::Info),
                        Err(e) => self.say(fmt(self.t("m_backup_failed"), &[&e.to_string()]), Kind::Error),
                    }
                    self.saves_seen = None;
                }
            }
            _ => {}
        }
    }

    /// AURIX 0.4.6: the mods folder's mods, each on or off, and all of them.
    fn page_mods(&mut self, ui: &mut egui::Ui) {
        let Some(layer) = self.root.layer.clone() else {
            ui.label(RichText::new(self.t("m_no_layer")).font(body()).color(c::MUTED));
            return;
        };
        let dir = library::mods_dir(&layer);
        if self.mods_seen.as_ref().is_none_or(|(t, _)| t.elapsed().as_secs() >= 3) {
            self.mods_seen = Some((std::time::Instant::now(), library::mods(&dir)));
        }
        let list = self.mods_seen.as_ref().map(|(_, l)| l.clone()).unwrap_or_default();
        head(ui, self.t("md_load"), true);
        self.toggle_card(ui, "mods", "md_load", "md_load_note", true);
        let mut open = false;
        card(ui, self.t("md_folder"), &dir.display().to_string(), true, |ui| {
            if button(ui, self.t("b_open"), false, 110.0, 34.0).clicked() {
                open = true;
            }
        });
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(self.t("md_note")).font(desc()).color(c::NOTE)).wrap());
        head(ui, self.t("md_list"), false);
        if list.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(self.t("md_none")).font(body()).color(c::MUTED));
        }
        let all_on = self.s.on("mods");
        let (on, off) = (self.t("on"), self.t("off"));
        let mut switched: Option<library::Mod> = None;
        for m in &list {
            let mut v = m.on;
            card(ui, &m.name, "", all_on, |ui| {
                if toggle(ui, &mut v, on, off) {
                    switched = Some(m.clone());
                }
            });
        }
        if open {
            let _ = std::fs::create_dir_all(&dir);
            paths::open(&dir.display().to_string());
        }
        if let Some(m) = switched {
            if let Err(e) = library::switch(&m) {
                self.say(fmt(self.t("m_mod_failed"), &[&m.name, &e.to_string()]), Kind::Error);
            }
            self.mods_seen = None;
        }
    }

    /// AURIX 0.4.6: the run's log, live (read again every second while this page is shown).
    fn page_logs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(layer) = self.root.layer.clone() else {
            ui.label(RichText::new(self.t("m_no_layer")).font(body()).color(c::MUTED));
            return;
        };
        let logs = layer.home.join("logs");
        let name = if self.log.previous { "play-previous.log" } else { "play.log" };
        let file = logs.join(name);
        if self.log.read_at.is_none_or(|t| t.elapsed().as_millis() >= 1000) {
            self.log.read_at = Some(std::time::Instant::now());
            let meta = std::fs::metadata(&file).ok();
            let bytes = meta.as_ref().map_or(0, std::fs::Metadata::len);
            let changed = meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
            if (changed, bytes) != (self.log.changed, self.log.bytes) {
                self.log.text = library::tail(&file, 256 << 10).unwrap_or_default();
                self.log.changed = changed;
                self.log.bytes = bytes;
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        // The switches and the buttons.
        let items = vec![(self.t("lg_live").to_owned(), !self.log.previous, true, String::new()), (self.t("lg_previous").to_owned(), self.log.previous, true, String::new())];
        let mut act = "";
        ui.horizontal(|ui| {
            if let Some(n) = segmented(ui, "log_file", &items) {
                let previous = n == 1;
                if previous != self.log.previous {
                    self.log.previous = previous;
                    self.log = LogView { follow: self.log.follow, problems: self.log.problems, previous, ..Default::default() };
                }
            }
            ui.add_space(12.0);
            let (follow, problems) = (self.t("lg_follow"), self.t("lg_problems"));
            ui.checkbox(&mut self.log.follow, RichText::new(follow).font(body()));
            ui.checkbox(&mut self.log.problems, RichText::new(problems).font(body()));
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if button(ui, self.t("b_open"), false, 96.0, 32.0).clicked() {
                act = "open";
            }
            if button(ui, self.t("lg_copy"), false, 96.0, 32.0).clicked() {
                act = "copy";
            }
            if button(ui, self.t("b_zip"), false, 96.0, 32.0).clicked() {
                act = "zip";
            }
        });
        ui.add_space(10.0);
        let (mut warns, mut errors) = (0usize, 0usize);
        let mut shown: Vec<(&str, u8)> = Vec::new();
        for line in self.log.text.lines() {
            let lv = library::level(line);
            match lv {
                2 => errors += 1,
                1 => warns += 1,
                _ => {}
            }
            if !self.log.problems || lv > 0 {
                shown.push((line, lv));
            }
        }
        let skip = shown.len().saturating_sub(1500);
        let info = if self.log.bytes == 0 {
            self.t("lg_empty").to_owned()
        } else {
            format!(
                "{}  ·  {}",
                fmt(self.t("lg_file"), &[name, &paths::format_bytes(self.log.bytes), &self.ago(self.log.changed)]),
                fmt(self.t("lg_count"), &[&thousands((shown.len() - skip) as u64), &warns.to_string(), &errors.to_string()])
            )
        };
        ui.label(RichText::new(info).font(small()).color(c::MUTED));
        ui.add_space(6.0);
        let mut job = egui::text::LayoutJob::default();
        let mono = FontId::new(12.0, FontFamily::Monospace);
        for (line, lv) in &shown[skip..] {
            let color = match lv {
                2 => c::BAD,
                1 => c::WARN,
                _ => c::MUTED,
            };
            job.append(line, 0.0, egui::TextFormat { font_id: mono.clone(), color, ..Default::default() });
            job.append("\n", 0.0, egui::TextFormat { font_id: mono.clone(), color, ..Default::default() });
        }
        job.wrap.max_width = f32::INFINITY;
        let height = (ui.ctx().content_rect().height() - 360.0).max(240.0);
        egui::Frame::new().fill(c::FRAME).corner_radius(CornerRadius::same(10)).stroke(Stroke::new(1.0, c::LINE)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::both().id_salt("log_lines").max_height(height).auto_shrink([false, false]).stick_to_bottom(self.log.follow).show(ui, |ui| {
                ui.add(egui::Label::new(job).selectable(true).extend());
            });
        });
        match act {
            "open" => {
                let _ = std::fs::create_dir_all(&logs);
                paths::open(&logs.display().to_string());
            }
            "copy" => {
                ctx.copy_text(self.log.text.clone());
                self.say(self.t("lg_copied"), Kind::Info);
            }
            "zip" => {
                if services::log_zip(&layer).is_none() {
                    self.say(self.t("m_no_zip"), Kind::Warning);
                }
            }
            _ => {}
        }
    }

    fn page_tools(&mut self, ui: &mut egui::Ui) {
        let keys = ["b_open", "b_zip", "b_clear", "b_reset", "b_check", "b_export", "b_import"];
        let bw = keys.iter().map(|k| ui.fonts_mut(|f| f.layout_no_wrap(self.t(k).to_owned(), strong(), c::TEXT).size().x) + 32.0).fold(124.0, f32::max);
        let layer = self.root.layer.clone();
        head(ui, self.t("grp_files"), true);
        let mut act = "";
        card(ui, self.t("t_zip"), self.t("t_zip_note"), true, |ui| {
            if button(ui, self.t("b_zip"), false, bw, 34.0).clicked() {
                act = "zip";
            }
        });
        card(ui, self.t("t_cache"), self.t("t_cache_note"), true, |ui| {
            if button(ui, self.t("b_clear"), false, bw, 34.0).clicked() {
                act = "cache";
            }
        });
        // F10's settings as one .ini to share, the same file F10 > Export settings writes.
        head(ui, self.t("grp_share"), false);
        let sharing = self.share_rx.is_some();
        card(ui, self.t("t_export"), self.t("t_export_note"), true, |ui| {
            if ui.add_enabled_ui(!sharing, |ui| button(ui, self.t("b_export"), false, bw, 34.0)).inner.clicked() {
                act = "export";
            }
        });
        card(ui, self.t("t_import"), self.t("t_import_note"), true, |ui| {
            if ui.add_enabled_ui(!sharing, |ui| button(ui, self.t("b_import"), false, bw, 34.0)).inner.clicked() {
                act = "import";
            }
        });
        head(ui, self.t("grp_launcher"), false);
        self.toggle_card(ui, "glass", "glass", "glass_note", true);
        card(ui, self.t("t_reset"), self.t("t_reset_note"), true, |ui| {
            if button(ui, self.t("b_reset"), false, bw, 34.0).clicked() {
                act = "reset";
            }
        });
        card(ui, self.t("t_page"), self.t("t_page_note"), true, |ui| {
            if button(ui, self.t("b_open"), false, bw, 34.0).clicked() {
                act = "page";
            }
        });
        let note = format!(
            "{}{}",
            fmt(self.t("upd_current"), &[paths::AURIX_VERSION]),
            match &self.check {
                Check::Idle => String::new(),
                Check::Checking(_) => self.t("upd_checking").to_owned(),
                Check::Latest => self.t("upd_latest").to_owned(),
                Check::New(r) => fmt(self.t("upd_new"), &[&r.version_text()]),
                Check::Failed(e) => fmt(self.t("upd_failed"), &[e]),
                Check::Dev => self.t("upd_dev").to_owned(),
            }
        );
        let upd_label = match &self.check {
            Check::New(r) => fmt(self.t("b_update"), &[&r.version_text()]),
            _ => self.t("b_check").to_owned(),
        };
        let can = !matches!(self.check, Check::Dev | Check::Checking(_)) && self.task.is_none();
        card(ui, self.t("t_update"), &note, true, |ui| {
            ui.add_enabled_ui(can, |ui| {
                if button(ui, &upd_label, false, bw, 34.0).clicked() {
                    act = "update";
                }
            });
        });
        if matches!(act, "logs" | "saves" | "zip" | "cache" | "export" | "import") && layer.is_none() {
            self.say(self.t("m_no_layer"), Kind::Warning);
            return;
        }
        match act {
            "logs" | "saves" => {
                if let Some(l) = layer {
                    let d = l.home.join(if act == "logs" { "logs" } else { "data" });
                    let _ = std::fs::create_dir_all(&d);
                    paths::open(&d.display().to_string());
                }
            }
            "zip" => {
                if let Some(l) = layer
                    && services::log_zip(&l).is_none()
                {
                    self.say(self.t("m_no_zip"), Kind::Warning);
                }
            }
            "cache" => {
                if let Some(l) = layer {
                    if paths::game_running() {
                        self.say(self.t("m_close_game"), Kind::Warning);
                    } else {
                        let ask = fmt(self.t("m_clear"), &[&paths::folder_mb(&l.home.join("cache")).to_string()]);
                        self.ask(ask, Kind::Question, Then::ClearCache(l));
                    }
                }
            }
            "reset" => self.ask(self.t("m_reset"), Kind::Question, Then::Reset),
            "export" | "import" => self.start_share(act == "export"),
            "page" => match update::repo(&self.root.dir) {
                Some(repo) => paths::open(&format!("https://github.com/{repo}")),
                None => paths::open(&self.root.dir.display().to_string()),
            },
            "update" => self.on_update(),
            _ => {}
        }
    }
}



// ---- the performance panel (AURIX 0.4.1) ----

/// A tile of the performance panel: a small spaced label, a big figure with its unit, a line
/// under it; `tone` colours the figure.
#[allow(clippy::too_many_arguments)]
fn stat_tile(ui: &egui::Ui, r: Rect, label: &str, figure: &str, unit: &str, sub: &str, tone: Color32, live: bool) {
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(12), c::RAISE);
    p.rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0, c::LINE), StrokeKind::Inside);
    // A thin bar of the tone along the top.
    p.rect_filled(Rect::from_min_size(r.left_top() + vec2(16.0, 0.0), vec2(28.0, 3.0)), CornerRadius::same(2), tone);
    let x = r.left() + 16.0;
    let mut lx = x;
    if live {
        let t = ui.input(|i| i.time) as f32;
        let a = 0.55 + 0.45 * (t * 3.0).sin().abs();
        p.circle_filled(pos2(x + 4.0, r.top() + 22.0), 4.0, c::ACCENT.gamma_multiply(a));
        lx += 14.0;
    }
    let g = ui.painter().layout_job(spaced(label, head_font(10.5), c::SUBTLE, 1.0));
    p.galley(pos2(lx, r.top() + 15.0), g, c::SUBTLE);
    // Smaller in a narrow window, so that "4,8 / 7,0" stays inside.
    let size = (r.width() / 8.0).clamp(22.0, 32.0);
    let big = paint_text(ui, pos2(x - 1.0, r.top() + 34.0), Align2::LEFT_TOP, figure, cond(size), tone);
    if !unit.is_empty() {
        paint_text(ui, pos2(big.right() + 6.0, big.bottom() - 8.0), Align2::LEFT_BOTTOM, unit, head_font(12.5), c::MUTED);
    }
    let mut job = egui::text::LayoutJob::simple_singleline(sub.to_owned(), small(), c::NOTE);
    job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 32.0);
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(pos2(x, r.bottom() - 26.0), galley, c::NOTE);
}

/// The frame rates of the last windows as a line along a tile's bottom.
fn sparkline(ui: &egui::Ui, r: Rect, values: &[f32], color: Color32) {
    if values.len() < 2 {
        return;
    }
    let max = values.iter().copied().fold(1.0f32, f32::max) * 1.15;
    let step = r.width() / (values.len() - 1) as f32;
    let pts: Vec<egui::Pos2> = values.iter().enumerate().map(|(n, v)| pos2(r.left() + step * n as f32, r.bottom() - r.height() * (v / max).clamp(0.0, 1.0))).collect();
    ui.painter().add(egui::Shape::line(pts, Stroke::new(1.6, color)));
}

/// A frame rate's colour: 30 and more good, 20 and more fair, less poor.
fn fps_tone(fps: f64) -> Color32 {
    if fps >= 30.0 {
        c::GOOD
    } else if fps >= 20.0 {
        c::WARN
    } else {
        c::BAD
    }
}

impl App {
    /// A number with the language's decimal mark.
    fn dec(&self, v: f64, digits: usize) -> String {
        self.num(&format!("{v:.digits$}"))
    }

    fn screen(&self) -> (u32, u32) {
        self.hw.as_ref().map_or((1920, 1080), |h| (h.screen_w, h.screen_h))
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
        let nvidia = self.has_nvidia;
        let cost = perf::cost(&self.s, (hw.screen_w, hw.screen_h), self.threads, nvidia);
        let last = perf::Last { fps: m.fps, low: m.low, minutes: m.seconds / 60.0, cost, gpu: hw.gpu.clone(), stamp };
        self.s.set("perf_last", last.to_text());
    }

    /// The panel: the frame rate expected with these settings, the one measured (live while the
    /// game runs, else the last session's) and the video memory they need; the memory's pieces
    /// under it, with "Trim to fit" when they are over the card's.
    fn perf_panel(&mut self, ui: &mut egui::Ui) {
        let (gpu, vram) = self.hw.as_ref().map_or((String::new(), 0.0), |h| (h.gpu.clone(), h.vram_gb));
        let screen = self.screen();
        let last = perf::Last::from_text(self.s.get("perf_last"));
        let est = if gpu.is_empty() { None } else { perf::estimate(&self.s, &gpu, vram, screen, self.threads, last.as_ref()) };
        let fit = perf::vram_fit(&self.s, vram, screen);
        ui.add_space(14.0);
        let w = ui.available_width();
        let gap = 12.0;
        let tw = (w - 2.0 * gap) / 3.0;
        let (row, _) = ui.allocate_exact_size(vec2(w, 112.0), Sense::hover());
        let tile = |n: usize| Rect::from_min_size(pos2(row.left() + n as f32 * (tw + gap), row.top()), vec2(tw, row.height()));
        // 1: the estimate.
        let (fig, sub, tone) = match &est {
            Some(e) => {
                let fig = format!("{:.0}–{:.0}", e.lo, e.hi);
                let sub = if e.mult > 1.0 {
                    let (a, b) = e.shown();
                    let fg = self.label_of("frame_generation", self.s.get("frame_generation"));
                    fmt(self.t("perf_est_fg"), &[&format!("{a:.0}–{b:.0}"), &fg])
                } else if let Some(cap) = e.capped {
                    fmt(self.t("perf_est_cap"), &[&format!("{cap:.0}")])
                } else if e.calibrated {
                    self.t("perf_est_cal").to_owned()
                } else {
                    fmt(self.t("perf_est_model"), &[&gpu])
                };
                (fig, sub, fps_tone(e.mid()))
            }
            None => ("—".to_owned(), if self.hw.is_none() { self.t("reco_wait").to_owned() } else { self.t("perf_est_none").to_owned() }, c::MUTED),
        };
        stat_tile(ui, tile(0), self.t("perf_est"), &fig, if est.is_some() { "FPS" } else { "" }, &sub, tone, false);
        // 2: live, else the last session.
        let t1 = tile(1);
        if let Some(m) = &self.live {
            let fps = m.last.unwrap_or(0.0);
            let sub = match (m.last_ms, m.low) {
                (Some(ms), Some(low)) => fmt(self.t("perf_live_sub"), &[&self.dec(ms, 1), &format!("{low:.0}")]),
                (Some(ms), None) => format!("{} ms", self.dec(ms, 1)),
                _ => self.t("perf_live_wait").to_owned(),
            };
            stat_tile(ui, t1, self.t("perf_live"), &format!("{fps:.0}"), "FPS", &sub, fps_tone(fps), true);
            sparkline(ui, Rect::from_min_max(pos2(t1.center().x, t1.top() + 34.0), pos2(t1.right() - 16.0, t1.top() + 66.0)), &m.recent, c::ACCENT);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
        } else if let Some(l) = &last {
            let low = l.low.map_or("—".to_owned(), |v| format!("{v:.0}"));
            let sub = fmt(self.t("perf_last_sub"), &[&low, &format!("{:.0}", l.minutes)]);
            stat_tile(ui, t1, self.t("perf_last"), &format!("{:.0}", l.fps), "FPS", &sub, fps_tone(l.fps), false);
        } else {
            stat_tile(ui, t1, self.t("perf_last"), "—", "", self.t("perf_last_none"), c::MUTED, false);
        }
        // 3: video memory.
        let (fig, unit, sub, tone) = match fit.verdict {
            perf::Verdict::Unknown => ("—".to_owned(), "", self.t("fit_unknown").to_owned(), c::MUTED),
            v => {
                let (key, tone) = match v {
                    perf::Verdict::Fits => ("fit_fits", c::GOOD),
                    perf::Verdict::Tight => ("fit_tight", c::WARN),
                    _ => ("fit_over", c::BAD),
                };
                (format!("{} / {}", self.dec(fit.total, 1), self.dec(fit.budget, 1)), "GB", self.t(key).to_owned(), tone)
            }
        };
        stat_tile(ui, tile(2), self.t("perf_vram"), &fig, unit, &sub, tone, false);
        if fit.verdict != perf::Verdict::Unknown {
            self.vram_meter(ui, &fit, vram, screen);
        }
    }

    /// The video memory's pieces as one bar against the card's (the usable share marked), the
    /// legend under it, and "Trim to fit" / "Undo".
    fn vram_meter(&mut self, ui: &mut egui::Ui, fit: &perf::Fit, vram: f64, screen: (u32, u32)) {
        ui.add_space(12.0);
        let frame = egui::Frame::new().fill(c::RAISE).corner_radius(CornerRadius::same(12)).stroke(Stroke::new(1.0, c::LINE)).inner_margin(egui::Margin::symmetric(16, 14));
        let mut trim = false;
        let mut undo = false;
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.t("fit_title")).font(title_font()).color(c::TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(fmt(self.t("fit_usable"), &[&self.dec(fit.total, 1), &self.dec(fit.budget, 1)])).font(strong()).color(c::MUTED));
                });
            });
            ui.add_space(8.0);
            let w = ui.available_width();
            let (bar, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
            let scale = fit.total.max(fit.vram).max(0.1);
            let p = ui.painter();
            p.rect_filled(bar, CornerRadius::same(7), c::WELL);
            let shades = [1.0f32, 0.72, 0.52, 0.86, 0.38, 0.62, 0.95];
            let base = match fit.verdict {
                perf::Verdict::Over => c::BAD,
                perf::Verdict::Tight => c::WARN,
                _ => c::ACCENT,
            };
            let mut x = bar.left();
            let n = fit.pieces.len();
            for (i, (_, gb)) in fit.pieces.iter().enumerate() {
                let pw = (*gb / scale) as f32 * w;
                let seg = Rect::from_min_size(pos2(x, bar.top()), vec2((pw - 2.0).max(1.0), bar.height()));
                let cr = CornerRadius { nw: if i == 0 { 7 } else { 2 }, sw: if i == 0 { 7 } else { 2 }, ne: if i + 1 == n { 7 } else { 2 }, se: if i + 1 == n { 7 } else { 2 } };
                p.rect_filled(seg, cr, base.gamma_multiply(shades[i % shades.len()]));
                x += pw;
            }
            // The usable share's edge.
            let lim = bar.left() + (fit.budget / scale) as f32 * w;
            p.vline(lim, (bar.top() - 4.0)..=(bar.bottom() + 4.0), Stroke::new(2.0, c::TEXT));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                for (i, (key, gb)) in fit.pieces.iter().enumerate() {
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 16.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, base.gamma_multiply(shades[i % shades.len()]));
                    ui.add_space(-10.0);
                    ui.label(RichText::new(format!("{} {}", self.t(key), self.dec(*gb, 2))).font(small()).color(c::MUTED));
                }
            });
            let can_trim = fit.verdict == perf::Verdict::Over && !perf::trim_to_fit(&self.s, vram, screen).is_empty();
            if can_trim || self.trim_undo.is_some() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if can_trim {
                        trim = button(ui, self.t("fit_trim"), true, 120.0, 30.0).on_hover_text(self.t("fit_trim_tip")).clicked();
                    }
                    if self.trim_undo.is_some() {
                        undo = button(ui, self.t("fit_undo"), false, 90.0, 30.0).clicked();
                    }
                });
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(self.t("fit_note")).font(small()).color(c::SUBTLE)).wrap());
        });
        if trim {
            let changes = perf::trim_to_fit(&self.s, vram, screen);
            if !changes.is_empty() {
                let mut back = self.trim_undo.take().unwrap_or_default();
                let mut said = Vec::new();
                for (k, v, old) in changes {
                    if !back.iter().any(|(bk, _)| *bk == k) {
                        back.push((k, old));
                    }
                    let title = match k {
                        "frame_generation" => "framegen",
                        "texture_detail" => "texture",
                        "stream_budget" => "budget",
                        other => other,
                    };
                    said.push(format!("{} → {}", self.t(title), self.label_of(k, &v)));
                    self.s.set(k, v);
                }
                self.trim_undo = Some(back);
                self.say(fmt(self.t("fit_trimmed"), &[&said.join("\n")]), Kind::Info);
            }
        }
        if undo && let Some(back) = self.trim_undo.take() {
            for (k, v) in back {
                self.s.set(k, v);
            }
        }
    }
}

impl eframe::App for App {
    /// The frame's colour where the page's rounded corner leaves the window bare.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if self.glass { [0.0; 4] } else { c::FRAME.to_normalized_gamma_f32() }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.first_frames(&ctx);
        self.poll(&ctx);
        self.screenshot(&ctx);
        let enter = self.keys(&ctx);
        let (frame, page_fill) = if self.glass { (c::GLASS_FRAME, c::GLASS_PAGE) } else { (c::FRAME, c::PAGE) };
        egui::Panel::bottom("footer").exact_size(FOOTER_H).show_separator_line(false).frame(egui::Frame::new().fill(frame)).show(ui, |ui| self.footer(ui, &ctx));
        egui::Panel::left("rail").exact_size(RAIL_W).resizable(false).show_separator_line(false).frame(egui::Frame::new().fill(frame)).show(ui, |ui| self.rail(ui));
        egui::Panel::top("gap").exact_size(8.0).show_separator_line(false).frame(egui::Frame::new().fill(frame)).show(ui, |_| {});
        let page = egui::Frame::new().fill(page_fill).corner_radius(CornerRadius { nw: 14, ne: 0, sw: 0, se: 0 });
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin { left: 38, right: 34, top: 26, bottom: 22 }).show(ui, |ui| {
                    ui.set_width((ui.available_width()).clamp(360.0, 900.0));
                    self.page_head(ui);
                    match self.page {
                        0 => self.page_game(ui),
                        1 => self.page_display(ui),
                        2 => self.page_quality(ui),
                        3 => self.page_controls(ui),
                        4 => self.page_advanced(ui, &ctx),
                        P_SAVES => self.page_saves(ui),
                        P_MODS => self.page_mods(ui),
                        P_LOGS => self.page_logs(ui, &ctx),
                        _ => self.page_tools(ui),
                    }
                });
            });
        });
        self.s.set("last_tab", PAGES[self.page].0);
        if enter && self.root.layer.is_some() {
            self.play_as(&ctx, play::Mode::Usual);
        }
        self.show_update(&ctx);
        if let Some(then) = self.show_dialog(&ctx) {
            self.run(then, &ctx);
            ctx.request_repaint();
        }
        if self.s != self.saved {
            let _ = self.s.save(&self.root.ini());
            self.saved = self.s.clone();
        }
    }
}

/// The window's icon: AURIX's mark, a green italic "A" on a dark rounded square (64 x 64, raw
/// RGBA in `assets/icon64.rgba`); `assets/aurix.ico` is the same mark for the executable. Both
/// are made by `scripts/gerar_icone_launcher.py` in the AURIX kit.
pub fn window_icon() -> egui::IconData {
    let rgba = include_bytes!("../assets/icon64.rgba").to_vec();
    egui::IconData { rgba, width: 64, height: 64 }
}

/// `--screenshot <file>`: a picture of the window once it has settled, written as the raw pixels
/// (two little-endian u32, width and height, then RGBA) for the AURIX kit's previews; then the
/// window closes. The launcher runs as it always does otherwise.
pub struct Shot {
    pub file: PathBuf,
    asked: bool,
    done: Arc<std::sync::atomic::AtomicBool>,
}

impl Shot {
    pub fn new(file: PathBuf) -> Shot {
        Shot { file, asked: false, done: Arc::new(std::sync::atomic::AtomicBool::new(false)) }
    }
}

impl App {
    /// The window was made see-through: its background drawn so once the blur is set.
    pub fn with_glass(mut self, transparent: bool) -> App {
        self.transparent = transparent;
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
        if shot.asked || self.frames < 30 {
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
