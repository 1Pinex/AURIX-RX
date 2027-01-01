//! `launcher.ini`: the launcher's choices, as `launcher.ps1` kept them (the same keys, order and
//! format as the base launcher's, so that a folder moves between the two keeping every choice).
//! A line `key = value`; unknown keys are dropped, a key missing takes its default.
//!
//! AURIX's defaults are its "Visual nativo" preset (the game's own upscaler and TAA at 100%,
//! 60 FPS, in a window (0.4.36), full textures, the performance panel on), not the base's; and the
//! update check is off (AURIX does not install the official release over its folder).

use std::path::Path;

/// Every key with its default, in the order they are written.
pub const DEFAULTS: &[(&str, &str)] = &[
    ("ui_language", ""),
    ("game_dir", ""),
    ("console", "series-s"),
    ("language", "auto"),
    ("skip_intro", "off"),
    ("window_mode", "windowed"),
    ("resolution", "1920x1080"),
    ("screen_size", "on"),
    ("frame_rate", "60"),
    // AURIX 0.4.26: the smooth pace (`AURIX_SMOOTH`): off, auto or frames a second on the screen.
    ("smooth", "off"),
    ("hdr", "off"),
    ("exposure", "0"),
    ("upscaler", "game native"),
    ("fsr_version", "newest"),
    ("dlss_model", "e"),
    // AURIX 0.4.2: FSR's sharpening at 0.4: 0.6 and over can draw a rim along a shadow's
    // edge (seen in 0.4.1's test, not measured apart).
    ("sharpening", "0.4"),
    ("frame_generation", "off"),
    ("texture_detail", "1 level down"),
    ("stream_budget", "default"),
    // AURIX 0.4.2: the least anisotropic filtering (`LARP_ANISOTROPY`); `game` is the title's own.
    ("anisotropy", "8"),
    // AURIX 0.4.34, experimental: the game's own ray tracing on a card that has it; off: the
    // light of cards without it (`LARP_RAY_QUERIES=0`).
    ("ray_tracing", "on"),
    // AURIX 0.4.2: the world's load for an 8 GB card, for the frame rate: 0.4.1's 80% and 65%
    // ran the street at 13 to 15 frames a second on an RX 5700 XT. The layer's own is 100%.
    ("draw_scale", "60%"),
    ("crowd_density", "50%"),
    ("traffic_density", "50%"),
    // AURIX 0.4.2: the light in a room with no lamp on (`play::interior_light`).
    ("interior_light", "soft"),
    // AURIX 0.4.5: the glare of the sun on the lens at half (`soft`); F10 > Picture turns it off
    // or back to the title's own.
    ("lens_flares", "soft"),
    ("input", "auto"),
    ("keyboard", "classic"),
    ("darner_mouse", "off"),
    ("mouse_sens", "1.0"),
    ("invert_y", "off"),
    ("prompts", "auto"),
    ("ds_triggers", "off"),
    // AURIX 0.4.32: the launcher's version for a pad, opened by its middle button pressed twice (off: no pad is looked at),
    // on the whole screen or in the window, its sounds and how loud they are, of a hundred.
    ("pad_mode", "on"),
    ("pad_full", "on"),
    ("pad_sound", "on"),
    ("pad_volume", "70"),
    ("first_person", "off"),
    // AURIX 0.4.9: AMD Anti-Lag 2 (F10 > Picture, the same key there): on, off by itself while
    // frame generation runs; a card of another make ignores it.
    ("anti_lag", "on"),
    ("perf_panel", "on"),
    // AURIX 0.4.5: the window's see-through background (`off`: opaque).
    ("glass", "on"),
    // 0.4.32: how much of what is behind shows, of a hundred (the choices F10 has for its own).
    ("glass_see", "20"),
    ("audio_lock", "auto"),
    ("metrics", "off"),
    ("pipelines_all", "on"),
    // AURIX 0.4.4: a draw whose new pipeline is not made yet waits 4 ms a frame at most and is
    // drawn a frame or two late, in place of holding the frame (the short drops to 1 frame a second).
    ("pipeline_wait", "4"),
    ("mesh_batch", "128"),
    // AURIX 0.4.6: the mods folder's .dll and .asi loaded at the start (`off`: `LARP_NO_MODS`).
    ("mods", "on"),
    ("extra", ""),
    ("close_on_play", "on"),
    ("last_tab", "game"),
    ("nv_heap", "ask"),
    ("nv_heap_crash", "0"),
    ("update_check", "on"),
    ("saves_import", "ask"),
    ("crash_seen", "0"),
    // AURIX: the version of the factory choices this file holds ([`Settings::adopt_aurix_041`]).
    ("aurix_defaults", ""),
    // AURIX: the last session's frame rate, read from the layer's log ([`crate::perf::Last`]).
    ("perf_last", ""),
    // AURIX 0.4.7: what is new and not seen yet ([`crate::news`]), and the downloads the player
    // said no to (their marks stay away).
    ("news_from", ""),
    ("news_seen", ""),
    ("parts_skipped", ""),
];

