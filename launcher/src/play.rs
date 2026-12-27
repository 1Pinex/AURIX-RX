//! PLAY: the choices as the game's own files take them (`settings.ini`, `menu_style.ini` in the
//! title's data folder), the environment `larp.exe` is started with, and the start.
//!
//! AURIX adds the upscaler choice [`GAME_NATIVE`]: the game's own upscaler and TAA at 100%.

use std::path::Path;

use crate::paths::{GAME_EXE, Layer};
use crate::settings::Settings;

pub fn has_fsr(layer: Option<&Layer>) -> bool {
    layer.is_some_and(|l| l.bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll").is_file())
}

pub fn has_dlss(layer: Option<&Layer>) -> bool {
    layer.is_some_and(|l| l.bin.join("dlss").join("nvngx_dlss.dll").is_file())
}

/// HelixSR's DLSS (`bin\helixsr\helixsr.dll`, the HelixSR folder its setup built on this PC; not
/// in the package: neither its license nor NVIDIA's network allow that): NGX's exports, so the
/// layer runs DLSS through it on cards without NVIDIA's (`LARP_NGX_CORE`).
pub fn helixsr_dll(layer: Option<&Layer>) -> Option<std::path::PathBuf> {
    layer.map(|l| l.bin.join("helixsr").join("helixsr.dll")).filter(|p| p.is_file())
}

/// HelixSR's Preset K (`bin\helixsr\k`, built by its setup with `--preset-k`): NVIDIA's DLSS 4
/// transformer network, its own DLL beside its shaders and weights; chosen by `dlss_model = k` in
/// place of the Model E network of `helixsr_dll`.
pub fn helixsr_k_dll(layer: Option<&Layer>) -> Option<std::path::PathBuf> {
    let k = layer?.bin.join("helixsr").join("k");
    let built = ["helixsr.dll", "helixsr_modelk_kernels.pak", "helixsr_modelk_weights.bin"]
        .iter()
        .all(|n| std::fs::metadata(k.join(n)).is_ok_and(|m| m.is_file() && m.len() > 0));
    built.then(|| k.join("helixsr.dll"))
}

/// DLSS can run: NVIDIA's DLL fetched, or HelixSR's.
pub fn dlss_runs(layer: Option<&Layer>) -> bool {
    has_dlss(layer) || helixsr_dll(layer).is_some()
}

pub fn has_xess(layer: Option<&Layer>) -> bool {
    layer.is_some_and(|l| l.bin.join("xess").join("libxess_fg.dll").is_file() && l.bin.join("xess").join("libxell.dll").is_file())
}

/// Intel's XeSS upscaler (`libxess.dll`, AURIX 0.4.6) beside its frame generation.
pub fn has_xess_sr(layer: Option<&Layer>) -> bool {
    layer.is_some_and(|l| l.bin.join("xess").join("libxess.dll").is_file())
}

/// Intel's frame generation's multiplier for a choice of the picker (`xess 2x` to `4x`).
fn xess_factor(choice: &str) -> Option<&'static str> {
    match choice {
        "xess 2x" => Some("2"),
        "xess 3x" => Some("3"),
        "xess 4x" => Some("4"),
        _ => None,
    }
}

pub fn has_agility(layer: Option<&Layer>) -> bool {
    layer.is_some_and(|l| l.bin.join("D3D12").join("D3D12Core.dll").is_file())
}

/// An ordered list of `key = value` choices.
pub type Values = Vec<(&'static str, String)>;

/// AURIX's "Visual nativo" (measured in its first run, 11/12/2026): the title's own upscaler and
/// TAA at a scale of 1 (render 1920x1072 for a 1080p output). The game's file asks for DLSS in
/// its native mode and the layer is given no DLSS (neither `LARP_DLSS_PATH` nor `LARP_NGX_CORE`):
/// a DLSS asked that cannot answer leaves the title's own at the scale asked (`larp-gpu`'s
/// `dlss.rs`, `asked_upscaler` and `resetting`). The base's `game taa` is the title's own at its
/// own two thirds instead.
pub const GAME_NATIVE: &str = "game native";

fn mode_of(upscaler: &str, prefix: &str) -> Option<&'static str> {
    let mode = upscaler.strip_prefix(prefix)?;
    ["native", "quality", "balanced", "performance"].into_iter().find(|m| *m == mode)
}

fn frame_generation(file: &mut Values, choice: &str, layer: Option<&Layer>) {
    let (generator, factor) = match choice {
        // AURIX: DLSS's frame generation with no DLSS here (an AMD card: no NGX) generates
        // nothing, though the game's menu shows 2x (11/12/2026): FSR's in its place, as the
        // upscaler's DLSS choice falls back to FSR.
        "dlss 2x" if !dlss_runs(layer) && has_fsr(layer) => ("fsr", "2x"),
        "dlss 2x" => ("dlss", "2x"),
        // AURIX 0.4.32: AMD's 2x; asked for more, the layer has MVFG make them (AMD's runtime
        // makes one picture to each frame).
        "fsr 2x" => ("fsr", "2x"),
        "fsr 3x" => ("fsr", "3x"),
        "fsr 4x" => ("fsr", "4x"),
        // AURIX 0.4.6: MVFG, the layer's own generator, which any card runs.
        "mvfg 2x" => ("mvfg", "2x"),
        "mvfg 3x" => ("mvfg", "3x"),
        "mvfg 4x" => ("mvfg", "4x"),
        _ => {
            file.push(("frame_generation", "off".into()));
            return;
        }
    };
    file.push(("frame_generator", generator.into()));
    file.push(("frame_generation", factor.into()));
}

/// The menu's exposure steps; the slider's value goes to the nearest (the first of two as near).
fn exposure(value: &str) -> String {
    const STEPS: [f64; 13] = [-2.0, -1.5, -1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0];
    let v: f64 = value.trim().parse().unwrap_or(0.0);
    let mut near = STEPS[0];
    for s in STEPS {
        if (s - v).abs() < (near - v).abs() {
            near = s;
        }
    }
    if near == 0.0 {
        return "default".into();
    }
    // `+0.0#;-0.0#`: one decimal at least, two at most, the sign always.
    let two = format!("{:.2}", near.abs());
    let shown = if two.ends_with('0') { format!("{:.1}", near.abs()) } else { two };
    format!("{}{shown}", if near < 0.0 { '-' } else { '+' })
}

/// The layer's steps for the draw distance and for the pedestrians and traffic (`settings.rs` of
/// `larp-game`), AURIX's own first: the one taken for a value not among them.
pub const DRAW_SCALES: &[&str] = &["60%", "20%", "30%", "40%", "50%", "70%", "80%", "90%", "100%", "125%", "150%"];
pub const DENSITIES: &[&str] = &["50%", "0%", "10%", "25%", "40%", "65%", "75%", "85%", "100%", "125%", "150%"];
/// The world's load: the keys, the same here and in the game's `settings.ini`, and their steps.
pub const WORLD: &[(&str, &[&str])] = &[("draw_scale", DRAW_SCALES), ("crowd_density", DENSITIES), ("traffic_density", DENSITIES)];

/// What `settings.ini` (`file`) and `menu_style.ini` (`menu`) of the title's data take.
pub fn menu_choices(s: &Settings, layer: Option<&Layer>) -> (Values, Values) {
    let mut file: Values = Vec::new();
    let mut menu: Values = Vec::new();
    file.push(("language", if s.get("language") == "auto" { "default".into() } else { s.get("language").into() }));
    file.push(("resolution", s.get("resolution").into()));
    file.push(("frame_rate", s.get("frame_rate").into()));
    // A DLSS choice with no DLSS here (neither NVIDIA's DLL nor HelixSR's, or another card now): the
    // same mode by FSR.
    let mut up = s.get("upscaler").to_owned();
    if let Some(mode) = mode_of(&up, "dlss ")
        && !dlss_runs(layer)
    {
        up = format!("fsr {mode}");
    }
    // XeSS with its DLL gone: the same mode by FSR.
    if let Some(mode) = mode_of(&up, "xess ")
        && !has_xess_sr(layer)
    {
        up = format!("fsr {mode}");
    }
    if up == GAME_NATIVE {
        // DLSS asked with none given to the layer ([`environment`]): the title's own at 100%.
        // Frame generation as chosen: FSR's runs beside any upscaler. FSR 2x showed a
        // median of 31.5 pictures a second in AURIX's first run (11/12/2026), over FSR at
        // 1120x624; over the title's own at 100% it is still to be measured.
        file.push(("upscaler", "dlss".into()));
        file.push(("upscaler_mode", "native".into()));
        file.push(("upscaler_sharpening", s.get("sharpening").into()));
        frame_generation(&mut file, s.get("frame_generation"), layer);
    } else if let Some(mode) = mode_of(&up, "dlss ") {
        file.push(("upscaler", "dlss".into()));
        file.push(("upscaler_mode", mode.into()));
        file.push(("upscaler_sharpening", s.get("sharpening").into()));
        frame_generation(&mut file, s.get("frame_generation"), layer);
    } else if let Some(mode) = mode_of(&up, "xess ") {
        file.push(("upscaler", "xess".into()));
        file.push(("upscaler_mode", mode.into()));
        file.push(("upscaler_sharpening", s.get("sharpening").into()));
        frame_generation(&mut file, s.get("frame_generation"), layer);
    } else if let Some(mode) = mode_of(&up, "fsr ")
        && has_fsr(layer)
    {
        file.push(("upscaler", "fsr".into()));
        file.push(("upscaler_mode", mode.into()));
        file.push(("upscaler_sharpening", s.get("sharpening").into()));
        frame_generation(&mut file, s.get("frame_generation"), layer);
    } else {
        file.push(("upscaler", "off".into()));
        file.push(("frame_generation", "off".into()));
    }
    file.push(("exposure", exposure(s.get("exposure"))));
    file.push(("texture_detail", s.get("texture_detail").into()));
    for &(key, _) in WORLD {
        file.push((key, s.get(key).into()));
    }
    file.push(("first_person", s.get("first_person").into()));
    file.push(("antilag2", if s.get("anti_lag") == "off" { "off" } else { "on" }.into()));
    // AURIX 0.4.5: the sun's glare on the lens (F10 > Picture), the same key there.
    file.push(("lens_flares", lens_flares(s.get("lens_flares")).into()));
    // The F10 menu keeps its own switch in the same file and applies it over LARP_MNK: the
    // launcher's choice goes there too.
    file.push(("darner_mouse", if s.get("keyboard") == "darner" { "on" } else { "off" }.into()));
    file.push(("borderless", if s.get("window_mode") == "windowed" { "off" } else { "on" }.into()));
    menu.push(("prompts", s.get("prompts").into()));
    menu.push(("controls", s.get("input").into()));
    menu.push(("ds_triggers", if s.on("ds_triggers") { "1" } else { "0" }.into()));
    menu.push(("perf_overlay", match s.get("perf_panel") { "small" => "mini", "on" => "1", _ => "0" }.into()));
    // AURIX: the stream budget goes in the menu's file, not on the command line, which would
    // fix it in F10 (shown locked) and bring the launcher's value back at every start.
    let budget = s.get("stream_budget");
    menu.push(("stream_budget", if budget.parse::<u64>().is_ok() { budget.to_owned() } else { String::new() }));
    // AURIX 0.4.3: Intel's frame generation and the FSR version go in the menu's file too (F10 >
    // Frames and Upscaling), not as variables, which would fix them in F10. Kept at their
    // default too, so F10's off reads back as off.
    let xess = xess_factor(s.get("frame_generation")).filter(|_| has_xess(layer)).unwrap_or("0");
    menu.push(("xess_fg", xess.to_owned()));
    menu.push(("fsr_version", if s.get("fsr_version") == "3.1" { "3.1" } else { "newest" }.to_owned()));
    (file, menu)
}

