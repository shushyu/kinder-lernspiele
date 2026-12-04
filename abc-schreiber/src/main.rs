// Windows: kein Konsolenfenster in der Release-Version
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod page;
mod sound;
mod woerter;

use ab_glyph::FontRef;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2,
    pos2, vec2,
};
use page::{Doc, Layout, Letter, PAGE_H, PAGE_W, Rgb};
use std::{collections::HashMap, path::PathBuf, sync::Arc, time::Duration};
use woerter::ABC;

pub struct Wort {
    pub text: &'static str,
    pub svg: &'static [u8],
}

// ---------- Farben ----------

const BG: Color32 = Color32::from_rgb(0xF4, 0xF1, 0xEA);
const INK: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x42);
const MUTED: Color32 = Color32::from_rgb(0x8A, 0x8F, 0x9C);
const PENDING: Color32 = Color32::from_rgb(0xC9, 0xCC, 0xD4);
const LIGHT: Color32 = Color32::from_rgb(0xEC, 0xEA, 0xE4);
const SAVE_GREEN: Color32 = Color32::from_rgb(0x3B, 0xB2, 0x73);
const WARN_RED: Color32 = Color32::from_rgb(0xE6, 0x39, 0x46);
const GOLD: Color32 = Color32::from_rgb(0xF5, 0xB8, 0x00);

/// (Kachel pastell, Akzent kräftig) – reihum pro Buchstabe, wie auf einer Anlauttabelle.
const THEMES: [(u32, u32); 8] = [
    (0xFDE7A6, 0xD97706),
    (0xC9E2FF, 0x2563EB),
    (0xFBD3E6, 0xDB2777),
    (0xC8F0DA, 0x059669),
    (0xE2DAFE, 0x7C3AED),
    (0xFFDCC0, 0xEA580C),
    (0xC4F1EC, 0x0D9488),
    (0xFFD0D0, 0xDC2626),
];

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn tile_col(l: usize) -> Color32 {
    hex(THEMES[l % THEMES.len()].0)
}
fn accent_col(l: usize) -> Color32 {
    hex(THEMES[l % THEMES.len()].1)
}
fn rgb(c: Color32) -> Rgb {
    Rgb(c.r(), c.g(), c.b())
}

// ---------- Zustand ----------

#[derive(PartialEq)]
enum Phase {
    Typing,
    Done { since: f64, letter_done: bool },
}

struct Particle {
    pos: Pos2,
    vel: Vec2,
    color: Color32,
    size: f32,
    born: f64,
    square: bool,
}

struct App {
    font: FontRef<'static>,
    sound: sound::Sound,
    ton: bool,
    /// true = GROSSBUCHSTABEN (wie auf den Tasten), false = normale Schreibweise
    gross: bool,
    letter: usize,
    word: usize,
    /// Wie viele Buchstaben des aktuellen Worts schon richtig getippt sind
    pos: usize,
    typed_at: Vec<f64>,
    last_progress: f64,
    card_since: f64,
    phase: Phase,
    /// geschaffte Wörter je Buchstabe in der aktuellen Runde (0..5)
    progress: [u8; 26],
    stars: [bool; 26],

    doc: Doc,
    lay: Layout,
    generation: u64,
    word_start: usize,
    tex_page: Option<(egui::TextureHandle, u64, u32)>,
    tex_img: HashMap<(usize, usize, u32), egui::TextureHandle>,

    particles: Vec<Particle>,
    rng: u64,
    toast: Option<(String, f64)>,
    confirm_new_until: f64,
    confirm_restart_until: f64,
    card_center: Pos2,
}

const SHEET_PAPER: Rgb = Rgb(0xFF, 0xFF, 0xFF);
const SHEET_PT: f32 = 64.0;

fn data_file() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("abc-schreiber")
        .join("fortschritt.txt")
}

