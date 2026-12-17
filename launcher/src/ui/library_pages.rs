//! The pages of what the game keeps: Saves, Mods and Logs.

use super::widgets::*;
use super::*;

/// The logs shown, and their names' text keys.
const LOG_FILES: [(&str, &str); 3] = [("play.log", "lg_live"), ("play-previous.log", "lg_previous"), ("prepare.log", "lg_prepare")];

impl App {
    /// AURIX 0.4.6: the game's saves, and copies of them.
    pub(super) fn page_saves(&mut self, ui: &mut egui::Ui) {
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
        let bw = ["b_open", "b_backup", "b_open_backups"].iter().map(|k| text_w(ui, self.t(k), strong()) + 32.0).fold(110.0, f32::max);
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
                        Ok(to) => self.note(fmt(self.t("m_backup_done"), &[&to.file_name().unwrap_or_default().to_string_lossy()]), Vec::new()),
                        Err(e) => self.say(fmt(self.t("m_backup_failed"), &[&e.to_string()]), Kind::Error),
                    }
                    self.saves_seen = None;
                }
            }
            _ => {}
        }
    }

    /// AURIX 0.4.6: the mods folder's mods, each on or off, and all of them.
    pub(super) fn page_mods(&mut self, ui: &mut egui::Ui) {
        let Some(layer) = self.root.layer.clone() else {
            ui.label(RichText::new(self.t("m_no_layer")).font(body()).color(c::MUTED));
            return;
        };
        let dir = library::mods_dir(&layer);
        if self.mods_seen.as_ref().is_none_or(|(t, _)| t.elapsed().as_secs() >= 3) {
            self.mods_seen = Some((std::time::Instant::now(), library::mods(&dir)));
        }
        let list = self.mods_seen.as_ref().map(|(_, l)| l.clone()).unwrap_or_default();
        let mut load = self.s.on("mods");
        card(ui, self.t("md_load"), self.t("md_load_note"), true, |ui| {
            toggle(ui, &mut load);
        });
        self.s.set("mods", if load { "on" } else { "off" });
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
                let mut switched: Option<library::Mod> = None;
        for m in &list {
            let mut v = m.on;
            card(ui, &m.name, "", all_on, |ui| {
                if toggle(ui, &mut v) {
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
    pub(super) fn page_logs(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(layer) = self.root.layer.clone() else {
            ui.label(RichText::new(self.t("m_no_layer")).font(body()).color(c::MUTED));
            return;
        };
        let logs = layer.home.join("logs");
        let name = LOG_FILES[self.log.which].0;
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
        let items: Vec<Seg> = LOG_FILES.iter().enumerate().map(|(n, (_, key))| Seg::new(self.t(key), n == self.log.which)).collect();
        let mut act = "";
        ui.horizontal(|ui| {
            if let Some(n) = segmented(ui, "log_file", &items) {
                if n != self.log.which {
                    self.log = LogView { follow: self.log.follow, problems: self.log.problems, which: n, ..Default::default() };
                }
            }
            ui.add_space(12.0);
            let (follow, problems) = (self.t("lg_follow"), self.t("lg_problems"));
            ui.add_space(10.0);
            ui.checkbox(&mut self.log.follow, RichText::new(follow).font(body()));
            ui.add_space(10.0);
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
                fmt(self.t("lg_count"), &[&paths::thousands((shown.len() - skip) as u64, self.lang.marks().0), &warns.to_string(), &errors.to_string()])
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
                self.note(self.t("lg_copied"), Vec::new());
            }
            "zip" => {
                if services::log_zip(&layer).is_none() {
                    self.say(self.t("m_no_zip"), Kind::Warning);
                }
            }
            _ => {}
        }
    }
}