/// The built-in keyboard's `controls.ini`, where the layer saves it when no other place is asked
/// for: beside `bin` in a release folder, beside `larp.exe` in a build tree.
pub fn controls_ini(layer: &Layer) -> std::path::PathBuf {
    let bin = &layer.bin;
    match bin.parent() {
        Some(root) if bin.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin")) => root.join("controls.ini"),
        _ => bin.join("controls.ini"),
    }
}

/// The options of `controls.ini` that are not keys: kept when a profile replaces every key.
const CONTROL_OPTIONS: &[&str] = &[
    "profile",
    "enabled",
    "sensitivity",
    "invert_y",
    "wheel_invert",
    "vehicle_auto_center",
    "keyboard_driving",
    "walk_scale",
    "ads_sensitivity",
    "lmb_melee",
    "stick_drag_range",
    "flight_mouse",
];

/// The keyboard's scheme chosen (`keyboard`), as the built-in keyboard takes it: its profile in
/// `controls.ini` ([`controls_ini`]). Classic or Modern PC where the file has another: every key
/// line taken out (the layer puts the profile's in), the options kept, the file before kept as
/// `controls.before-<profile>.ini` when it had keys. Custom: the profile's line alone. The 1:1 camera's
/// scheme leaves the file as it is. Whether the file was written.
pub fn apply_keyboard(s: &Settings, layer: &Layer) -> std::io::Result<bool> {
    let profile = match s.get("keyboard") {
        p @ ("classic" | "modern" | "custom") => p,
        _ => return Ok(false),
    };
    let path = controls_ini(layer);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let values = ini_values(&path);
    if values.get("profile").map(String::as_str) == Some(profile) {
        return Ok(false);
    }
    let is_key = |line: &str| {
        let l = line.trim().trim_start_matches('\u{FEFF}');
        if l.is_empty() || l.starts_with(';') || l.starts_with('#') || l.starts_with('[') {
            return false;
        }
        l.split_once('=').is_some_and(|(k, _)| !CONTROL_OPTIONS.contains(&k.trim().to_ascii_lowercase().as_str()))
    };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    if profile != "custom" && lines.iter().any(|l| is_key(l)) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::write(dir.join(format!("controls.before-{profile}.ini")), &text);
        }
        lines.retain(|l| !is_key(l));
    }
    let mut out = lines.join("\r\n");
    if !out.is_empty() {
        out.push_str("\r\n");
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, out)?;
    set_ini_values(&path, &vec![("profile", profile.to_owned())])?;
    Ok(true)
}

/// The values of an ini file by key (lower case; the last line of a key wins; comments,
/// sections and a byte-order mark skipped); none without the file.
fn ini_values(path: &Path) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    let Ok(text) = std::fs::read_to_string(path) else { return out };
    for line in text.trim_start_matches('\u{FEFF}').lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with(';') || l.starts_with('#') || l.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            out.insert(k.trim().to_ascii_lowercase(), v.trim().to_owned());
        }
    }
    out
}

/// What the game's own files hold of the launcher's choices ([`menu_choices`] in reverse): a
/// change made in the F10 menu, which writes them while the game runs, is taken into `s`, so
/// that the launcher shows it and PLAY does not write it back over. A value the launcher has no
/// choice for (a sharpening of 0.3, an upscaler mode of ultra performance, `default`) leaves the
/// launcher's own. Intel XeSS frame generation, which the game's files do not hold, stays while
/// they say the game's own is off. The keys changed, in order.
pub fn sync_from_game(s: &mut Settings, layer: Option<&Layer>) -> Vec<&'static str> {
    let Some(layer) = layer else { return Vec::new() };
    let Some(id) = crate::paths::title_id(s.get("game_dir")) else { return Vec::new() };
    let data = layer.home.join("data").join(id);
    let file = ini_values(&data.join("settings.ini"));
    let menu = ini_values(&data.join("menu_style.ini"));
    fn get<'a>(m: &'a std::collections::HashMap<String, String>, k: &str) -> Option<&'a str> {
        m.get(k).map(String::as_str).filter(|v| !v.is_empty())
    }
    let mut changed = Vec::new();
    let mut put = |s: &mut Settings, key: &'static str, value: String| {
        if s.get(key) != value {
            s.set(key, value);
            changed.push(key);
        }
    };
    if let Some(v) = get(&file, "language") {
        put(s, "language", if v == "default" { "auto".to_owned() } else { v.to_owned() });
    }
    if let Some(v) = get(&file, "resolution") {
        put(s, "resolution", v.to_owned());
    }
    if let Some(v) = get(&file, "frame_rate").filter(|v| matches!(*v, "30" | "40" | "60")) {
        put(s, "frame_rate", v.to_owned());
    }
    match (get(&file, "upscaler"), get(&file, "upscaler_mode")) {
        // What AURIX's own choice writes: kept as it (not taken for DLSS's native).
        (Some("dlss"), Some("native")) if s.get("upscaler") == GAME_NATIVE => {}
        (Some(up @ ("fsr" | "dlss")), Some(mode)) if mode_of(&format!("x {mode}"), "x ").is_some() => {
            put(s, "upscaler", format!("{up} {mode}"));
        }
        (Some("xess"), Some(mode)) if has_xess_sr(Some(layer)) && mode_of(&format!("x {mode}"), "x ").is_some() => {
            put(s, "upscaler", format!("xess {mode}"));
        }
        (Some("off"), _) => put(s, "upscaler", "game taa".to_owned()),
        _ => {}
    }
    if let Some(v) = get(&file, "upscaler_sharpening").filter(|v| matches!(*v, "default" | "off" | "0.2" | "0.4" | "0.6" | "0.8" | "1")) {
        put(s, "sharpening", v.to_owned());
    }
    // AURIX 0.4.3: Intel's frame generation as F10 keeps it (the menu's file); with no line
    // (a file from before), kept while the game's files say their own is off.
    let xess_fg = get(&menu, "xess_fg");
    match xess_fg {
        Some(n @ ("2" | "3" | "4")) if has_xess(Some(layer)) => put(s, "frame_generation", format!("xess {n}x")),
        _ => match (get(&file, "frame_generation"), get(&file, "frame_generator")) {
            (Some("off"), _) if xess_fg.is_some() || !s.get("frame_generation").starts_with("xess") => {
                put(s, "frame_generation", "off".to_owned())
            }
            (Some("2x"), Some("dlss")) => put(s, "frame_generation", "dlss 2x".to_owned()),
            (Some(n @ ("2x" | "3x" | "4x")), Some(g @ ("fsr" | "mvfg"))) => put(s, "frame_generation", format!("{g} {n}")),
            _ => {}
        },
    }
    if let Some(v) = get(&file, "lens_flares") {
        put(s, "lens_flares", lens_flares(v).to_owned());
    }
    match get(&menu, "fsr_version") {
        Some("3.1") => put(s, "fsr_version", "3.1".to_owned()),
        Some("newest") => put(s, "fsr_version", "newest".to_owned()),
        _ => {}
    }
    if let Some(v) = get(&file, "exposure") {
        let ev = if v == "default" { Some(0.0) } else { v.parse::<f64>().ok().filter(|e| e.is_finite() && e.abs() <= 2.0) };
        if let Some(ev) = ev {
            // As the launcher's slider keeps it: tenths, `0` for none.
            let now = s.get("exposure").parse::<f64>().unwrap_or(0.0);
            if exposure(&ev.to_string()) != exposure(&now.to_string()) {
                put(s, "exposure", if ev == 0.0 { "0".to_owned() } else { format!("{ev:.2}") });
            }
        }
    }
    if let Some(v) = get(&file, "texture_detail") {
        match v {
            "default" | "full" => put(s, "texture_detail", "full".to_owned()),
            "1 level down" | "2 levels down" => put(s, "texture_detail", v.to_owned()),
            _ => {}
        }
    }
    for &(key, steps) in WORLD {
        if let Some(v) = get(&file, key).filter(|v| steps.contains(v)) {
            put(s, key, v.to_owned());
        }
    }
    if let Some(v) = get(&file, "first_person").filter(|v| matches!(*v, "on" | "off")) {
        put(s, "first_person", v.to_owned());
    }
    if let Some(v) = get(&file, "antilag2").filter(|v| matches!(*v, "on" | "off")) {
        put(s, "anti_lag", v.to_owned());
    }
    // The keyboard's scheme: the 1:1 camera's where its switch is on, else the built-in keyboard's
    // profile in its file (F10 > Controls > Keys changes it).
    match get(&file, "darner_mouse") {
        Some("on") => put(s, "keyboard", "darner".to_owned()),
        Some("off") => {
            let controls = ini_values(&controls_ini(layer));
            let profile = match get(&controls, "profile") {
                Some(p @ ("classic" | "modern" | "custom")) => p.to_owned(),
                // A file with no profile line reads as Classic PC (the layer's default) unless it binds keys.
                _ if controls.keys().all(|k| CONTROL_OPTIONS.contains(&k.as_str())) => "classic".to_owned(),
                _ => "custom".to_owned(),
            };
            put(s, "keyboard", profile);
        }
        _ => {}
    }
    match get(&file, "borderless") {
        Some("off") => put(s, "window_mode", "windowed".to_owned()),
        Some("on") if s.get("window_mode") == "windowed" => put(s, "window_mode", "borderless".to_owned()),
        _ => {}
    }
    if let Some(v) = get(&menu, "prompts").filter(|v| matches!(*v, "xbox" | "auto" | "playstation" | "keys")) {
        put(s, "prompts", v.to_owned());
    }
    if let Some(v) = get(&menu, "controls").filter(|v| matches!(*v, "auto" | "mnk" | "pad")) {
        put(s, "input", v.to_owned());
    }
    match get(&menu, "ds_triggers") {
        Some("1") => put(s, "ds_triggers", "on".to_owned()),
        Some("0") => put(s, "ds_triggers", "off".to_owned()),
        _ => {}
    }
    match menu.get("stream_budget").map(String::as_str) {
        Some("") => put(s, "stream_budget", "default".to_owned()),
        Some(v) if v.parse::<u64>().is_ok_and(|mb| mb > 0) => put(s, "stream_budget", v.to_owned()),
        _ => {}
    }
    // AURIX: the mouse's sensitivity and inversion as F10 keeps them (controls.ini).
    {
        let controls = ini_values(&controls_ini(layer));
        if let Some(v) = get(&controls, "sensitivity").and_then(|v| v.parse::<f64>().ok()).filter(|v| *v > 0.0) {
            let now = s.get("mouse_sens").parse::<f64>().unwrap_or(1.0);
            if (now - v).abs() > 1e-6 {
                put(s, "mouse_sens", if v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") });
            }
        }
        match get(&controls, "invert_y") {
            Some("1" | "on") => put(s, "invert_y", "on".to_owned()),
            Some("0" | "off") => put(s, "invert_y", "off".to_owned()),
            _ => {}
        }
    }
    match get(&menu, "perf_overlay") {
        Some("0") => put(s, "perf_panel", "off".to_owned()),
        Some("1") => put(s, "perf_panel", "on".to_owned()),
        Some("mini") => put(s, "perf_panel", "small".to_owned()),
        _ => {}
    }
    changed
}