fn pictures_dir() -> PathBuf {
    dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ABC-Schreiber")
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts
            .font_data
            .insert("andika".into(), Arc::new(egui::FontData::from_static(page::font_bytes())));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "andika".into());
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_theme(egui::Theme::Light);

        let font = page::font();
        let doc = Doc::new(SHEET_PAPER, SHEET_PT);
        let lay = page::layout(&font, &doc);
        let mut app = Self {
            font,
            sound: sound::Sound::new(),
            ton: true,
            gross: true,
            letter: 0,
            word: 0,
            pos: 0,
            typed_at: Vec::new(),
            last_progress: 0.0,
            card_since: 0.0,
            phase: Phase::Typing,
            progress: [0; 26],
            stars: [false; 26],
            doc,
            lay,
            generation: 0,
            word_start: 0,
            tex_page: None,
            tex_img: HashMap::new(),
            particles: Vec::new(),
            rng: 0x9E37_79B9_7F4A_7C15
                ^ std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos() as u64)
                    .unwrap_or(1),
            toast: None,
            confirm_new_until: 0.0,
            confirm_restart_until: 0.0,
            card_center: Pos2::ZERO,
        };
        app.load();
        app.word = app.progress[app.letter] as usize % 5;
        app
    }

    // ----- Fortschritt speichern/laden -----

    fn load(&mut self) {
        let Ok(s) = std::fs::read_to_string(data_file()) else { return };
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k {
                "buchstabe" => {
                    if let Some(i) = ABC.iter().position(|(c, _)| c.to_string() == v) {
                        self.letter = i;
                    }
                }
                "sterne" => {
                    for c in v.chars() {
                        if let Some(i) = ABC.iter().position(|(l, _)| *l == c) {
                            self.stars[i] = true;
                        }
                    }
                }
                "gross" => self.gross = v != "0",
                "ton" => self.ton = v != "0",
                _ => {
                    if let (Some(i), Ok(n)) = (ABC.iter().position(|(l, _)| l.to_string() == k), v.parse::<u8>()) {
                        self.progress[i] = n.min(4);
                    }
                }
            }
        }
    }

    fn save_progress(&self) {
        let mut s = format!(
            "buchstabe={}\ngross={}\nton={}\nsterne=",
            ABC[self.letter].0,
            self.gross as u8,
            self.ton as u8
        );
        for (i, (c, _)) in ABC.iter().enumerate() {
            if self.stars[i] {
                s.push(*c);
            }
        }
        s.push('\n');
        for (i, (c, _)) in ABC.iter().enumerate() {
            if self.progress[i] > 0 {
                s.push_str(&format!("{c}={}\n", self.progress[i]));
            }
        }
        let f = data_file();
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(f, s);
    }

    // ----- Wort -----

    fn current(&self) -> &'static Wort {
        &ABC[self.letter].1[self.word]
    }

    /// Zielwort in der gewählten Schreibweise.
    fn target(&self) -> Vec<char> {
        let t = self.current().text;
        if self.gross || matches!(t, "CD" | "ICE") {
            return t.chars().collect();
        }
        let mut cs = t.chars();
        let mut v: Vec<char> = cs.next().into_iter().collect();
        v.extend(cs.flat_map(|c| c.to_lowercase()));
        v
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    // ----- Blatt -----

    fn sheet_push(&mut self, ch: char, col: Rgb, now: f64) {
        let mut d = self.doc.clone();
        d.letters.push(Letter { ch, color: col });
        let mut lay = page::layout(&self.font, &d);
        if lay.overflow {
            // Blatt voll: automatisch speichern, neues Blatt, angefangenes Wort mitnehmen
            self.save_sheet(now, true);
            let mut nd = Doc::new(SHEET_PAPER, SHEET_PT);
            if ch != '\n' {
                nd.letters = self.doc.letters[self.word_start..].to_vec();
                nd.letters.push(Letter { ch, color: col });
            }
            self.word_start = 0;
            d = nd;
            lay = page::layout(&self.font, &d);
        }
        self.doc = d;
        self.lay = lay;
        self.generation += 1;
        if ch == '\n' {
            self.word_start = self.doc.letters.len();
        }
    }

    fn new_sheet(&mut self) {
        self.doc = Doc::new(SHEET_PAPER, SHEET_PT);
        self.lay = page::layout(&self.font, &self.doc);
        self.generation += 1;
        self.word_start = 0;
        // angefangenes Wort neu beginnen
        self.pos = 0;
        self.typed_at.clear();
    }

    fn save_sheet(&mut self, now: f64, auto: bool) {
        if self.doc.letters.iter().all(|l| l.ch == '\n') {
            if !auto {
                self.toast = Some(("Das Blatt ist noch leer".into(), now));
            }
            return;
        }
        let dir = pictures_dir();
        let name = format!("Blatt_{}.png", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
        let path = dir.join(&name);
        let res = std::fs::create_dir_all(&dir)
            .map_err(|e| e.into())
            .and_then(|_| page::export_png(&self.font, &self.doc, &path));
        self.toast = Some(match res {
            Ok(()) if auto => (format!("Blatt voll – gespeichert!\n{}", path.display()), now),
            Ok(()) => (format!("Gespeichert!\n{}", path.display()), now),
            Err(e) => (format!("Speichern ging nicht:\n{e}"), now),
        });
    }

    // ----- Eingabe -----

    fn key(&mut self, c: char, now: f64) {
        if self.phase != Phase::Typing {
            return;
        }
        let t = self.target();
        if self.pos >= t.len() {
            return;
        }
        let want = t[self.pos];
        let ok = c.to_uppercase().eq(want.to_uppercase());
        if !ok {
            return; // Falsche Taste: es passiert nichts.
        }
        let accent = accent_col(self.letter);
        self.sheet_push(want, rgb(accent), now);
        self.typed_at.push(now);
        if self.ton {
            self.sound.letter(self.pos);
        }
        self.pos += 1;
        self.last_progress = now;

        if self.pos == t.len() {
            self.sheet_push('\n', rgb(accent), now);
            let letter_done = self.word == 4;
            self.phase = Phase::Done { since: now, letter_done };
            if self.ton {
                if letter_done {
                    self.sound.letter_done();
                } else {
                    self.sound.word_done();
                }
            }
            self.burst(if letter_done { 110 } else { 45 }, now);
            if letter_done {
                self.progress[self.letter] = 0;
                self.stars[self.letter] = true;
            } else {
                self.progress[self.letter] = (self.word + 1) as u8;
            }
            self.save_progress();
        }
    }

    fn burst(&mut self, n: usize, now: f64) {
        let cols = [
            accent_col(self.letter),
            GOLD,
            hex(0x3BB273),
            hex(0x3A6EF0),
            hex(0xFF4FA3),
            hex(0x8338EC),
        ];
        for i in 0..n {
            let a = std::f32::consts::PI * (1.15 + 0.7 * self.rand()); // nach oben gefächert
            let sp = 320.0 + 520.0 * self.rand();
            let size = 8.0 + 8.0 * self.rand();
            let square = self.rand() > 0.5;
            self.particles.push(Particle {
                pos: self.card_center,
                vel: vec2(a.cos() * sp, a.sin() * sp),
                color: cols[i % cols.len()],
                size,
                born: now,
                square,
            });
        }
    }

    fn next_card(&mut self, now: f64, letter_done: bool) {
        if letter_done {
            self.letter = (self.letter + 1) % ABC.len();
            self.word = self.progress[self.letter] as usize % 5;
        } else {
            self.word += 1;
        }
        self.pos = 0;
        self.typed_at.clear();
        self.card_since = now;
        self.last_progress = now;
        self.phase = Phase::Typing;
        self.save_progress();
    }

    /// Alles zurücksetzen: Fortschritt, Sterne, Blatt – Start bei A.
    fn restart(&mut self, now: f64) {
        self.progress = [0; 26];
        self.stars = [false; 26];
        self.particles.clear();
        self.new_sheet();
        self.letter = 0;
        self.word = 0;
        self.card_since = now;
        self.last_progress = now;
        self.phase = Phase::Typing;
        self.save_progress();
    }

    fn select_letter(&mut self, l: usize, now: f64) {
        if self.pos > 0 {
            self.sheet_push('\n', rgb(accent_col(self.letter)), now);
        }
        self.letter = l;
        self.word = self.progress[l] as usize % 5;
        self.pos = 0;
        self.typed_at.clear();
        self.card_since = now;
        self.last_progress = now;
        self.phase = Phase::Typing;
        self.save_progress();
    }

    fn handle_input(&mut self, ctx: &egui::Context, now: f64) {
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            match e {
                egui::Event::Text(t) => {
                    for c in t.chars().filter(|c| c.is_alphanumeric()) {
                        self.key(c, now);
                    }
                }
                egui::Event::Key { key: egui::Key::S, pressed: true, modifiers, .. } if modifiers.command => {
                    self.save_sheet(now, false)
                }
                _ => {}
            }
        }
    }

    // ----- Oberfläche -----

    fn top_bar(&mut self, ui: &mut egui::Ui, now: f64) {
        ui.horizontal_centered(|ui| {
            ui.label(egui::RichText::new("ABC-Schreiber").size(22.0).color(INK));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if pill(ui, "Speichern", SAVE_GREEN, Color32::WHITE).clicked() {
                    self.save_sheet(now, false);
                }
                let confirming = now < self.confirm_new_until;
                let (label, fill, fg) = if confirming {
                    ("Wirklich?", WARN_RED, Color32::WHITE)
                } else {
                    ("Neues Blatt", LIGHT, INK)
                };
                if pill(ui, label, fill, fg).clicked() {
                    if confirming {
                        self.new_sheet();
                        self.confirm_new_until = 0.0;
                    } else {
                        self.confirm_new_until = now + 3.0;
                    }
                }
                let confirming = now < self.confirm_restart_until;
                let (label, fill, fg) = if confirming {
                    ("Wirklich?", WARN_RED, Color32::WHITE)
                } else {
                    ("Von vorn", LIGHT, INK)
                };
                if pill(ui, label, fill, fg)
                    .on_hover_text("Alles zurücksetzen und bei A anfangen")
                    .clicked()
                {
                    if confirming {
                        self.restart(now);
                        self.confirm_restart_until = 0.0;
                    } else {
                        self.confirm_restart_until = now + 3.0;
                    }
                }
                if speaker_button(ui, self.ton).clicked() {
                    self.ton = !self.ton;
                    self.save_progress();
                }
                let label = if self.gross { "ABC" } else { "Abc" };
                if pill(ui, label, LIGHT, INK)
                    .on_hover_text("Großbuchstaben (wie auf den Tasten) oder normale Schreibweise")
                    .clicked()
                {
                    self.gross = !self.gross;
                    self.save_progress();
                }
            });
        });
    }

    fn abc_strip(&mut self, ui: &mut egui::Ui, now: f64) {
        let full = ui.available_rect_before_wrap();
        let n = ABC.len() as f32;
        let gap = 6.0;
        let s = ((full.width() - 40.0) / n - gap).clamp(22.0, 44.0);
        let total = n * (s + gap) - gap;
        let mut x = full.center().x - total / 2.0;
        let y = full.center().y - s / 2.0;
        for (i, (c, _)) in ABC.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x, y), Vec2::splat(s));
            let resp = ui.interact(r, ui.scope_id().with(("abc", i)), Sense::CLICK);
            let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
            let p = ui.painter();
            let current = i == self.letter;
            let (fill, fg) = if current {
                (accent_col(i), Color32::WHITE)
            } else if self.stars[i] {
                (tile_col(i), INK)
            } else {
                (Color32::WHITE, INK)
            };
            let rr = r.expand(2.0 * h);
            p.rect_filled(rr, CornerRadius::same((s * 0.3) as u8), fill);
            if !current && !self.stars[i] {
                p.rect_stroke(rr, CornerRadius::same((s * 0.3) as u8), Stroke::new(1.0, hex(0xDDD9D0)), egui::StrokeKind::Inside);
            }
            p.text(r.center(), Align2::CENTER_CENTER, c.to_string(), FontId::proportional(s * 0.56), fg);
            if self.stars[i] {
                star(p, pos2(r.right() - s * 0.1, r.top() + s * 0.1), s * 0.24, GOLD);
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !current {
                self.select_letter(i, now);
            }
            x += s + gap;
        }
    }

    fn sheet_view(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let ppp = ui.ctx().pixels_per_point();
        let w_px = (rect.width() * ppp).round().max(1.0) as u32;
        let stale = match &self.tex_page {
            Some((_, g, w)) => *g != self.generation || *w != w_px,
            None => true,
        };
        if stale {
            let (rgba, w, h) = page::render(&self.font, &self.doc, &self.lay, w_px, 4);
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            match &mut self.tex_page {
                Some((tex, g, w)) => {
                    tex.set(img, egui::TextureOptions::LINEAR);
                    *g = self.generation;
                    *w = w_px;
                }
                None => {
                    let tex = ui.ctx().load_texture("blatt", img, egui::TextureOptions::LINEAR);
                    self.tex_page = Some((tex, self.generation, w_px));
                }
            }
        }
        let p = ui.painter();
        shadow(p, rect, 6);
        if let Some((tex, _, _)) = &self.tex_page {
            p.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        }
        // Block-Cursor am Ende, in Akzentfarbe
        let s = rect.width() / PAGE_W as f32;
        let px = self.doc.px();
        let caret = self.lay.carets[self.doc.letters.len()];
        let top = caret.baseline - px * 0.72;
        let bottom = caret.baseline + px * 0.16;
        p.rect_filled(
            Rect::from_min_size(
                pos2(rect.min.x + caret.x * s, rect.min.y + top * s),
                vec2(px * 0.25 * s, (bottom - top) * s),
            ),
            CornerRadius::ZERO,
            accent_col(self.letter),
        );
    }

    fn image_tex(&mut self, ctx: &egui::Context, px: u32) -> egui::TextureHandle {
        let key = (self.letter, self.word, px);
        if let Some(t) = self.tex_img.get(&key) {
            return t.clone();
        }
        if self.tex_img.len() > 24 {
            self.tex_img.clear();
        }
        let tex = render_svg(ctx, self.current().svg, px);
        self.tex_img.insert(key, tex.clone());
        tex
    }

    fn card_view(&mut self, ui: &mut egui::Ui, rect: Rect, now: f64) {
        self.card_center = rect.center();
        let accent = accent_col(self.letter);
        let fade = ((now - self.card_since) / 0.3).clamp(0.0, 1.0) as f32;
        let (done_t, letter_done) = match self.phase {
            Phase::Done { since, letter_done } => ((now - since) as f32, letter_done),
            Phase::Typing => (-1.0, false),
        };

        let dots_h = 34.0;
        let card = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - dots_h));
        {
            let p = ui.painter();
            shadow(p, card, 28);
            p.rect_filled(card, CornerRadius::same(28), Color32::WHITE);
        }
        let mut p = ui.painter().clone();
        p.set_opacity(fade);

        let pad = card.width() * 0.07;
        let tile_side = (card.width() - 2.0 * pad).min(card.height() * 0.56);
        let tile = Rect::from_min_size(pos2(card.center().x - tile_side / 2.0, card.min.y + pad), Vec2::splat(tile_side));
        // kleines Hüpfen, wenn das Wort geschafft ist
        let bounce = if done_t >= 0.0 { (done_t * 14.0).sin() * (-done_t * 4.0).exp() * 0.04 } else { 0.0 };
        let tile_b = Rect::from_center_size(tile.center(), tile.size() * (1.0 + bounce));
        p.rect_filled(tile_b, CornerRadius::same((tile_side * 0.09) as u8), tile_col(self.letter));

        // Anlaut-Buchstabe in der Ecke
        let first = ABC[self.letter].0;
        let corner = if self.gross { first.to_string() } else { format!("{first}{}", first.to_lowercase()) };
        p.text(
            tile_b.min + vec2(tile_side * 0.07, tile_side * 0.04),
            Align2::LEFT_TOP,
            corner,
            FontId::proportional(tile_side * 0.15),
            accent,
        );

        // Bild
        let img_side = tile_side * 0.68;
        let px = (img_side * ui.ctx().pixels_per_point()).round() as u32;
        let tex = self.image_tex(ui.ctx(), px);
        let img_rect = Rect::from_center_size(tile_b.center() + vec2(0.0, tile_side * 0.05), Vec2::splat(img_side * (1.0 + bounce)));
        p.image(tex.id(), img_rect, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);

        // Wort unter dem Bild
        let t = self.target();
        let word_top = tile.max.y + card.height() * 0.035;
        let hint_h = card.height() * 0.13;
        let avail_w = card.width() - 2.0 * pad;
        let avail_h = (card.max.y - pad * 0.6 - hint_h) - word_top;
        let mut fs = avail_h.min(card.height() * 0.13);
        let spacing = |fs: f32| fs * 0.06;
        let measure = |p: &Painter, fs: f32| -> Vec<f32> {
            t.iter()
                .map(|c| p.layout_no_wrap(c.to_string(), FontId::proportional(fs), INK).size().x)
                .collect()
        };
        let mut ws = measure(&p, fs);
        let total = |ws: &[f32], fs: f32| ws.iter().sum::<f32>() + spacing(fs) * (ws.len().saturating_sub(1)) as f32;
        if total(&ws, fs) > avail_w {
            fs *= avail_w / total(&ws, fs);
            ws = measure(&p, fs);
        }
        let row_w = total(&ws, fs);
        let baseline_mid = word_top + avail_h * 0.5;
        let idle = (now - self.last_progress) as f32;
        let hinting = self.phase == Phase::Typing && idle > 4.0;
        let mut x = card.center().x - row_w / 2.0;
        for (i, c) in t.iter().enumerate() {
            let w = ws[i];
            let cx = x + w / 2.0;
            let typed = i < self.pos;
            let is_next = i == self.pos && self.phase == Phase::Typing;
            let mut scale = 1.0;
            let mut dy = 0.0;
            if let Some(&ta) = self.typed_at.get(i) {
                let dt = (now - ta) as f32;
                if dt < 0.28 {
                    scale += 0.32 * (std::f32::consts::PI * dt / 0.28).sin();
                }
            }
            if done_t >= 0.0 {
                // kleine Welle durchs ganze Wort
                dy = -(done_t * 9.0 - i as f32 * 0.55).sin().max(0.0) * fs * 0.12 * (-done_t * 1.6).exp();
            }
            if is_next && hinting {
                dy = -((idle * 4.0).sin().max(0.0)) * fs * 0.08;
            }
            let col = if typed || done_t >= 0.0 { accent } else { PENDING };
            p.text(
                pos2(cx, baseline_mid + dy),
                Align2::CENTER_CENTER,
                c.to_string(),
                FontId::proportional(fs * scale),
                col,
            );
            if is_next {
                let pulse = if hinting { 0.5 + 0.5 * (idle * 4.0).sin().abs() } else { 1.0 };
                let bar = Rect::from_center_size(
                    pos2(cx, baseline_mid + fs * 0.52),
                    vec2(w * 0.85, (fs * 0.075).max(3.0)),
                );
                p.rect_filled(bar, CornerRadius::same(4), accent.gamma_multiply(pulse));
            }
            x += w + spacing(fs);
        }

        // Tasten-Hinweis: so sieht die gesuchte Taste aus
        if self.phase == Phase::Typing && self.pos < t.len() {
            let key_ch: String = t[self.pos].to_uppercase().collect();
            let ks = hint_h * 0.78;
            let pop = if hinting { 1.0 + 0.06 * (idle * 4.0).sin().abs() } else { 1.0 };
            let kc = pos2(card.center().x, card.max.y - pad * 0.6 - hint_h / 2.0);
            let kr = Rect::from_center_size(kc, Vec2::splat(ks * pop));
            let base = kr.translate(vec2(0.0, ks * 0.07));
            p.rect_filled(base, CornerRadius::same((ks * 0.18) as u8), hex(0xC9C5BB));
            p.rect_filled(kr, CornerRadius::same((ks * 0.18) as u8), hex(0xF7F5F0));
            p.rect_stroke(kr, CornerRadius::same((ks * 0.18) as u8), Stroke::new(1.0, hex(0xD9D5CB)), egui::StrokeKind::Inside);
            p.text(kr.center() - vec2(0.0, ks * 0.03), Align2::CENTER_CENTER, key_ch, FontId::proportional(ks * 0.55), INK);
        }

        // Fortschritt: 5 Punkte
        let dp = ui.painter();
        let r = 7.0;
        let gap = 26.0;
        let y = rect.max.y - dots_h / 2.0 + 4.0;
        let x0 = rect.center().x - gap * 2.0;
        for i in 0..5 {
            let c = pos2(x0 + i as f32 * gap, y);
            let done = i < self.word || (i == self.word && done_t >= 0.0) || (letter_done && done_t >= 0.0);
            if done {
                dp.circle_filled(c, r, accent);
            } else if i == self.word {
                dp.circle_stroke(c, r - 1.0, Stroke::new(2.5, accent));
            } else {
                dp.circle_filled(c, r, hex(0xDDD9D0));
            }
        }
    }

    fn particles_view(&mut self, ctx: &egui::Context, now: f64) {
        if self.particles.is_empty() {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("konfetti")));
        self.particles.retain_mut(|q| {
            let age = (now - q.born) as f32;
            if age > 1.8 {
                return false;
            }
            q.vel.y += 900.0 * dt;
            q.vel *= 0.995;
            q.pos += q.vel * dt;
            let a = if age > 1.3 { 1.0 - (age - 1.3) / 0.5 } else { 1.0 };
            let col = q.color.gamma_multiply(a);
            if q.square {
                p.rect_filled(Rect::from_center_size(q.pos, Vec2::splat(q.size)), CornerRadius::same(2), col);
            } else {
                p.circle_filled(q.pos, q.size * 0.55, col);
            }
            true
        });
    }

    fn toast_view(&mut self, ctx: &egui::Context, now: f64) {
        let Some((msg, t0)) = &self.toast else { return };
        let age = now - t0;
        if age > 3.5 {
            self.toast = None;
            return;
        }
        let alpha = if age > 3.0 { (1.0 - (age - 3.0) / 0.5) as f32 } else { 1.0 };
        let mut lines = msg.lines();
        let head = lines.next().unwrap_or_default().to_owned();
        let sub: Vec<_> = lines.collect();
        egui::Area::new(egui::Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -96.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha);
                egui::Frame::new()
                    .fill(INK)
                    .corner_radius(CornerRadius::same(22))
                    .inner_margin(egui::Margin::symmetric(26, 14))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new(head).size(24.0).color(Color32::WHITE));
                            for l in sub {
                                ui.label(egui::RichText::new(l).size(13.0).color(Color32::from_gray(190)));
                            }
                        });
                    });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);

        if let Phase::Done { since, letter_done } = self.phase {
            if now - since > if letter_done { 2.6 } else { 1.5 } {
                self.next_card(now, letter_done);
            }
        }
        self.handle_input(&ctx, now);

        egui::Panel::top("oben")
            .exact_size(64.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(24, 0)))
            .show(ui, |ui| self.top_bar(ui, now));

        egui::Panel::bottom("abc")
            .exact_size(76.0)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(BG))
            .show(ui, |ui| self.abc_strip(ui, now));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ui, |ui| {
                let avail = ui.available_rect_before_wrap().shrink2(vec2(32.0, 8.0));
                let gap = (avail.width() * 0.04).clamp(24.0, 56.0);
                let ratio = PAGE_W as f32 / PAGE_H as f32;
                // Blatt links (A4 hoch), Karte rechts
                let mut sh = avail.height();
                let mut sw = sh * ratio;
                let card_w_for = |sw: f32| (avail.width() - sw - gap).min(sh * 0.86);
                if card_w_for(sw) < sh * 0.62 {
                    // schmales Fenster: Blatt verkleinern
                    sw = ((avail.width() - gap) / (1.0 + 0.62 / ratio)).min(sw);
                    sh = sw / ratio;
                }
                let cw = (avail.width() - sw - gap).min(avail.height() * 0.86);
                let total = sw + gap + cw;
                let x0 = avail.center().x - total / 2.0;
                let sheet = Rect::from_min_size(pos2(x0, avail.center().y - sh / 2.0), vec2(sw, sh));
                let card = Rect::from_min_size(pos2(x0 + sw + gap, avail.min.y), vec2(cw, avail.height()));
                self.sheet_view(ui, sheet);
                self.card_view(ui, card, now);
            });

        self.particles_view(&ctx, now);
        self.toast_view(&ctx, now);

        let animating = !self.particles.is_empty()
            || self.phase != Phase::Typing
            || now - self.card_since < 0.4
            || self.typed_at.last().is_some_and(|t| now - t < 0.4)
            || now - self.last_progress > 3.9;
        if animating {
            ctx.request_repaint_after(Duration::from_millis(16));
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

// ---------- Hilfen / Widgets ----------

fn render_svg(ctx: &egui::Context, svg: &[u8], px: u32) -> egui::TextureHandle {
    let px = px.max(8);
    let mut pm = resvg::tiny_skia::Pixmap::new(px, px).expect("pixmap");
    if let Ok(tree) = resvg::usvg::Tree::from_data(svg, &resvg::usvg::Options::default()) {
        let size = tree.size();
        let scale = px as f32 / size.width().max(size.height());
        let tx = (px as f32 - size.width() * scale) / 2.0;
        let ty = (px as f32 - size.height() * scale) / 2.0;
        resvg::render(&tree, resvg::tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, tx, ty), &mut pm.as_mut());
    }
    let img = egui::ColorImage::from_rgba_premultiplied([px as usize, px as usize], pm.data());
    ctx.load_texture("bild", img, egui::TextureOptions::LINEAR)
}