/// The keys a Reset puts back to their defaults: every choice of the pages (the game folder is
/// kept by the caller); the language of the launcher and the hidden keys are not touched.
pub const RESET_KEEPS: &[&str] = &["ui_language", "game_dir", "last_tab", "nv_heap", "nv_heap_crash", "update_check", "saves_import", "crash_seen", "aurix_defaults", "perf_last", "news_from", "news_seen", "parts_skipped"];

/// A choice's default.
pub fn default_of(key: &str) -> &'static str {
    DEFAULTS.iter().find(|d| d.0 == key).map_or("", |d| d.1)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    values: Vec<(&'static str, String)>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { values: DEFAULTS.iter().map(|&(k, v)| (k, v.to_owned())).collect() }
    }
}

impl Settings {
    pub fn get(&self, key: &str) -> &str {
        self.values.iter().find(|(k, _)| *k == key).map_or("", |(_, v)| v.as_str())
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        if let Some(slot) = self.values.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = value.into();
        }
    }

    /// The keys whose value is another in `other`.
    #[cfg(test)]
    pub fn differences(&self, other: &Settings) -> Vec<&'static str> {
        DEFAULTS.iter().map(|d| d.0).filter(|k| self.get(k) != other.get(k)).collect()
    }

    pub fn on(&self, key: &str) -> bool {
        self.get(key) == "on"
    }

    /// The defaults with every line of `text` that names a known key (`key = value`).
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        let mut keyboard = false;
        for line in text.lines() {
            let line = line.trim_start_matches('\u{feff}');
            let Some((key, value)) = line.split_once('=') else { continue };
            let key = key.trim();
            if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
                continue;
            }
            keyboard |= key == "keyboard";
            s.set(key, value.trim());
        }
        // A file from before the keyboard's scheme was chosen: the 1:1 camera's where its switch was on.
        if !keyboard && !text.trim().is_empty() {
            s.set("keyboard", if s.on("darner_mouse") { "darner" } else { "classic" });
        }
        s
    }

    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn text(&self) -> String {
        let mut out = String::from("; AURIX launcher settings (written by the AURIX Launcher)\r\n");
        for (k, v) in &self.values {
            out.push_str(k);
            out.push_str(" = ");
            out.push_str(v);
            out.push_str("\r\n");
        }
        out
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.text())
    }

    /// The file at `path`, when another program changed its choices since the launcher last read
    /// or wrote it (`saved`): a preset applied while the launcher was open. None while it holds
    /// what the launcher knows (in any layout), or when it cannot be read.
    pub fn changed_on_disk(path: &Path, saved: &Settings) -> Option<Settings> {
        let text = std::fs::read_to_string(path).ok()?;
        if text == saved.text() {
            return None;
        }
        let read = Settings::parse(&text);
        (read != *saved).then_some(read)
    }

    /// A folder that ran AURIX's preset through the base launcher (FSR native, with
    /// `LARP_UPSCALER=dlss` in `extra` asking the game for DLSS over it): the same as AURIX's own
    /// choice, `game native`, with that piece taken out of `extra` (the others stay). Whether it
    /// changed anything. Only the native mode: another mode under that variable was the title's
    /// own at that mode's size, which AURIX has no choice for.
    pub fn adopt_old_preset(&mut self) -> bool {
        if !matches!(self.get("upscaler"), "fsr native" | "dlss native") {
            return false;
        }
        let pieces: Vec<&str> = self.get("extra").split(';').map(str::trim).filter(|p| !p.is_empty()).collect();
        let is_preset = |p: &&str| {
            p.split_once('=').is_some_and(|(k, v)| {
                (k.trim().eq_ignore_ascii_case("LARP_UPSCALER") || k.trim().eq_ignore_ascii_case("AURIX_UPSCALER")) && v.trim().eq_ignore_ascii_case("dlss")
            })
        };
        if !pieces.iter().any(is_preset) {
            return false;
        }
        let rest: Vec<&str> = pieces.into_iter().filter(|p| !is_preset(p)).collect();
        let extra = rest.join("; ");
        self.set("upscaler", crate::play::GAME_NATIVE);
        self.set("extra", extra);
        true
    }

    /// A file with 0.4.0's factory choices for the world and its streaming, unchanged (2000 MB,
    /// textures 2 levels down, 50% draw distance, people and cars), takes 0.4.1's for an 8 GB
    /// card, once: the file is then marked ([`DEFAULTS`] `aurix_defaults`), so a player who
    /// picks those values again keeps them. Any of them changed: the player's own, kept. Whether
    /// it changed anything.
    pub fn adopt_aurix_041(&mut self) -> bool {
        const OLD: &[(&str, &str)] = &[
            ("texture_detail", "2 levels down"),
            ("stream_budget", "2000"),
            ("draw_scale", "50%"),
            ("crowd_density", "50%"),
            ("traffic_density", "50%"),
        ];
        const NEW: &[(&str, &str)] = &[
            ("texture_detail", "1 level down"),
            ("stream_budget", "default"),
            ("draw_scale", "80%"),
            ("crowd_density", "65%"),
            ("traffic_density", "65%"),
        ];
        if matches!(self.get("aurix_defaults"), "041" | "042" | "043") {
            return false;
        }
        self.set("aurix_defaults", "041");
        if !OLD.iter().all(|&(k, v)| self.get(k) == v) {
            return false;
        }
        for &(k, v) in NEW {
            self.set(k, v);
        }
        true
    }

    /// AURIX 0.4.2's factory choices over 0.4.1's, each where it is still 0.4.1's (a player's
    /// own stays), once: the file is then marked `042`. The world (80% draw distance, 65% people
    /// and cars) for the frame rate; FSR's sharpening (1 or 0.6) to 0.4; mesh batches of 32 to
    /// 128; and the variables of the older layer that this one has not (`LARP_MESH_REUSE_ARGS`,
    /// `LARP_AMBIENT_DAYLIGHT`, `LARP_AMBIENT_ROOMS`) out of `extra`. Whether the world or the
    /// sharpening changed: the game's files are to be written to match ([`crate::play::write_world`],
    /// [`crate::play::write_upscaler`]).
    pub fn adopt_aurix_042(&mut self) -> (bool, bool) {
        if matches!(self.get("aurix_defaults"), "042" | "043") {
            return (false, false);
        }
        self.set("aurix_defaults", "042");
        let world_041 = [("draw_scale", "80%"), ("crowd_density", "65%"), ("traffic_density", "65%")];
        let world = world_041.iter().all(|&(k, v)| self.get(k) == v);
        if world {
            for (k, v) in [("draw_scale", "60%"), ("crowd_density", "50%"), ("traffic_density", "50%")] {
                self.set(k, v);
            }
        }
        let sharp = matches!(self.get("sharpening"), "1" | "0.6");
        if sharp {
            self.set("sharpening", "0.4");
        }
        if self.get("mesh_batch") == "32" {
            self.set("mesh_batch", "128");
        }
        const GONE: [&str; 3] = ["LARP_MESH_REUSE_ARGS", "LARP_AMBIENT_DAYLIGHT", "LARP_AMBIENT_ROOMS"];
        let extra = self.get("extra").to_owned();
        let kept: Vec<&str> = extra
            .split(';')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .filter(|p| !GONE.iter().any(|g| p.split_once('=').is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(g))))
            .collect();
        self.set("extra", kept.join("; "));
        (world, sharp)
    }

    /// AURIX 0.4.4's factory choice over the earlier ones, where it is still theirs (a player's own
    /// stays), once: the file is then marked `043`. The wait for a pipeline not made yet, `off`
    /// (the frame held until it is made, up to seconds), to 4 ms a frame. Whether it changed.
    pub fn adopt_aurix_043(&mut self) -> bool {
        if self.get("aurix_defaults") == "043" {
            return false;
        }
        self.set("aurix_defaults", "043");
        if self.get("pipeline_wait") != "off" {
            return false;
        }
        self.set("pipeline_wait", "4");
        true
    }

    /// AURIX 0.4.6: the variables in `extra` under AURIX's name (`LARP_X=1` as `AURIX_X=1`), which
    /// the launcher passes on as the layer's. Whether it changed anything.
    pub fn adopt_aurix_names(&mut self) -> bool {
        let extra = self.get("extra").to_owned();
        let renamed: Vec<String> = extra
            .split(';')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(|p| match p.get(..5) {
                Some(head) if head.eq_ignore_ascii_case("LARP_") => format!("AURIX_{}", &p[5..]),
                _ => p.to_owned(),
            })
            .collect();
        let renamed = renamed.join("; ");
        if renamed == extra {
            return false;
        }
        self.set("extra", renamed);
        true
    }

    /// The choices back to their defaults, but the game folder (`game_dir`) and what
    /// [`RESET_KEEPS`] names.
    pub fn reset(&mut self, game_dir: &str) {
        for (k, v) in DEFAULTS {
            if !RESET_KEEPS.contains(k) {
                self.set(k, *v);
            }
        }
        self.set("game_dir", game_dir);
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_040_factory_world_moves_to_041_once_and_a_players_own_stays() {
        let old = "texture_detail = 2 levels down\r\nstream_budget = 2000\r\ndraw_scale = 50%\r\n\
                   crowd_density = 50%\r\ntraffic_density = 50%\r\n";
        let mut s = Settings::parse(old);
        assert!(s.adopt_aurix_041());
        assert_eq!(
            ["texture_detail", "stream_budget", "draw_scale", "crowd_density", "traffic_density"].map(|k| s.get(k)),
            ["1 level down", "default", "80%", "65%", "65%"]
        );
        // Marked: the old values chosen again are kept.
        let mut again = Settings::parse(&s.text().replace("80%", "50%"));
        assert!(!again.adopt_aurix_041());
        assert_eq!(again.get("draw_scale"), "50%");
        // A player who changed one: nothing moves, the file is marked.
        let mut own = Settings::parse(&old.replace("stream_budget = 2000", "stream_budget = 3000"));
        assert!(!own.adopt_aurix_041());
        assert_eq!(own.get("draw_scale"), "50%");
        assert_eq!(own.get("aurix_defaults"), "041");
    }

    use super::*;

    #[test]
    fn the_041_factory_choices_move_to_042_once_and_a_players_own_stay() {
        let old = "draw_scale = 80%\r\ncrowd_density = 65%\r\ntraffic_density = 65%\r\nsharpening = 0.6\r\n\
                   mesh_batch = 32\r\naurix_defaults = 041\r\nextra = LARP_MESH_REUSE_ARGS=1; LARP_MESH_SKIP_BINDS=1; \
                   LARP_AMBIENT_DAYLIGHT=1; LARP_AMBIENT_ROOMS=1; LARP_X=2\r\n";
        let mut s = Settings::parse(old);
        assert!(!s.adopt_aurix_041());
        assert_eq!(s.adopt_aurix_042(), (true, true));
        assert_eq!(
            ["draw_scale", "crowd_density", "traffic_density", "sharpening", "mesh_batch"].map(|k| s.get(k)),
            ["60%", "50%", "50%", "0.4", "128"]
        );
        assert_eq!(s.get("extra"), "LARP_MESH_SKIP_BINDS=1; LARP_X=2");
        assert_eq!(s.get("aurix_defaults"), "042");
        // Marked: nothing moves again, and 0.4.1's step is not taken over it.
        let mut again = Settings::parse(&s.text().replace("60%", "80%"));
        assert_eq!(again.adopt_aurix_042(), (false, false));
        assert!(!again.adopt_aurix_041());
        assert_eq!(again.get("draw_scale"), "80%");
        // A player's own world and sharpening stay.
        let mut own = Settings::parse(&old.replace("crowd_density = 65%", "crowd_density = 85%").replace("0.6", "0.8"));
        assert_eq!(own.adopt_aurix_042(), (false, false));
        assert_eq!([own.get("draw_scale"), own.get("sharpening")], ["80%", "0.8"]);
    }

    #[test]
    fn the_pipeline_wait_moves_to_4_ms_once_and_a_players_own_stays() {
        let mut s = Settings::parse("pipeline_wait = off\r\naurix_defaults = 042\r\n");
        assert!(s.adopt_aurix_043());
        assert_eq!([s.get("pipeline_wait"), s.get("aurix_defaults")], ["4", "043"]);
        // Marked: `off` chosen again is kept, and the earlier steps are not taken over it.
        let mut again = Settings::parse(&s.text().replace("pipeline_wait = 4", "pipeline_wait = off"));
        assert!(!again.adopt_aurix_043());
        assert_eq!(again.adopt_aurix_042(), (false, false));
        assert!(!again.adopt_aurix_041());
        assert_eq!(again.get("pipeline_wait"), "off");
        // A player's own wait stays.
        let mut own = Settings::parse("pipeline_wait = 16\r\n");
        assert!(!own.adopt_aurix_043());
        assert_eq!(own.get("pipeline_wait"), "16");
        assert_eq!(Settings::default().get("pipeline_wait"), "4");
    }

    #[test]
    fn known_keys_are_read_unknown_ones_dropped_and_missing_ones_defaulted() {
        let s = Settings::parse("; comment\r\ngame_dir = D:\\Games\\x \r\nupscaler=dlss quality\nbogus = 1\nKEY = 2\n");
        assert_eq!(s.get("game_dir"), "D:\\Games\\x");
        assert_eq!(s.get("upscaler"), "dlss quality");
        assert_eq!(s.get("console"), "series-s");
        assert_eq!(s.get("bogus"), "");
        let back = Settings::parse(&s.text());
        assert_eq!(back, s);
    }

    #[test]
    fn the_variables_take_aurix_names() {
        let mut s = Settings::default();
        s.set("extra", "LARP_MESH_SKIP_BINDS=1; larp_x=2 ;AURIX_Y=3");
        assert!(s.adopt_aurix_names());
        assert_eq!(s.get("extra"), "AURIX_MESH_SKIP_BINDS=1; AURIX_x=2; AURIX_Y=3");
        assert!(!s.adopt_aurix_names());
    }

    #[test]
    fn the_old_launchers_preset_becomes_game_native() {
        let mut s = Settings::default();
        s.set("upscaler", "fsr native");
        s.set("extra", "LARP_UPSCALER=dlss");
        assert!(s.adopt_old_preset());
        assert_eq!(s.get("upscaler"), "game native");
        assert_eq!(s.get("extra"), "");
        // The other variables stay; a second time changes nothing.
        s.set("upscaler", "fsr native");
        s.set("extra", "LARP_X=1; larp_upscaler = DLSS ;LARP_Y=2");
        assert!(s.adopt_old_preset());
        assert_eq!(s.get("extra"), "LARP_X=1; LARP_Y=2");
        assert!(!s.adopt_old_preset());
        // Another mode, or no such variable: left as it is.
        s.set("upscaler", "fsr quality");
        s.set("extra", "LARP_UPSCALER=dlss");
        assert!(!s.adopt_old_preset());
        s.set("upscaler", "fsr native");
        s.set("extra", "LARP_UPSCALER=fsr");
        assert!(!s.adopt_old_preset());
        assert_eq!(s.get("upscaler"), "fsr native");
    }

    #[test]
    fn reset_keeps_the_folder_and_the_hidden_keys() {
        let mut s = Settings::default();
        s.set("upscaler", "game taa");
        s.set("crash_seen", "42");
        s.set("ui_language", "pt");
        s.reset("C:\\g");
        assert_eq!(s.get("upscaler"), "game native");
        assert_eq!(s.get("crash_seen"), "42");
        assert_eq!(s.get("ui_language"), "pt");
        assert_eq!(s.get("game_dir"), "C:\\g");
    }

    #[test]
    fn a_file_changed_by_another_program_is_read_back_and_its_own_is_not() {
        let dir = std::env::temp_dir().join(format!("aurix-settings-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("launcher.ini");
        let mut saved = Settings::default();
        saved.set("resolution", "default");
        // Nothing there: nothing to take.
        let _ = std::fs::remove_file(&path);
        assert_eq!(Settings::changed_on_disk(&path, &saved), None);
        // What the launcher wrote.
        saved.save(&path).unwrap();
        assert_eq!(Settings::changed_on_disk(&path, &saved), None);
        // The same choices in another layout (a script's LF lines, no header).
        let other_layout = saved.text().replace("\r\n", "\n").replacen("; AURIX launcher settings (written by the AURIX Launcher)\n", "", 1);
        std::fs::write(&path, &other_layout).unwrap();
        assert_eq!(Settings::changed_on_disk(&path, &saved), None);
        // A preset applied while the launcher was open.
        std::fs::write(&path, other_layout.replace("resolution = default", "resolution = 2560x1440")).unwrap();
        let read = Settings::changed_on_disk(&path, &saved).expect("the preset is seen");
        assert_eq!(read.get("resolution"), "2560x1440");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