/// `values` set in the ini file at `path`, every other line kept: the last line of a key
/// replaced (case ignored), a key with none appended. UTF-8 with no byte-order mark.
pub fn set_ini_values(path: &Path, values: &Values) -> std::io::Result<()> {
    set_ini_lines(path, values)
}

/// [`set_ini_values`] with keys of any origin.
pub fn set_ini_lines(path: &Path, values: &[(&str, String)]) -> std::io::Result<()> {
    let mut lines: Vec<String> = std::fs::read_to_string(path).map(|t| t.lines().map(str::to_owned).collect()).unwrap_or_default();
    for (k, v) in values {
        let line = format!("{k} = {v}");
        let at = lines.iter().rposition(|l| {
            let t = l.trim_start();
            t.len() >= k.len() && t[..k.len()].eq_ignore_ascii_case(k) && t[k.len()..].trim_start().starts_with('=')
        });
        match at {
            Some(i) => lines[i] = line,
            None => lines.push(line),
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut text = lines.join("\r\n");
    text.push_str("\r\n");
    std::fs::write(path, text)
}

/// The mouse's sensitivity as `controls.ini` keeps it.
pub fn sensitivity(s: &Settings) -> String {
    let sens = s.get("mouse_sens").parse::<f64>().unwrap_or(1.0);
    if (sens - sens.round()).abs() < 1e-9 { format!("{}", sens as i64) } else { format!("{sens}") }
}

/// The world's and the streaming's lines of the game's files as `s` chooses them, written now
/// (not at PLAY), for AURIX 0.4.1's factory choices ([`Settings::adopt_aurix_041`]): the files
/// hold 0.4.0's from the last PLAY, which [`sync_from_game`] would take back as F10's. Whether
/// nothing is left that would (a file not there holds nothing).
///
/// [`Settings::adopt_aurix_041`]: crate::settings::Settings::adopt_aurix_041
pub fn write_world(s: &Settings, layer: Option<&Layer>) -> bool {
    let Some(layer) = layer else { return true };
    let Some(id) = crate::paths::title_id(s.get("game_dir")) else { return true };
    let data = layer.home.join("data").join(id);
    let (file, menu) = menu_choices(s, Some(layer));
    let keys = ["texture_detail", "draw_scale", "crowd_density", "traffic_density"];
    let world: Values = file.into_iter().filter(|(k, _)| keys.contains(k)).collect();
    let budget: Values = menu.into_iter().filter(|(k, _)| *k == "stream_budget").collect();
    let write = |name: &str, values: &Values| {
        let path = data.join(name);
        !path.is_file() || set_ini_values(&path, values).is_ok()
    };
    write("settings.ini", &world) & write("menu_style.ini", &budget)
}

/// The upscaler's lines of the game's `settings.ini` as `s` chooses them, written now (not at
/// PLAY). For AURIX's adoption of the base launcher's preset ([`Settings::adopt_old_preset`]):
/// that launcher left `upscaler = fsr` there, which [`sync_from_game`] would take back as a
/// choice made in F10. Whether the file was written (no layer, no title or no file: not).
///
/// [`Settings::adopt_old_preset`]: crate::settings::Settings::adopt_old_preset
pub fn write_upscaler(s: &Settings, layer: Option<&Layer>) -> bool {
    let Some(layer) = layer else { return false };
    let Some(id) = crate::paths::title_id(s.get("game_dir")) else { return false };
    let path = layer.home.join("data").join(id).join("settings.ini");
    if !path.is_file() {
        return false;
    }
    let (file, _) = menu_choices(s, Some(layer));
    let keys = ["upscaler", "upscaler_mode", "upscaler_sharpening", "frame_generation"];
    let values: Values = file.into_iter().filter(|(k, _)| keys.contains(k)).collect();
    set_ini_values(&path, &values).is_ok()
}

/// The storage workers (`LARP_DSTORAGE_WORKERS`) asked for on a PC with `logical` processors,
/// where the launcher's choice differs from the layer's own (one worker per logical processor).
/// On an i3-10105 (4 cores, 8 threads), 4 workers served the same bytes as 8 in half the workers'
/// time, with shorter waits for a worker and fewer slow frames (run ds1, 11/12/2026, measured
/// with `LARP_DSTORAGE_WORKERS_ALTERNATE`). A bigger
/// processor keeps the layer's choice: nothing was measured there. `extra` still overrides it.
///
/// AURIX 0.4.1: 9 to 16 threads keep the layer's one worker per thread again. Eight there (a Ryzen 7
/// 5700X's 16 threads) left the map, the pause menu and a loaded save waiting longer on their
/// burst of reads.
/// AURIX 0.4.4: the workers that make the pipelines not made yet beside the game, so fewer of
/// them are still to make when a new street asks for them: a quarter of the logical processors,
/// 2 to 4 (two on a 4- or 8-thread CPU, whose game needs its cores; four on 16 threads).
fn background_pipeline_workers(logical: usize) -> usize {
    (logical / 4).clamp(2, 4)
}

fn storage_workers(logical: usize) -> Option<usize> {
    match logical {
        5..=8 => Some(4),
        _ => None,
    }
}

/// AURIX 0.4.1: the storage workers that always take reads (`LARP_DSTORAGE_STEADY`) on a PC with
/// `logical` processors; the rest join only in a burst of reads (the map, the pause menu, a
/// loaded save). 8 on 9 to 16 threads: the street streams as with the 8 workers of the 0.4.1
/// test, whose FPS was good on a Ryzen 7 5700X, and a burst gets every thread.
fn steady_workers(logical: usize) -> Option<usize> {
    match logical {
        9..=16 => Some(8),
        _ => None,
    }
}

/// AURIX 0.4.2: the ambient fill's floor and its occlusion's power for a choice of
/// The sun's glare on the lens as the game's `settings.ini` and the launcher keep it: `off`,
/// `soft` (half) or `on` (the title's own); F10's `0` and `1` too; anything else `soft`.
pub fn lens_flares(v: &str) -> &'static str {
    match v.trim() {
        "off" | "0" => "off",
        "on" | "1" => "on",
        _ => "soft",
    }
}

/// `interior_light`: `game` leaves the layer's own (0.1 and 2).
pub fn interior_light(choice: &str) -> Option<(&'static str, &'static str)> {
    match choice {
        "soft" => Some(("0.15", "1.5")),
        "bright" => Some(("0.25", "1.25")),
        _ => None,
    }
}

/// The environment `larp.exe` starts with, in order (a later name replaces an earlier one, the
/// case of names ignored).
pub fn environment(s: &Settings, layer: &Layer, files_written: bool, stamp: &str) -> Vec<(String, String)> {
    let mut e: Vec<(String, String)> = Vec::new();
    let set = |e: &mut Vec<(String, String)>, k: &str, v: String| {
        e.retain(|(n, _)| !n.eq_ignore_ascii_case(k));
        e.push((k.to_owned(), v));
    };
    let bin = &layer.bin;
    set(&mut e, "LARP_GAME_DIR", s.get("game_dir").trim().to_owned());
    set(&mut e, "LARP_DATA_DIR", layer.home.join("data").display().to_string());
    set(&mut e, "LARP_CACHE_DIR", layer.home.join("cache").display().to_string());
    if let Some(r) = &layer.replace {
        set(&mut e, "LARP_SHADER_REPLACE", r.display().to_string());
    }
    // The window: borderless over its monitor (`LARP_DISPLAY_MODE`), or a window with its frame.
    if matches!(s.get("window_mode"), "borderless" | "fullscreen") {
        set(&mut e, "LARP_DISPLAY_MODE", "borderless".into());
    }
    // AURIX's `game native`: no DLSS given to the layer, so that the DLSS the game's file asks
    // for leaves the title's own upscaler ([`GAME_NATIVE`]).
    let game_native = s.get("upscaler") == GAME_NATIVE;
    if game_native {
        // Neither DLSS's folder nor an NGX core.
    } else if has_dlss(Some(layer)) {
        set(&mut e, "LARP_DLSS_PATH", bin.join("dlss").display().to_string());
    } else if let Some(dll) = helixsr_dll(Some(layer)) {
        // No NVIDIA DLSS here: HelixSR's DLL is NGX's core, its network built into it; Preset K's
        // DLL when it is built and chosen.
        let k = if s.get("dlss_model") == "k" { helixsr_k_dll(Some(layer)) } else { None };
        set(&mut e, "LARP_NGX_CORE", k.unwrap_or(dll).display().to_string());
    }
    // Intel's frame generation is a swap chain of its own, asked for by variable; the game's
    // own frame generation stays off with it (`frame_generation`'s `_` arm).
    // AURIX 0.4.3: its folder always, so that F10 can turn it on; the multiplier and the FSR
    // version from the menu's file ([`menu_choices`]), or as variables with no files written.
    if has_xess(Some(layer)) || has_xess_sr(Some(layer)) {
        set(&mut e, "LARP_XESS_PATH", bin.join("xess").display().to_string());
        if !files_written && let Some(factor) = xess_factor(s.get("frame_generation")) {
            set(&mut e, "LARP_XESS_FG", factor.into());
        }
    }
    if has_fsr(Some(layer)) {
        set(&mut e, "LARP_FSR_PATH", bin.join("fsr").display().to_string());
        if !files_written && s.get("fsr_version") == "3.1" {
            set(&mut e, "LARP_FSR_VERSION", "3".into());
        }
    }
    if !files_written {
        // No title id to find the game's files by: the choices as variables.
        let (file, menu) = menu_choices(s, Some(layer));
        let names = [
            ("language", "LARP_LANGUAGE"),
            ("resolution", "LARP_RESOLUTION"),
            ("upscaler", "LARP_UPSCALER"),
            ("frame_rate", "LARP_FRAME_RATE"),
            ("output", "LARP_HDR"),
            ("upscaler_sharpening", "LARP_SHARPENING"),
            ("exposure", "LARP_EXPOSURE"),
            ("frame_generation", "LARP_FRAME_GENERATION"),
            ("frame_generator", "LARP_FRAME_GENERATOR"),
            ("texture_detail", "LARP_TEXTURE_DETAIL"),
            ("first_person", "LARP_FIRST_PERSON"),
            ("antilag2", "LARP_ANTILAG2"),
            ("display_mode", "LARP_DISPLAY_MODE"),
            ("prompts", "LARP_PROMPTS"),
            ("controls", "LARP_CONTROLS"),
            ("ds_triggers", "LARP_DS_TRIGGERS"),
            ("perf_overlay", "LARP_PERF_OVERLAY"),
        ];
        for (k, v) in file.iter().chain(menu.iter()) {
            if *k == "upscaler_mode" {
                let scale = match v.as_str() {
                    "native" => "1",
                    "quality" => "0.667",
                    "balanced" => "0.58",
                    "performance" => "0.5",
                    _ => continue,
                };
                set(&mut e, "LARP_UPSCALER_SCALE", scale.into());
                continue;
            }
            if v != "default"
                && let Some((_, name)) = names.iter().find(|(n, _)| n == k)
            {
                set(&mut e, name, v.clone());
            }
        }
    }
    set(&mut e, "LARP_MNK", if s.get("keyboard") == "darner" { "1" } else { "0" }.into());
    // The built-in keyboard's file, the one the scheme chosen was written to ([`apply_keyboard`]).
    set(&mut e, "LARP_CONTROLS_INI", controls_ini(layer).display().to_string());
    // AURIX: sensitivity and inversion go in controls.ini at PLAY ([`start`]), not as
    // variables, which would fix them in F10.
    // AURIX 0.4.31: `auto` keeps the audio heap in RAM too (it was the layer's off), so a busy
    // scene's paging never makes the sound wait.
    match s.get("audio_lock") {
        "off" => set(&mut e, "LARP_AUDIO_LOCK", "0".into()),
        _ => set(&mut e, "LARP_AUDIO_LOCK", "1".into()),
    }
    let _ = stamp;
    // The pipelines (`play-rx5700xt.cmd`): the menu waits for the ones earlier runs drew, and
    // workers make the rest beside the game; or the menu waits for every one of them.
    set(&mut e, "LARP_PIPELINE_HOLD", if s.on("pipelines_all") { "all" } else { "drawn" }.into());
    let logical = std::thread::available_parallelism().map_or(0, |n| n.get());
    set(&mut e, "LARP_PIPELINE_BACKGROUND_THREADS", background_pipeline_workers(logical).to_string());
    if let Some(n) = storage_workers(logical) {
        set(&mut e, "LARP_DSTORAGE_WORKERS", n.to_string());
    }
    if let Some(n) = steady_workers(logical) {
        set(&mut e, "LARP_DSTORAGE_STEADY", n.to_string());
    }
    // AURIX 0.4.2: the least anisotropic filtering (`LARP_ANISOTROPY`); `game`: the title's own.
    if matches!(s.get("anisotropy"), "4" | "8" | "16") {
        set(&mut e, "LARP_ANISOTROPY", s.get("anisotropy").into());
    }
    // AURIX 0.4.26: the smooth pace; off: not set.
    if s.get("smooth") == "auto" || s.get("smooth").parse::<u32>().is_ok() {
        set(&mut e, "AURIX_SMOOTH", s.get("smooth").into());
    }
    if s.get("pipeline_wait") != "off" {
        set(&mut e, "LARP_PIPELINE_WAIT_MS", s.get("pipeline_wait").into());
    }
    // Mesh records gathered into batches (`LARP_MESH_RECORDS_BATCH`). AURIX 0.4.2: the layer's
    // own is 128 now (about 1.5 to 2.5 more frames a second in the heaviest streets of an RX
    // 5700 XT), so 32 and 64 are asked for by name too.
    if matches!(s.get("mesh_batch"), "32" | "64" | "128") {
        set(&mut e, "LARP_MESH_RECORDS_BATCH", s.get("mesh_batch").into());
    }
    // AURIX 0.4.2, cards without mesh shaders (`play-rx5700xt.cmd`'s own): the records whose
    // pixel program reads barycentrics take them from the vertex shader, with no geometry stage
    // (about 0.7 ms less mesh drawing a frame on an RX 5700 XT).
    set(&mut e, "LARP_RECORDS_CORNER_WEIGHTS", "1".into());
    // AURIX 0.4.2: the indoor light at night (`interior_light`): the least light the ambient fill
    // gives a room with no lamp on (`LARP_AMBIENT_FLOOR`, the layer's own 0.1), and how dark its
    // corners and creases get (`LARP_AMBIENT_AO`, the layer's own 2: the dark rims along walls
    // and under objects). Only on cards without ray tracing; the layer reads neither elsewhere.
    if let Some((floor, ao)) = interior_light(s.get("interior_light")) {
        set(&mut e, "LARP_AMBIENT_FLOOR", floor.into());
        set(&mut e, "LARP_AMBIENT_AO", ao.into());
    }
    // AURIX 0.4.6: at night a lamp's bulb in view counted up to 4 times the screen's light in
    // the fill around it (the layer's default), which spread its orange over walls and the
    // street and flared as the camera passed it: 2.5 times at most. Costs nothing.
    set(&mut e, "LARP_AMBIENT_CAP", "2.5".into());
    // AURIX 0.4.6: the Mods page's switch; the game loads none while it is off.
    if !s.on("mods") {
        set(&mut e, "LARP_NO_MODS", "1".into());
    }
    // AURIX 0.4.34: the opening movie skipped, straight to the menu (`AURIX_SKIP_INTRO`); off: not set.
    if s.on("skip_intro") {
        set(&mut e, "AURIX_SKIP_INTRO", "1".into());
    }
    // AURIX 0.4.34, experimental: the game's own ray tracing off on a card that has it: its rays
    // miss, the light of cards without it is drawn, and no structure is built for them. On (the
    // default): not set. A card without ray tracing has it off whatever this says.
    if s.get("ray_tracing") == "off" {
        set(&mut e, "LARP_RAY_QUERIES", "0".into());
    }
    for piece in s.get("extra").split(';') {
        let Some((name, value)) = piece.split_once('=') else { continue };
        let name = name.trim();
        // AURIX_<NAME> (AURIX 0.4.6) or the older LARP_<NAME>: the layer reads LARP_<NAME>.
        let rest = [6, 5].into_iter().find_map(|n| {
            let head = name.get(..n)?;
            (head.eq_ignore_ascii_case(if n == 6 { "AURIX_" } else { "LARP_" })).then(|| (&name[n..], n == 6))
        });
        if let Some((rest, aurix)) = rest.filter(|(r, _)| !r.is_empty() && r.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')) {
            let rest = rest.to_ascii_uppercase();
            set(&mut e, &format!("LARP_{rest}"), value.trim().to_owned());
            // AURIX 0.4.34: and as its AURIX name too, which the AURIX switches are read by
            // (`AURIX_SMOOTH`, `AURIX_FG_EVEN`, ...): before, only the LARP name reached the game,
            // and an AURIX switch typed here did nothing. Either replaces the launcher's own.
            if aurix {
                set(&mut e, &format!("AURIX_{rest}"), value.trim().to_owned());
            }
        }
    }
    e
}

/// The game's command line after `larp.exe`.
pub fn arguments(s: &Settings) -> Vec<String> {
    let a = vec![
        "run".to_owned(),
        Path::new(s.get("game_dir").trim()).join(GAME_EXE).display().to_string(),
        "--execute".to_owned(),
        "--console".to_owned(),
        s.get("console").to_owned(),
    ];
    a
}

/// `larp.exe`'s command line for the F10 menu's export (`export`, into `file`) or import (of
/// `file`) of the settings at `settings_ini`, its notes in `lang`.
pub fn share_args(settings_ini: &Path, file: &Path, export: bool, lang: &str) -> Vec<std::ffi::OsString> {
    let mut a: Vec<std::ffi::OsString> = vec!["--lang".into(), lang.into(), "settings".into()];
    a.push(if export { "export" } else { "import" }.into());
    a.push("--settings".into());
    a.push(settings_ini.into());
    a.push(if export { "--out" } else { "--file" }.into());
    a.push(file.into());
    a
}

/// The F10 menu's export or import, run by `larp.exe` with the game not running (the same
/// file the menu writes, each value checked as the menu checks it): the note it ends with, or
/// why not. `Err(None)`: no game folder chosen, so no title's settings.
pub fn share(layer: &Layer, game_dir: &str, file: &Path, export: bool, lang: &str) -> Result<String, Option<String>> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let id = crate::paths::title_id(game_dir).ok_or(None)?;
    let data = layer.home.join("data");
    let settings_ini = data.join(&id).join("settings.ini");
    let mut cmd = std::process::Command::new(&layer.exe);
    cmd.args(share_args(&settings_ini, file, export, lang))
        .current_dir(&layer.home)
        .stdin(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW);
    for (k, _) in std::env::vars_os() {
        if k.to_string_lossy().to_ascii_uppercase().starts_with("LARP_") {
            cmd.env_remove(&k);
        }
    }
    // The files PLAY's run uses.
    cmd.env("LARP_DATA_DIR", &data).env("LARP_CONTROLS_INI", controls_ini(layer));
    let out = cmd.output().map_err(|e| Some(format!("{}: {e}", layer.exe.display())))?;
    let last = |bytes: &[u8]| String::from_utf8_lossy(bytes).lines().map(str::trim).filter(|l| !l.is_empty()).last().unwrap_or_default().to_owned();
    if out.status.success() {
        Ok(last(&out.stdout))
    } else {
        let why = last(&out.stderr);
        Err(Some(why.strip_prefix("Error: ").unwrap_or(&why).to_owned()))
    }
}