fn shadow(p: &Painter, rect: Rect, radius: u8) {
    let s = egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(30) };
    p.add(s.as_shape(rect, CornerRadius::same(radius)));
}

/// Fünfzackiger Stern aus konvexen Teilen (Mitte + 5 Zacken).
fn star(p: &Painter, c: Pos2, r: f32, col: Color32) {
    let ri = r * 0.45;
    let pt = |k: usize, rad: f32| {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
        c + vec2(a.cos(), a.sin()) * rad
    };
    let inner: Vec<Pos2> = (0..5).map(|k| pt(2 * k + 1, ri)).collect();
    p.add(Shape::convex_polygon(inner.clone(), col, Stroke::NONE));
    for k in 0..5 {
        let tip = pt(2 * k, r);
        let a = inner[(k + 4) % 5];
        let b = inner[k];
        p.add(Shape::convex_polygon(vec![a, tip, b], col, Stroke::NONE));
    }
}

fn speaker_icon(p: &Painter, c: Pos2, s: f32, col: Color32, on: bool) {
    // Kasten + Trichter getrennt: zusammen wäre die Form nicht konvex
    p.rect_filled(Rect::from_min_max(c + vec2(-s * 0.95, -s * 0.32), c + vec2(-s * 0.44, s * 0.32)), CornerRadius::ZERO, col);
    let horn = vec![
        c + vec2(-s * 0.45, -s * 0.32),
        c + vec2(s * 0.1, -s * 0.8),
        c + vec2(s * 0.1, s * 0.8),
        c + vec2(-s * 0.45, s * 0.32),
    ];
    p.add(Shape::convex_polygon(horn, col, Stroke::NONE));
    let st = Stroke::new((s * 0.16).max(1.5), col);
    if on {
        for (rad, span) in [(s * 0.45, 0.75f32), (s * 0.85, 0.8)] {
            let pts: Vec<Pos2> = (0..=10)
                .map(|k| {
                    let a = -span + 2.0 * span * k as f32 / 10.0;
                    c + vec2(s * 0.15, 0.0) + vec2(a.cos(), a.sin()) * rad
                })
                .collect();
            p.add(Shape::line(pts, st));
        }
    } else {
        let o = c + vec2(s * 0.7, 0.0);
        let d = s * 0.32;
        p.line_segment([o + vec2(-d, -d), o + vec2(d, d)], st);
        p.line_segment([o + vec2(-d, d), o + vec2(d, -d)], st);
    }
}

fn speaker_button(ui: &mut egui::Ui, on: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(56.0, 44.0), Sense::CLICK);
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(22), LIGHT.lerp_to_gamma(Color32::BLACK, 0.06 * h));
    speaker_icon(p, rect.center() - vec2(3.0, 0.0), 11.0, if on { INK } else { MUTED }, on);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(if on { "Ton ist an" } else { "Ton ist aus" })
}

fn pill(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(18.0), fg);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 36.0, 44.0), Sense::CLICK);
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(22), fill.lerp_to_gamma(Color32::BLACK, 0.07 * h));
    p.galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Fenster-/Dock-Icon. Ohne eigenes Icon zeigt eframe sein Standard-Logo.
fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../packaging/abc-schreiber.png")).unwrap_or_default()
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ABC-Schreiber")
            .with_app_id("abc-schreiber")
            .with_icon(icon())
            .with_inner_size([1280.0, 900.0])
            .with_min_inner_size([1000.0, 660.0])
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native("ABC-Schreiber", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
