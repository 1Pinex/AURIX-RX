//! The AURIX RX Launcher (`AURIX Launcher.exe`), by Pinex, for AMD Radeon (RDNA) cards.
//!
//! A modified version of an open-source GPL-3.0-or-later launcher (`apps/larp-launcher` of the
//! layer this ships with); this file and the others here keep that license.
//!
//! Arguments: `--lang en|pt` (the launcher's language, over `launcher.ini`); `--page 0..5` (the
//! page it opens on); `--dry-run` (no window: prints what PLAY would write and start, to the
//! console it was started from); `--update` (no window: whether a newer base is out; AURIX
//! installs nothing over its folder); `--get-deps` (no window: the DLLs a new folder is offered, fetched and checked).
//! `--screenshot <file>` (the window off the screen, its picture written to `<file>` as raw
//! RGBA, then closed: the AURIX kit's previews of the look). `--take-over` (the start of the
//! launcher that replaces this one: it waits for this one to close rather than bringing it forward).
#![windows_subsystem = "windows"]

mod deps;
mod gpumem;
mod library;
mod live;
mod news;
mod pad;
mod paths;
mod perf;
mod play;
mod prepare;
mod services;
mod settings;
mod single;
mod sound;
mod system;
mod texts;
mod ui;
mod update;

/// The window's title (also how a second start finds the open launcher, see `single`).
pub const TITLE: &str = "AURIX RX · by Pinex";

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.iter().position(|a| a == "--lang").and_then(|i| args.get(i + 1)).cloned();
    let page = args.iter().position(|a| a == "--page").and_then(|i| args.get(i + 1)).and_then(|p| p.parse::<usize>().ok());
    let root = paths::Root::find();
    if args.iter().any(|a| a == "--dry-run") {
        std::process::exit(dry_run(&root));
    }
    if args.iter().any(|a| a == "--update") {
        std::process::exit(update_now(&root));
    }
    if args.iter().any(|a| a == "--get-deps") {
        std::process::exit(get_deps(&root));
    }
    // `--screenshot <file>`: a picture of the window for the AURIX kit's previews, taken off the
    // screen and without taking the focus (see `ui::Shot`).
    let shot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1)).map(|f| {
        let mut shot = ui::Shot::new(f.into());
        let after = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
        shot.wait = after("--wait").and_then(|w| w.parse().ok()).unwrap_or(1.0);
        shot.act = after("--act").cloned().unwrap_or_default();
        shot.scroll = after("--scroll").and_then(|w| w.parse().ok()).unwrap_or(0.0);
        shot
    });
    // AURIX 0.4.30: one launcher for the folder; a second start brings the open one forward.
    if shot.is_none() && !single::take(&root.dir, if args.iter().any(|a| a == "--take-over") { 15_000 } else { 0 }) {
        single::show_other(&root.dir);
        return Ok(());
    }
    // AURIX 0.4.5: a see-through window, unless `--no-glass` (the start again after a card's driver refused it). What `glass`
    // says is what is drawn in it, from one frame to the next (0.4.32: see `App::keep_glass`).
    let no_glass = args.iter().any(|a| a == "--no-glass");
    let transparent = shot.is_none() && !no_glass;
    let size = args.iter().position(|a| a == "--size").and_then(|i| args.get(i + 1)?.split_once('x')).and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse().ok()?])).unwrap_or([1080.0, 740.0]);
    // AURIX 0.4.31: the window opens as a small card (see `ui::chrome`), then takes `size`.
    let first = if shot.is_none() { [300.0, 260.0] } else { size };
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_transparent(transparent)
        .with_inner_size(first)
        .with_title(TITLE)
        // AURIX 0.4.31: the window's own title bar (see `ui::chrome`).
        .with_decorations(false)
        .with_icon(std::sync::Arc::new(ui::window_icon()));
    if shot.is_some() {
        viewport = viewport.with_min_inner_size([820.0, 520.0]);
        viewport = viewport.with_position([-20000.0, -20000.0]).with_active(false).with_taskbar(false);
    }
    // AURIX 0.4.32: started by the game, for the pad: its version, over the game.
    let asked_by_pad = args.iter().any(|a| a == "--pad");
    if asked_by_pad {
        pad::over_the_game();
    }
    let options = eframe::NativeOptions { viewport, centered: shot.is_none(), ..Default::default() };
    let ran = eframe::run_native(
        "AURIX",
        options,
        Box::new(move |cc| {
            ui::fonts(&cc.egui_ctx, &[]);
            ui::style(&cc.egui_ctx);
            Ok(Box::new(ui::App::new(root, lang, page).with_pad(asked_by_pad).with_shot(shot).with_glass(transparent).with_full_size(size)))
        }),
    );
    // Closed over the game: its window is held above the taskbar no more.
    pad::leave_the_game(false);
    // A window that could not be made see-through: started again opaque (a window's event
    // loop is made once a process).
    if ran.is_err()
        && transparent
        && let Ok(exe) = std::env::current_exe()
        && {
            single::release();
            std::process::Command::new(exe).args(args.iter().filter(|a| *a != "--take-over")).args(["--no-glass", "--take-over"]).spawn().is_ok()
        }
    {
        return Ok(());
    }
    ran
}