/// How PLAY starts the game (AURIX 0.4.6, the menu beside PLAY).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// As the settings say (Advanced > all pipelines before the menu).
    #[default]
    Usual,
    /// At once, held for no pipeline: each is made when first drawn, so the first minutes can
    /// stutter.
    Now,
    /// The shaders were just prepared: the menu waits only for those earlier runs drew.
    Prepared,
    /// Only the pipelines made, with no window and no sound; the run then ends by itself
    /// ([`crate::prepare`]).
    PrepareOnly,
}

/// `mode`'s variables over the settings' (and over the player's own).
pub fn with_mode(e: &mut Vec<(String, String)>, mode: Mode) {
    let mut set = |k: &str, v: &str| {
        e.retain(|(n, _)| !n.eq_ignore_ascii_case(k));
        e.push((k.to_owned(), v.to_owned()));
    };
    match mode {
        Mode::Usual => {}
        Mode::Now => set("LARP_PIPELINE_HOLD", "none"),
        Mode::Prepared => set("LARP_PIPELINE_HOLD", "drawn"),
        Mode::PrepareOnly => {
            set("LARP_PIPELINE_HOLD", "all");
            set("LARP_PREPARE_ONLY", "1");
            // Nothing to show: no borderless window, no mod started for it.
            set("LARP_DISPLAY_MODE", "windowed");
            set("LARP_NO_MODS", "1");
        }
    }
    if mode != Mode::PrepareOnly {
        e.retain(|(n, _)| !n.eq_ignore_ascii_case("LARP_PREPARE_ONLY"));
    }
}

/// Writes the game's files (where the title id is known) and starts `larp.exe` with the
/// environment, its output into `logs\play.log` and `logs\play-out.log`, no console window.
pub fn start(s: &Settings, layer: &Layer, mode: Mode) -> anyhow::Result<std::process::Child> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    for d in ["data", "cache", "logs"] {
        std::fs::create_dir_all(layer.home.join(d))?;
    }
    apply_keyboard(s, layer)?;
    {
        set_ini_values(&controls_ini(layer), &vec![("sensitivity", sensitivity(s)), ("invert_y", if s.on("invert_y") { "1" } else { "0" }.to_owned())])?;
    }
    let id = crate::paths::title_id(s.get("game_dir"));
    if let Some(id) = &id {
        let (file, menu) = menu_choices(s, Some(layer));
        let data = layer.home.join("data").join(id);
        set_ini_values(&data.join("settings.ini"), &file)?;
        set_ini_values(&data.join("menu_style.ini"), &menu)?;
    }
    let mut env = environment(s, layer, id.is_some(), &crate::paths::stamp_now());
    with_mode(&mut env, mode);
    let logs = layer.home.join("logs");
    if mode == Mode::PrepareOnly {
        let file = crate::prepare::file(layer);
        crate::prepare::clean(&file);
        env.push(("LARP_PREPARE_FILE".to_owned(), file.display().to_string()));
    }
    // AURIX 0.4.5: the run before's log kept as `play-previous.log`, so a new PLAY does not
    // erase the one a player was asked for.
    // AURIX 0.4.7: a preparation has its own: no game was played.
    let name = if mode == Mode::PrepareOnly { "prepare" } else { "play" };
    if mode != Mode::PrepareOnly {
        let _ = std::fs::rename(logs.join("play.log"), logs.join("play-previous.log"));
    }
    let err = std::fs::File::create(logs.join(format!("{name}.log")))?;
    let out = std::fs::File::create(logs.join(format!("{name}-out.log")))?;
    let mut cmd = std::process::Command::new(&layer.exe);
    // A preparation leaves the PC usable meanwhile.
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
    let flags = CREATE_NO_WINDOW | if mode == Mode::PrepareOnly { BELOW_NORMAL_PRIORITY_CLASS } else { 0 };
    cmd.args(arguments(s)).current_dir(&layer.home).stdout(out).stderr(err).creation_flags(flags);
    // The launcher's own LARP_* and AURIX_* variables are not passed on: only what it sets.
    for (k, _) in std::env::vars_os() {
        let upper = k.to_string_lossy().to_ascii_uppercase();
        if upper.starts_with("LARP_") || upper.starts_with("AURIX_") {
            cmd.env_remove(&k);
        }
    }
    for (k, v) in &env {
        cmd.env(k, v);
    }
    Ok(cmd.spawn()?)
}