/// `--dry-run`: the files and the environment PLAY would write and the command it would start,
/// printed to the console this was started from; 1 when there is no layer or no game folder.
fn dry_run(root: &paths::Root) -> i32 {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the parent's console, if it has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    let mut s = settings::Settings::load(&root.ini());
    // What the F10 menu changed, as the window takes it at its start.
    play::sync_from_game(&mut s, root.layer.as_ref());
    s.adopt_old_preset();
    s.adopt_aurix_041();
    s.adopt_aurix_042();
    s.adopt_aurix_043();
    s.adopt_aurix_names();
    let Some(layer) = &root.layer else {
        println!("aurix.exe not found (bin\\aurix.exe)");
        return 1;
    };
    if paths::game_exe(s.get("game_dir")) != paths::GameExe::Ok {
        println!("game folder not set or wrong in {}", root.ini().display());
        return 1;
    }
    if let Some(id) = paths::title_id(s.get("game_dir")) {
        let (file, menu) = play::menu_choices(&s, Some(layer));
        let data = layer.home.join("data").join(&id);
        for (name, values) in [("settings.ini", &file), ("menu_style.ini", &menu)] {
            for (k, v) in values {
                println!("{}: {k} = {v}", data.join(name).display());
            }
        }
    }
    let id = paths::title_id(s.get("game_dir"));
    for (k, v) in play::environment(&s, layer, id.is_some(), &paths::stamp_now()) {
        println!("{k}={v}");
    }
    println!("{} {}", layer.exe.display(), play::arguments(&s).join(" "));
    println!("log: {}", layer.home.join("logs").join("play.log").display());
    0
}

/// `--update`: the base's latest release checked, as the window's check does; AURIX installs
/// nothing over its folder (the official zip would put the base's `larp.exe` and launcher in
/// place of AURIX's). 0 when the base is the newest, 2 when a newer one is out.
fn update_now(root: &paths::Root) -> i32 {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the parent's console, if it has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    if !root.packaged {
        println!("not a release folder (no bin\\aurix.exe beside the launcher)");
        return 1;
    }
    let Some(repo) = update::repo(&root.dir) else {
        println!("no update.txt (owner/name) beside the launcher");
        return 1;
    };
    let release = match update::latest(&repo) {
        Ok(Some(r)) => r,
        Ok(None) => {
            println!("no release found");
            return 1;
        }
        Err(e) => {
            println!("check failed: {e:#}");
            return 1;
        }
    };
    let mine = update::version_of(paths::AURIX_VERSION);
    println!("AURIX RX {}, latest {}", paths::AURIX_VERSION, release.version_text());
    if !mine.is_some_and(|m| release.version > m) {
        println!("this is the newest");
        return 0;
    }
    let progress: update::Progress = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    match update::install(&root.dir, &release, &progress) {
        Ok(lines) => lines.iter().for_each(|l| println!("installed {l}")),
        Err(e) => {
            println!("update failed: {e:#}");
            return 1;
        }
    }
    0
}

/// `--get-deps`: the Agility SDK, FSR and (with an NVIDIA card) DLSS into the layer's `bin`, as
/// a new folder is offered them; 0 when every one is in place.
fn get_deps(root: &paths::Root) -> i32 {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: the parent's console, if it has one.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    let Some(layer) = &root.layer else {
        println!("aurix.exe not found");
        return 1;
    };
    let mut sets = vec![deps::Set::Agility, deps::Set::Fsr];
    if system::has_nvidia() {
        sets.push(deps::Set::Dlss);
    }
    let progress: update::Progress = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let mut failed = 0;
    for set in sets {
        match deps::install(&layer.bin, set, &progress) {
            Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
            Err(e) => {
                failed += 1;
                println!("{set:?}: FAILED - {e:#}");
            }
        }
    }
    i32::from(failed > 0)
}