/// A game's folder and AURIX's beside it, in a scratch folder of this name.
#[cfg(test)]
pub fn for_tests(name: &str) -> (Settings, Layer) {
    let d = std::env::temp_dir().join(format!("aurix-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let (game, bin) = (d.join("game"), d.join("bin"));
    std::fs::create_dir_all(&game).unwrap();
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(game.join("MicrosoftGame.config"), "<Game><TitleId>7952987A</TitleId></Game>").unwrap();
    let mut s = Settings::default();
    s.set("game_dir", game.display().to_string());
    s.set("window_mode", "borderless");
    (s, Layer { exe: bin.join("aurix.exe"), bin, replace: None, home: d })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn layer_in(dir: &Path, fsr: bool, dlss: bool) -> Layer {
        let bin = dir.join("bin");
        if fsr {
            std::fs::create_dir_all(bin.join("fsr")).unwrap();
            std::fs::write(bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll"), b"x").unwrap();
        }
        if dlss {
            std::fs::create_dir_all(bin.join("dlss")).unwrap();
            std::fs::write(bin.join("dlss").join("nvngx_dlss.dll"), b"x").unwrap();
        }
        Layer { exe: bin.join("larp.exe"), bin, replace: None, home: dir.to_path_buf() }
    }

    #[test]
    fn play_menu_modes_set_the_hold() {
        let base = || vec![("LARP_PIPELINE_HOLD".to_owned(), "drawn".to_owned()), ("LARP_PREPARE_ONLY".to_owned(), "1".to_owned())];
        let get = |e: &[(String, String)], k: &str| e.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        let mut e = base();
        with_mode(&mut e, Mode::Usual);
        assert_eq!((get(&e, "LARP_PIPELINE_HOLD").as_deref(), get(&e, "LARP_PREPARE_ONLY")), (Some("drawn"), None));
        let mut e = base();
        with_mode(&mut e, Mode::Now);
        assert_eq!(get(&e, "LARP_PIPELINE_HOLD").as_deref(), Some("none"));
        let mut e = base();
        with_mode(&mut e, Mode::Prepared);
        assert_eq!((get(&e, "LARP_PIPELINE_HOLD").as_deref(), get(&e, "LARP_PREPARE_ONLY")), (Some("drawn"), None));
        let mut e = base();
        with_mode(&mut e, Mode::PrepareOnly);
        assert_eq!((get(&e, "LARP_PIPELINE_HOLD").as_deref(), get(&e, "LARP_PREPARE_ONLY").as_deref()), (Some("all"), Some("1")));
        assert_eq!((get(&e, "LARP_DISPLAY_MODE").as_deref(), get(&e, "LARP_NO_MODS").as_deref()), (Some("windowed"), Some("1")));
    }

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("larp-play-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_worlds_load_is_written_and_f10s_change_is_kept() {
        let mut s = Settings::default();
        let (file, _) = menu_choices(&s, None);
        for &(key, steps) in WORLD {
            assert!(file.contains(&(key, steps[0].to_owned())), "{key}");
            assert!(steps.contains(&s.get(key)));
        }
        s.set("crowd_density", "25%");
        let (file, _) = menu_choices(&s, None);
        assert!(file.contains(&("crowd_density", "25%".to_owned())));
    }

    #[test]
    fn exposure_goes_to_the_nearest_menu_step() {
        assert_eq!(exposure("0"), "default");
        assert_eq!(exposure("0.1"), "default");
        assert_eq!(exposure("0.3"), "+0.25");
        assert_eq!(exposure("1.2"), "+1.0");
        assert_eq!(exposure("-2.0"), "-2.0");
        assert_eq!(exposure("0.6"), "+0.5");
    }

    #[test]
    fn dlss_without_its_dll_is_the_same_fsr_mode_and_no_fsr_is_off() {
        let d = scratch("dlss");
        let mut s = Settings::default();
        // AURIX's default is borderless; this test is about a window with its frame.
        s.set("window_mode", "windowed");
        s.set("upscaler", "dlss quality");
        s.set("frame_generation", "fsr 2x");
        let (file, _) = menu_choices(&s, Some(&layer_in(&d, true, false)));
        let get = |k: &str| file.iter().find(|(n, _)| *n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("upscaler"), Some("fsr"));
        assert_eq!(get("upscaler_mode"), Some("quality"));
        assert_eq!(get("frame_generator"), Some("fsr"));
        assert_eq!(get("frame_generation"), Some("2x"));
        let d2 = scratch("nofsr");
        let (file, menu) = menu_choices(&s, Some(&layer_in(&d2, false, false)));
        assert!(file.contains(&("upscaler", "off".into())));
        assert!(file.contains(&("frame_generation", "off".into())));
        assert!(menu.iter().all(|(k, _)| *k != "display_mode"));
        // The window is our layer's `borderless` switch: off for a window with its frame (the default).
        assert!(file.contains(&("borderless", "off".into())));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn fsr_and_mvfg_are_asked_for_at_each_rate() {
        let d = scratch("mvfg");
        let mut s = Settings::default();
        s.set("upscaler", "fsr quality");
        for maker in ["fsr", "mvfg"] {
            for n in ["2x", "3x", "4x"] {
                s.set("frame_generation", &format!("{maker} {n}"));
                let (file, _) = menu_choices(&s, Some(&layer_in(&d, true, false)));
                let get = |k: &str| file.iter().find(|(name, _)| *name == k).map(|(_, v)| v.clone());
                assert_eq!(get("frame_generator").as_deref(), Some(maker));
                assert_eq!(get("frame_generation").as_deref(), Some(n));
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn xess_upscales_with_its_dll_and_falls_back_to_fsr_without() {
        let d = scratch("xess-sr");
        let mut s = Settings::default();
        s.set("upscaler", "xess quality");
        let get = |file: &Values, k: &str| file.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
        let layer = layer_in(&d, true, false);
        let (file, _) = menu_choices(&s, Some(&layer));
        assert_eq!(get(&file, "upscaler").as_deref(), Some("fsr"));
        assert_eq!(get(&file, "upscaler_mode").as_deref(), Some("quality"));
        std::fs::create_dir_all(layer.bin.join("xess")).unwrap();
        std::fs::write(layer.bin.join("xess").join("libxess.dll"), b"x").unwrap();
        assert!(has_xess_sr(Some(&layer)));
        let (file, _) = menu_choices(&s, Some(&layer));
        assert_eq!(get(&file, "upscaler").as_deref(), Some("xess"));
        assert_eq!(get(&file, "upscaler_mode").as_deref(), Some("quality"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn dlss_frame_generation_with_no_dlss_is_fsrs() {
        let d = scratch("fg-no-dlss");
        let mut s = Settings::default();
        // What the game's file says after its menu's "DLSS 2x" on an AMD card.
        s.set("frame_generation", "dlss 2x");
        let get = |file: &Values, k: &str| file.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
        let (file, _) = menu_choices(&s, Some(&layer_in(&d, true, false)));
        assert_eq!(get(&file, "frame_generator").as_deref(), Some("fsr"));
        assert_eq!(get(&file, "frame_generation").as_deref(), Some("2x"));
        // With DLSS here it stays DLSS's.
        let d2 = scratch("fg-dlss");
        let (file, _) = menu_choices(&s, Some(&layer_in(&d2, true, true)));
        assert_eq!(get(&file, "frame_generator").as_deref(), Some("dlss"));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn game_native_asks_for_dlss_native_and_gives_the_layer_no_dlss() {
        let d = scratch("game-native");
        let layer = layer_in(&d, true, true);
        let mut s = Settings::default();
        assert_eq!(s.get("upscaler"), GAME_NATIVE);
        s.set("frame_generation", "fsr 2x");
        let (file, _) = menu_choices(&s, Some(&layer));
        let get = |k: &str| file.iter().find(|(n, _)| *n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("upscaler"), Some("dlss"));
        assert_eq!(get("upscaler_mode"), Some("native"));
        // The frame generation chosen goes with it.
        assert_eq!(get("frame_generator"), Some("fsr"));
        assert_eq!(get("frame_generation"), Some("2x"));
        s.set("frame_generation", "off");
        let (file, _) = menu_choices(&s, Some(&layer));
        assert!(file.contains(&("frame_generation", "off".into())));
        s.set("frame_generation", "fsr 2x");
        let env = environment(&s, &layer, true, "x");
        assert!(env.iter().all(|(k, _)| k != "LARP_DLSS_PATH" && k != "LARP_NGX_CORE"));
        // Another choice gives DLSS its folder as the base does.
        s.set("upscaler", "dlss quality");
        let env = environment(&s, &layer, true, "x");
        assert!(env.iter().any(|(k, _)| k == "LARP_DLSS_PATH"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn game_native_stays_when_the_games_file_holds_what_it_wrote() {
        let d = scratch("game-native-sync");
        let id = "7952987A";
        let game = d.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("MicrosoftGame.config"), format!("<Game><TitleId>{id}</TitleId></Game>")).unwrap();
        let data = d.join("data").join(id);
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("settings.ini"), "upscaler = dlss\r\nupscaler_mode = native\r\n").unwrap();
        let layer = layer_in(&d, true, false);
        let mut s = Settings::default();
        s.set("game_dir", game.display().to_string());
        let changed = sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("upscaler"), GAME_NATIVE);
        assert!(!changed.contains(&"upscaler"));
        // Another choice made in F10 is taken back as the base takes it.
        std::fs::write(data.join("settings.ini"), "upscaler = fsr\r\nupscaler_mode = quality\r\n").unwrap();
        sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("upscaler"), "fsr quality");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_old_launchers_file_is_written_over_at_the_adoption() {
        let d = scratch("adopt");
        let id = "7952987A";
        let game = d.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("MicrosoftGame.config"), format!("<Game><TitleId>{id}</TitleId></Game>")).unwrap();
        let data = d.join("data").join(id);
        std::fs::create_dir_all(&data).unwrap();
        // As the base launcher left it with AURIX's preset in `extra`.
        std::fs::write(data.join("settings.ini"), "language = pt-BR\r\nupscaler = fsr\r\nupscaler_mode = native\r\nupscaler_sharpening = 1\r\nframe_generation = off\r\n").unwrap();
        let layer = layer_in(&d, true, false);
        let mut s = Settings::default();
        s.set("game_dir", game.display().to_string());
        s.set("upscaler", "fsr native");
        s.set("extra", "LARP_UPSCALER=dlss");
        sync_from_game(&mut s, Some(&layer));
        assert!(s.adopt_old_preset());
        assert!(write_upscaler(&s, Some(&layer)));
        let text = std::fs::read_to_string(data.join("settings.ini")).unwrap();
        assert!(text.contains("upscaler = dlss") && text.contains("upscaler_mode = native") && text.contains("language = pt-BR"));
        // The next start (no `extra` left to adopt) keeps AURIX's choice.
        let mut again = s.clone();
        sync_from_game(&mut again, Some(&layer));
        assert!(!again.adopt_old_preset());
        assert_eq!(again.get("upscaler"), GAME_NATIVE);
        // No title: nothing written.
        s.set("game_dir", d.join("nowhere").display().to_string());
        assert!(!write_upscaler(&s, Some(&layer)));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn ini_values_replace_the_last_line_of_a_key_and_keep_the_rest() {
        let d = scratch("ini");
        let p = d.join("x").join("settings.ini");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "keep = 1\nResolution = a\nresolution = b\n").unwrap();
        set_ini_values(&p, &vec![("resolution", "2560x1440".into()), ("hdr", "1".into())]).unwrap();
        let t = std::fs::read_to_string(&p).unwrap();
        assert_eq!(t, "keep = 1\r\nResolution = a\r\nresolution = 2560x1440\r\nhdr = 1\r\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn f10_settings_are_shared_by_larps_own_command() {
        let ini = Path::new("H\\data\\7952987A\\settings.ini");
        let file = Path::new("C:\\x\\aurix-settings-export.ini");
        let words = |export: bool| -> Vec<String> {
            share_args(ini, file, export, "pt-BR").iter().map(|a| a.to_string_lossy().into_owned()).collect()
        };
        assert_eq!(words(true), ["--lang", "pt-BR", "settings", "export", "--settings", "H\\data\\7952987A\\settings.ini", "--out", "C:\\x\\aurix-settings-export.ini"]);
        assert_eq!(words(false), ["--lang", "pt-BR", "settings", "import", "--settings", "H\\data\\7952987A\\settings.ini", "--file", "C:\\x\\aurix-settings-export.ini"]);
    }

    #[test]
    fn helixsr_runs_a_dlss_choice_as_ngx_core_without_nvidia_dlss() {
        let d = scratch("helixsr");
        let mut s = Settings::default();
        s.set("game_dir", "D:\\G");
        s.set("upscaler", "dlss quality");
        let layer = layer_in(&d, true, false);
        // Not there: the same mode by FSR, nothing asked of NGX.
        let (file, _) = menu_choices(&s, Some(&layer));
        assert!(file.contains(&("upscaler", "fsr".into())));
        assert!(!environment(&s, &layer, true, "20260101-000000").iter().any(|(n, _)| n == "LARP_NGX_CORE"));
        // There: DLSS, run by HelixSR's DLL as NGX's core.
        let dll = d.join("bin").join("helixsr").join("helixsr.dll");
        std::fs::create_dir_all(dll.parent().unwrap()).unwrap();
        std::fs::write(&dll, b"x").unwrap();
        let (file, _) = menu_choices(&s, Some(&layer));
        assert!(file.contains(&("upscaler", "dlss".into())));
        assert!(file.contains(&("upscaler_mode", "quality".into())));
        let e = environment(&s, &layer, true, "20260101-000000");
        let get = |k: &str| e.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("LARP_NGX_CORE"), Some(dll.display().to_string().as_str()));
        assert_eq!(get("LARP_DLSS_PATH"), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn helixsr_preset_k_is_ngx_core_only_when_built_and_chosen() {
        let d = scratch("helixsr-k");
        let mut s = Settings::default();
        s.set("game_dir", "D:\\G");
        s.set("upscaler", "dlss quality");
        let layer = layer_in(&d, true, false);
        let helixsr = d.join("bin").join("helixsr");
        let k = helixsr.join("k");
        std::fs::create_dir_all(&k).unwrap();
        std::fs::write(helixsr.join("helixsr.dll"), b"x").unwrap();
        let core = |s: &Settings| {
            environment(s, &layer, true, "20260101-000000").into_iter().find(|(n, _)| n == "LARP_NGX_CORE").map(|(_, v)| v)
        };
        let model_e = Some(helixsr.join("helixsr.dll").display().to_string());
        // Chosen, not built (its DLL without its weights): Model E.
        s.set("dlss_model", "k");
        std::fs::write(k.join("helixsr.dll"), b"x").unwrap();
        std::fs::write(k.join("helixsr_modelk_kernels.pak"), b"x").unwrap();
        assert_eq!(helixsr_k_dll(Some(&layer)), None);
        assert_eq!(core(&s), model_e);
        // Built and chosen: Preset K's DLL.
        std::fs::write(k.join("helixsr_modelk_weights.bin"), b"x").unwrap();
        assert_eq!(core(&s), Some(k.join("helixsr.dll").display().to_string()));
        // Built, Model E chosen (the default).
        s.set("dlss_model", "e");
        assert_eq!(core(&s), model_e);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn intel_frame_generation_is_asked_for_by_variable_once_got() {
        let d = scratch("xess");
        let mut s = Settings::default();
        s.set("frame_generation", "xess 3x");
        // Not got: nothing asked of the layer, and the game's own frame generation is off.
        let e = environment(&s, &layer_in(&d, true, false), true, "20260101-000000");
        assert!(!e.iter().any(|(n, _)| n == "LARP_XESS_FG"));
        let mut file = Values::new();
        frame_generation(&mut file, s.get("frame_generation"), None);
        assert_eq!(file, vec![("frame_generation", "off".to_owned())]);
        // Got: its multiplier and its folder.
        let xess = d.join("bin").join("xess");
        std::fs::create_dir_all(&xess).unwrap();
        std::fs::write(xess.join("libxess_fg.dll"), b"x").unwrap();
        std::fs::write(xess.join("libxell.dll"), b"x").unwrap();
        // Got, files written: its folder as a variable, the multiplier in the menu's file (F10
        // changes it there), not as a variable, which would fix it in F10.
        let layer = layer_in(&d, true, false);
        let e = environment(&s, &layer, true, "20260101-000000");
        let get = |k: &str| e.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("LARP_XESS_FG"), None);
        assert_eq!(get("LARP_XESS_PATH"), Some(xess.display().to_string().as_str()));
        let (_, menu) = menu_choices(&s, Some(&layer));
        assert!(menu.contains(&("xess_fg", "3".to_owned())));
        // No files written: the multiplier as a variable.
        let e = environment(&s, &layer, false, "20260101-000000");
        assert!(e.iter().any(|(n, v)| n == "LARP_XESS_FG" && v == "3"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn f10s_intel_frame_generation_and_fsr_version_read_back() {
        let d = scratch("xess-sync");
        let layer = layer_in(&d, true, false);
        let xess = d.join("bin").join("xess");
        std::fs::create_dir_all(&xess).unwrap();
        std::fs::write(xess.join("libxess_fg.dll"), b"x").unwrap();
        std::fs::write(xess.join("libxell.dll"), b"x").unwrap();
        let game = d.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("MicrosoftGame.config"), r#"<Game><StoreId>x</StoreId><TitleId>7952987A</TitleId></Game>"#).unwrap();
        let mut s = Settings::default();
        s.set("game_dir", game.display().to_string());
        s.set("frame_generation", "fsr 2x");
        let data = layer.home.join("data").join("7952987A");
        let (file, menu) = menu_choices(&s, Some(&layer));
        assert!(menu.contains(&("xess_fg", "0".to_owned())) && menu.contains(&("fsr_version", "newest".to_owned())));
        set_ini_values(&data.join("settings.ini"), &file).unwrap();
        set_ini_values(&data.join("menu_style.ini"), &menu).unwrap();
        assert!(sync_from_game(&mut s.clone(), Some(&layer)).is_empty());
        // F10 turns Intel's on at 4x and picks FSR 3.1.
        set_ini_values(&data.join("menu_style.ini"), &vec![("xess_fg", "4".into()), ("fsr_version", "3.1".into())]).unwrap();
        sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("frame_generation"), "xess 4x");
        assert_eq!(s.get("fsr_version"), "3.1");
        // F10 turns it off, the game's own off too: off.
        set_ini_values(&data.join("menu_style.ini"), &vec![("xess_fg", "0".into())]).unwrap();
        set_ini_values(&data.join("settings.ini"), &vec![("frame_generation", "off".into())]).unwrap();
        sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("frame_generation"), "off");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn four_storage_workers_on_five_to_eight_logical_processors() {
        assert_eq!(storage_workers(8), Some(4));
        assert_eq!(storage_workers(5), Some(4));
        // As many as the layer's own, or more processors than were measured: the layer's choice.
        assert_eq!(storage_workers(4), None);
        assert_eq!(storage_workers(12), None);
        assert_eq!(storage_workers(16), None);
        assert_eq!(storage_workers(24), None);
        assert_eq!(storage_workers(0), None);
        assert_eq!(steady_workers(16), Some(8));
        assert_eq!(steady_workers(12), Some(8));
        assert_eq!(steady_workers(8), None);
        assert_eq!(steady_workers(24), None);
    }

    #[test]
    fn pipeline_workers_beside_the_game_by_processors() {
        assert_eq!(background_pipeline_workers(0), 2);
        assert_eq!(background_pipeline_workers(4), 2);
        assert_eq!(background_pipeline_workers(8), 2);
        assert_eq!(background_pipeline_workers(12), 3);
        assert_eq!(background_pipeline_workers(16), 4);
        assert_eq!(background_pipeline_workers(32), 4);
    }

    #[test]
    fn the_042_defaults_reach_the_layer() {
        let d = scratch("env042");
        let mut s = Settings::default();
        s.set("game_dir", "D:\\G");
        let e = environment(&s, &layer_in(&d, false, false), true, "20260101-000000");
        let get = |e: &[(String, String)], k: &str| e.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        assert_eq!(get(&e, "LARP_MESH_RECORDS_BATCH").as_deref(), Some("128"));
        assert_eq!(get(&e, "LARP_RECORDS_CORNER_WEIGHTS").as_deref(), Some("1"));
        assert_eq!(get(&e, "LARP_AMBIENT_FLOOR").as_deref(), Some("0.15"));
        assert_eq!(get(&e, "LARP_AMBIENT_AO").as_deref(), Some("1.5"));
        // The layer's own light, and 32 asked for by name (the layer's own is 128 now).
        s.set("interior_light", "game");
        s.set("mesh_batch", "32");
        let e = environment(&s, &layer_in(&d, false, false), true, "20260101-000000");
        assert!(get(&e, "LARP_AMBIENT_FLOOR").is_none() && get(&e, "LARP_AMBIENT_AO").is_none());
        assert_eq!(get(&e, "LARP_MESH_RECORDS_BATCH").as_deref(), Some("32"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_intro_is_skipped_only_when_chosen_and_extra_has_the_last_word() {
        let d = scratch("intro");
        let mut s = Settings::default();
        s.set("game_dir", "D:\\G");
        let get = |s: &Settings, k: &str| {
            let e = environment(s, &layer_in(&d, false, false), true, "20260101-000000");
            e.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone())
        };
        assert_eq!(s.get("skip_intro"), "off");
        assert!(get(&s, "AURIX_SKIP_INTRO").is_none());
        s.set("skip_intro", "on");
        assert_eq!(get(&s, "AURIX_SKIP_INTRO").as_deref(), Some("1"));
        s.set("extra", "AURIX_SKIP_INTRO=0");
        assert_eq!(get(&s, "AURIX_SKIP_INTRO").as_deref(), Some("0"));
        // Ray tracing: on by default (nothing set), off by the choice.
        s.set("extra", "");
        assert_eq!(s.get("ray_tracing"), "on");
        assert!(get(&s, "LARP_RAY_QUERIES").is_none());
        s.set("ray_tracing", "off");
        assert_eq!(get(&s, "LARP_RAY_QUERIES").as_deref(), Some("0"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn extra_variables_come_last_and_replace_earlier_ones() {
        let d = scratch("env");
        let mut s = Settings::default();
        s.set("game_dir", "D:\\G");
        s.set("audio_lock", "off");
        s.set("extra", "larp_audio_lock=1; LARP_X = y ;bad=1; LARP_=z; AURIX_=z; aurix_ab=2; LARP_DSTORAGE_WORKERS=6");
        let e = environment(&s, &layer_in(&d, false, false), true, "20260101-000000");
        let get = |k: &str| e.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(get("LARP_GAME_DIR"), Some("D:\\G"));
        assert_eq!(get("LARP_AUDIO_LOCK"), Some("1"));
        assert_eq!(get("LARP_X"), Some("y"));
        assert_eq!(get("LARP_AB"), Some("2"));
        // An AURIX name reaches the game as itself too, which the AURIX switches are read by.
        assert_eq!(get("AURIX_AB"), Some("2"));
        assert!(get("AURIX_X").is_none());
        // The storage workers the launcher may pick give way to `extra`'s.
        assert_eq!(get("LARP_DSTORAGE_WORKERS"), Some("6"));
        assert_eq!(e.iter().filter(|(n, _)| n == "LARP_DSTORAGE_WORKERS").count(), 1);
        // The 1:1 camera's mouse and keyboard is off by default: the built-in one (Classic PC) is the keyboard.
        assert_eq!(get("LARP_MNK"), Some("0"));
        assert_eq!(e.iter().filter(|(n, _)| n.eq_ignore_ascii_case("LARP_AUDIO_LOCK")).count(), 1);
        assert!(get("BAD").is_none() && get("LARP_").is_none());
        let a = arguments(&s);
        assert_eq!(a[0], "run");
        assert_eq!(a[3..5], ["--console".to_owned(), "series-s".to_owned()]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn what_the_f10_menu_changed_is_taken_back_and_unknown_values_leave_the_launchers() {
        let d = scratch("sync");
        let game = d.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join("MicrosoftGame.config"), "<Game><TitleId>7952987A</TitleId></Game>").unwrap();
        let layer = layer_in(&d, true, false);
        let mut s = Settings::default();
        // The base's defaults, which this test starts from (AURIX's are its preset).
        s.set("upscaler", "fsr balanced");
        s.set("window_mode", "windowed");
        s.set("perf_panel", "off");
        s.set("game_dir", game.display().to_string());
        let data = layer.home.join("data").join("7952987A");
        let (file, menu) = menu_choices(&s, Some(&layer));
        set_ini_values(&data.join("settings.ini"), &file).unwrap();
        set_ini_values(&data.join("menu_style.ini"), &menu).unwrap();
        // What the launcher wrote reads back as it is.
        assert!(sync_from_game(&mut s.clone(), Some(&layer)).is_empty());
        // The F10 menu's changes.
        set_ini_values(
            &data.join("settings.ini"),
            &vec![
                ("upscaler_mode", "quality".into()),
                ("frame_rate", "60".into()),
                ("borderless", "on".into()),
                ("upscaler_sharpening", "0.3".into()),
                ("exposure", "-1.0".into()),
                ("texture_detail", "1 level down".into()),
            ],
        )
        .unwrap();
        set_ini_values(&data.join("menu_style.ini"), &vec![("perf_overlay", "mini".into()), ("prompts", "xbox".into())]).unwrap();
        let before_sharp = s.get("sharpening").to_owned();
        let changed = sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("upscaler"), "fsr quality");
        assert_eq!(s.get("frame_rate"), "60");
        assert_eq!(s.get("window_mode"), "borderless");
        assert_eq!(s.get("sharpening"), before_sharp, "0.3 is no launcher choice");
        assert_eq!(exposure(s.get("exposure")), "-1.0");
        assert_eq!(s.get("texture_detail"), "1 level down");
        assert_eq!(s.get("perf_panel"), "small");
        assert_eq!(s.get("prompts"), "xbox");
        assert_eq!(s.get("lens_flares"), "soft", "AURIX's default, written and read back");
        set_ini_values(&data.join("settings.ini"), &vec![("lens_flares", "off".into())]).unwrap();
        sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("lens_flares"), "off", "F10's choice taken back");
        assert_eq!(menu_choices(&s, Some(&layer)).0.iter().find(|(k, _)| *k == "lens_flares").map(|(_, v)| v.as_str()), Some("off"));
        assert!(changed.contains(&"upscaler") && !changed.contains(&"sharpening"));
        // Intel's frame generation with no line for it in the menu's file (a file from before
        // 0.4.3): kept while the game's files say their own is off.
        s.set("frame_generation", "xess 2x");
        let menu_file = data.join("menu_style.ini");
        let text = std::fs::read_to_string(&menu_file).unwrap();
        let kept: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with("xess_fg")).collect();
        std::fs::write(&menu_file, kept.join("\r\n")).unwrap();
        sync_from_game(&mut s, Some(&layer));
        assert_eq!(s.get("frame_generation"), "xess 2x");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_keyboard_scheme_chosen_writes_the_profile_and_keeps_the_options() {
        let d = scratch("keyboard");
        let layer = layer_in(&d, true, false);
        let path = controls_ini(&layer);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "sensitivity = 0.25\r\nkeyboard_driving = 1\r\njump = J\r\nprofile = custom\r\n").unwrap();
        let mut s = Settings::default();
        assert_eq!(s.get("keyboard"), "classic");
        assert!(apply_keyboard(&s, &layer).unwrap());
        let t = std::fs::read_to_string(&path).unwrap();
        assert!(t.contains("sensitivity = 0.25") && t.contains("keyboard_driving = 1") && t.contains("profile = classic"), "{t}");
        assert!(!t.contains("jump"), "{t}");
        assert!(path.parent().unwrap().join("controls.before-classic.ini").is_file());
        // Already Classic: nothing written.
        assert!(!apply_keyboard(&s, &layer).unwrap());
        // The 1:1 camera's: the file is left alone, and its switch goes on.
        s.set("keyboard", "darner");
        assert!(!apply_keyboard(&s, &layer).unwrap());
        let (file, _) = menu_choices(&s, Some(&layer));
        assert!(file.contains(&("darner_mouse", "on".into())));
        let e = environment(&s, &layer, true, "x");
        assert!(e.iter().any(|(n, v)| n == "LARP_MNK" && v == "1"));
        assert!(e.iter().any(|(n, v)| n == "LARP_CONTROLS_INI" && *v == path.display().to_string()));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_older_launcher_file_keeps_the_one_to_one_scheme() {
        assert_eq!(Settings::parse("darner_mouse = on\r\n").get("keyboard"), "darner");
        assert_eq!(Settings::parse("darner_mouse = off\r\n").get("keyboard"), "classic");
        assert_eq!(Settings::parse("darner_mouse = on\r\nkeyboard = modern\r\n").get("keyboard"), "modern");
    }
}
