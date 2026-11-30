// Windows: kein Konsolenfenster in der Release-Version
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod sound;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2,
    pos2, vec2,
};
use std::{path::PathBuf, sync::Arc, time::Duration};

static FONT: &[u8] = include_bytes!("../assets/Andika-Bold.ttf");

// ---------- Spiel-Einstellungen ----------

// Endlos: Das Spiel wird von `schwung` gesteuert. Er wächst mit der Zeit und mit jedem Fang,
// frisst der Wal, gibt es eine kleine Verschnaufpause. Nach oben gibt es kaum eine Grenze.

/// So viele Buchstaben passen in den Wal – dann ist er satt und schläft ein (Rundenende).
const BAUCH: usize = 10;
/// Gefangene Buchstaben je Stufe. Jede neue Stufe: neuer Himmel + Regenschauer.
const STUFE: usize = 10;

/// Fallzeit zu Beginn (Sekunden), halbiert sich bei schwung = FALL_HALB
const FALL_START: f32 = 12.0;
const FALL_HALB: f32 = 90.0;
const FALL_MIN: f32 = 1.6;
/// Abstand zwischen zwei Buchstaben zu Beginn (Sekunden), halbiert sich bei schwung = ABSTAND_HALB
const ABSTAND_START: f32 = 4.5;
const ABSTAND_HALB: f32 = 30.0;
const ABSTAND_MIN: f32 = 0.14;
/// Höchstens so viele Buchstaben gleichzeitig in der Luft (muss deutlich unter 26 bleiben)
const MAX_LUFT: usize = 16;

const SCHWUNG_ZEIT: f32 = 0.3; // je Sekunde
const SCHWUNG_FANG: f32 = 0.5; // je gefangenem Buchstaben
const SCHWUNG_PAUSE: f32 = 7.0; // Abzug, wenn der Wal frisst
/// Mindest-Schwung je Spielsekunde: auch mit Verschnaufpausen wird es immer schneller
const SCHWUNG_BODEN: f32 = 0.12;

/// Goldblase: Wahrscheinlichkeit je Buchstabe (nur wenn der Wal etwas im Bauch hat) und Wirkung
const GOLD_CHANCE: f32 = 0.08;
const GOLD_LEERT: usize = 2;

// ---------- Farben (pastell) ----------

const INK: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x42);
const MUTED: Color32 = Color32::from_rgb(0x7A, 0x80, 0x94);
/// Himmel (oben, unten) – je Stufe der nächste, dann wieder von vorn
const HIMMEL: [(u32, u32); 6] = [
    (0xCDE7FB, 0xFCECF3), // Morgen
    (0xBFE3FF, 0xFFF6D6), // Sonne
    (0xFFE0C2, 0xFFD0DA), // Abendrot
    (0xDDD0F8, 0xFBD8EC), // Flieder
    (0xB4C2F0, 0xE6D6F4), // Dämmerung
    (0xC6EEE4, 0xFDF3D8), // Minze
];
const SEA_TOP: Color32 = Color32::from_rgb(0x8E, 0xD3, 0xEA);
const SEA_BOT: Color32 = Color32::from_rgb(0x5F, 0xAE, 0xD8);
const SEA_BACK: Color32 = Color32::from_rgb(0xB5, 0xE3, 0xF2);
const WHALE: Color32 = Color32::from_rgb(0x8F, 0xA8, 0xE8);
const WHALE_DARK: Color32 = Color32::from_rgb(0x74, 0x8E, 0xD6);
const BELLY: Color32 = Color32::from_rgb(0xEE, 0xF2, 0xFF);
const CHEEK: Color32 = Color32::from_rgb(0xFF, 0xB3, 0xC7);
const PANEL: Color32 = Color32::from_rgba_premultiplied(0xF7, 0xF7, 0xFB, 0xD9);
const GREEN: Color32 = Color32::from_rgb(0x4C, 0xB8, 0x86);
const LIGHT: Color32 = Color32::from_rgb(0xEE, 0xEC, 0xF4);
const GOLD: Color32 = Color32::from_rgb(0xF7, 0xC3, 0x3C);

const BUBBLES: [u32; 8] = [0xFFB3C7, 0xFFD6A5, 0xFDF3A0, 0xC5F5BC, 0x9BEAF5, 0xA9C8FF, 0xC9BFFF, 0xFFC6F5];

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

// ---------- Zustand ----------

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    Name,
    Play,
    End,
}

struct Falling {
    ch: char,
    x: f32, // 0..1 der Spielfläche
    t0: f32,
    dur: f32,
    color: Color32,
    phase: f32,
    gold: bool,
}

enum Target {
    Caught(usize),
    Whale,
}

struct Fly {
    ch: char,
    color: Color32,
    from: Pos2,
    target: Target,
    start: f32,
    dur: f32,
}

struct Particle {
    pos: Pos2,
    vel: Vec2,
    color: Color32,
    born: f32,
    size: f32,
}

struct Result {
    name: String,
    gefangen: usize,
    gegessen_buchstaben: String,
}

struct App {
    sound: sound::Sound,
    ton: bool,
    hilfe: bool,
    screen: Screen,
    name: String,
    results: Vec<Result>,

    // Runde
    gt: f32, // Spielzeit (läuft nur, wenn nicht pausiert)
    paused: bool,
    spawned: usize,
    last_spawn: f32,
    falling: Vec<Falling>,
    flies: Vec<Fly>,
    caught: Vec<(char, Color32, f32)>, // (Buchstabe, Farbe, sichtbar ab)
    eaten: Vec<(char, Color32, f32)>, // alle, die der Wal je gefressen hat
    bauch: Vec<(char, Color32, f32)>, // was gerade im Bauch ist (Goldblasen leeren ihn)
    schwung: f32,
    schauer: usize, // so viele Buchstaben fallen noch aus dem Regenschauer
    regen: f32,     // 0..1 sichtbarer Regen
    himmel: f32,    // weich mitlaufende Stufe
    banner: Option<(String, f32)>, // (Text, Spielzeit)
    satt_ab: Option<f32>, // Spielzeit, ab der der Wal satt ist
    eaten_count: [u8; 26],
    prev_eaten: String,
    last_ch: char,
    streak: usize,
    color_i: usize,
    saved: bool,
    best: usize,

    // Wal
    wx: f32,
    wv: f32,
    facing: f32,
    wander: f32,
    wander_until: f32,
    chomp_at: f32,

    particles: Vec<Particle>,
    rng: u64,
    t: f32, // Animationszeit (läuft immer)
    clouds: [(f32, f32, f32); 5],
}

fn results_file() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("walphabet")
        .join("ergebnisse.csv")
}

fn load_results() -> Vec<Result> {
    let Ok(s) = std::fs::read_to_string(results_file()) else { return Vec::new() };
    s.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split(';').collect();
            if f.len() < 5 {
                return None;
            }
            Some(Result {
                name: f[1].to_owned(),
                gefangen: f[2].parse().ok()?,
                gegessen_buchstaben: f[4].to_owned(),
            })
        })
        .collect()
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("andika".into(), Arc::new(egui::FontData::from_static(FONT)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "andika".into());
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_theme(egui::Theme::Light);

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(7);
        Self {
            sound: sound::Sound::new(),
            ton: true,
            hilfe: true,
            screen: Screen::Name,
            name: String::new(),
            results: load_results(),
            gt: 0.0,
            paused: false,
            spawned: 0,
            last_spawn: 0.0,
            falling: Vec::new(),
            flies: Vec::new(),
            caught: Vec::new(),
            eaten: Vec::new(),
            bauch: Vec::new(),
            schwung: 0.0,
            schauer: 0,
            regen: 0.0,
            himmel: 0.0,
            banner: None,
            satt_ab: None,
            eaten_count: [0; 26],
            prev_eaten: String::new(),
            last_ch: ' ',
            streak: 0,
            color_i: 0,
            saved: false,
            best: 0,
            wx: 0.5,
            wv: 0.0,
            facing: 1.0,
            wander: 0.5,
            wander_until: 0.0,
            chomp_at: -10.0,
            particles: Vec::new(),
            rng: 0x9E37_79B9_7F4A_7C15 ^ seed,
            t: 0.0,
            clouds: [(0.08, 0.0, 1.0), (0.3, 0.35, 0.8), (0.55, 0.1, 1.1), (0.78, 0.4, 0.85), (0.95, 0.15, 1.0)],
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 / (1u64 << 24) as f32
    }

    fn known_names(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for r in self.results.iter().rev() {
            if !v.iter().any(|n| n.eq_ignore_ascii_case(&r.name)) {
                v.push(r.name.clone());
            }
            if v.len() >= 6 {
                break;
            }
        }
        v
    }

    fn start_round(&mut self) {
        let name = self.name.trim().to_owned();
        self.name = name;
        self.best = self
            .results
            .iter()
            .filter(|r| r.name.eq_ignore_ascii_case(&self.name))
            .map(|r| r.gefangen)
            .max()
            .unwrap_or(0);
        self.prev_eaten = self
            .results
            .iter()
            .rev()
            .find(|r| r.name.eq_ignore_ascii_case(&self.name))
            .map(|r| r.gegessen_buchstaben.clone())
            .unwrap_or_default();
        self.gt = 0.0;
        self.paused = false;
        self.spawned = 0;
        self.last_spawn = -10.0;
        self.falling.clear();
        self.flies.clear();
        self.caught.clear();
        self.eaten.clear();
        self.bauch.clear();
        self.schwung = 0.0;
        self.schauer = 0;
        self.regen = 0.0;
        self.himmel = 0.0;
        self.banner = None;
        self.satt_ab = None;
        self.chomp_at = -10.0;
        self.eaten_count = [0; 26];
        self.streak = 0;
        self.saved = false;
        self.screen = Screen::Play;
        if self.ton {
            self.sound.start();
        }
    }

    fn save_result(&mut self) {
        if self.saved || (self.caught.is_empty() && self.eaten.is_empty()) {
            return;
        }
        self.saved = true;
        let f = results_file();
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let neu = !f.exists();
        let eaten: String = self.eaten.iter().map(|e| e.0).collect();
        let line = format!(
            "{};{};{};{};{}\n",
            chrono::Local::now().format("%Y-%m-%d %H:%M"),
            self.name.replace(';', " "),
            self.caught.len(),
            self.eaten.len(),
            eaten
        );
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&f) {
            if neu {
                let _ = file.write_all(b"datum;name;gefangen;gegessen;gegessene_buchstaben\n");
            }
            let _ = file.write_all(line.as_bytes());
        }
        self.results.push(Result {
            name: self.name.clone(),
            gefangen: self.caught.len(),
            gegessen_buchstaben: eaten,
        });
    }

    // ----- Spiellogik -----

    /// Aktuelle Stufe, ab 1.
    fn stufe(&self) -> usize {
        self.caught.len() / STUFE + 1
    }

    fn fallzeit(&self) -> f32 {
        (FALL_START / (1.0 + self.schwung / FALL_HALB)).max(FALL_MIN)
    }

    fn abstand(&self) -> f32 {
        if self.schauer > 0 {
            return 0.45;
        }
        let a = (ABSTAND_START / (1.0 + self.schwung / ABSTAND_HALB)).max(ABSTAND_MIN);
        // leerer Himmel: gleich weiter, damit keine Langeweile aufkommt
        if self.falling.is_empty() { a.min(0.5) } else { a }
    }

    /// So viele Buchstaben dürfen gleichzeitig fallen: erst 1, bald 2, dann immer mehr.
    fn max_gleichzeitig(&self) -> usize {
        if self.schauer > 0 {
            return MAX_LUFT;
        }
        (1 + ((self.schwung + 8.0) / 14.0) as usize).min(MAX_LUFT)
    }

    fn ist_satt(&self) -> bool {
        self.satt_ab.is_some()
    }

    fn melde(&mut self, text: impl Into<String>) {
        self.banner = Some((text.into(), self.gt));
    }

    fn funken(&mut self, pos: Pos2, n: usize, col: Color32) {
        for _ in 0..n {
            let a = self.rand() * std::f32::consts::TAU;
            let sp = 90.0 + 220.0 * self.rand();
            let col = [GOLD, col, Color32::WHITE, hex(0xFFB3C7)][(self.rand() * 4.0) as usize % 4];
            let size = 4.0 + 5.0 * self.rand();
            self.particles.push(Particle { pos, vel: vec2(a.cos(), a.sin()) * sp, color: col, born: self.t, size });
        }
    }

    fn spawn(&mut self) {
        // Gewichtung: Buchstaben, die der Wal gefressen hat, kommen öfter wieder
        let mut w = [0f32; 26];
        for (i, c) in ('A'..='Z').enumerate() {
            let busy = self.falling.iter().any(|f| f.ch == c) || c == self.last_ch;
            w[i] = if busy {
                0.0
            } else {
                1.0 + 1.5 * (self.eaten_count[i].min(2)) as f32 + if self.prev_eaten.contains(c) { 1.0 } else { 0.0 }
            };
        }
        let sum: f32 = w.iter().sum();
        let mut r = self.rand() * sum;
        let mut ch = 'A';
        for (i, c) in ('A'..='Z').enumerate() {
            if r < w[i] {
                ch = c;
                break;
            }
            r -= w[i];
        }
        // x-Position: von mehreren Versuchen den mit dem größten Abstand zu den Buchstaben oben nehmen
        let (mut x, mut frei) = (0.5, -1.0);
        for _ in 0..12 {
            let vx = 0.08 + 0.84 * self.rand();
            let d = self
                .falling
                .iter()
                .filter(|f| (self.gt - f.t0) / f.dur < 0.45)
                .map(|f| (f.x - vx).abs())
                .fold(1.0, f32::min);
            if d > frei {
                (x, frei) = (vx, d);
            }
        }
        // leicht unterschiedlich schnell; im Schauer etwas sanfter
        let mut dur = self.fallzeit() * (0.88 + 0.24 * self.rand());
        if self.schauer > 0 {
            dur *= 1.3;
            self.schauer -= 1;
        }
        let phase = self.rand() * std::f32::consts::TAU;
        let gold = !self.bauch.is_empty() && !self.falling.iter().any(|f| f.gold) && self.rand() < GOLD_CHANCE;
        let color = if gold { GOLD } else { hex(BUBBLES[self.color_i % BUBBLES.len()]) };
        self.color_i += 1;
        // bei dichtem Regen kein Dauer-Pling
        if self.ton && self.gt - self.last_spawn > 1.0 {
            self.sound.pling();
        }
        self.falling.push(Falling { ch, x, t0: self.gt, dur, color, phase, gold });
        self.spawned += 1;
        self.last_spawn = self.gt;
        self.last_ch = ch;
    }

    fn update_game(&mut self, dt: f32, play: Rect, water_y: f32) {
        self.gt += dt;
        let gt = self.gt;

        // neue Buchstaben
        if !self.ist_satt() {
            self.schwung += dt * SCHWUNG_ZEIT;
            let first_delay = if self.spawned == 0 { 1.5 } else { 0.0 };
            if self.falling.len() < self.max_gleichzeitig()
                && gt - self.last_spawn > self.abstand()
                && gt > first_delay
            {
                self.spawn();
            }
        }
        let regen_ziel = if self.schauer > 0 { 1.0 } else { 0.0 };
        self.regen += (regen_ziel - self.regen).clamp(-dt * 0.8, dt * 2.0);
        self.himmel += ((self.stufe() - 1) as f32 - self.himmel).clamp(0.0, dt * 0.6);

        // Buchstabe erreicht das Wasser → Wal frisst
        let mut i = 0;
        while i < self.falling.len() && self.bauch.len() < BAUCH {
            let f = &self.falling[i];
            if (gt - f.t0) / f.dur >= 1.0 {
                let f = self.falling.remove(i);
                let from = pos2(play.min.x + f.x * play.width(), water_y);
                self.flies.push(Fly { ch: f.ch, color: f.color, from, target: Target::Whale, start: gt, dur: 0.5 });
                self.eaten.push((f.ch, f.color, gt + 0.5));
                self.bauch.push((f.ch, f.color, gt + 0.5));
                self.eaten_count[(f.ch as u8 - b'A') as usize] = self.eaten_count[(f.ch as u8 - b'A') as usize].saturating_add(1);
                self.schwung = (self.schwung - SCHWUNG_PAUSE).max(gt * SCHWUNG_BODEN);
                self.chomp_at = gt + 0.45;
                self.streak = 0;
                if self.ton {
                    self.sound.blubb();
                }
            } else {
                i += 1;
            }
        }
        self.flies.retain(|f| gt - f.start < f.dur);

        // Bauch voll → die restlichen Buchstaben zerplatzen zu Sternchen, der Wal schläft ein
        if self.bauch.len() >= BAUCH && !self.ist_satt() {
            self.satt_ab = Some(gt + 0.6);
            self.schauer = 0;
            for f in std::mem::take(&mut self.falling) {
                self.funken(bubble_pos(&f, gt, play, water_y), 10, f.color);
            }
            self.melde("Der Wal ist satt!");
        }

        // Wal schwimmt zum tiefsten Buchstaben, sonst gemütlich hin und her
        let target = self
            .falling
            .iter()
            .map(|f| ((gt - f.t0) / f.dur, f.x))
            .filter(|(p, _)| *p > 0.4)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, x)| x);
        let tx = match target {
            Some(x) => x,
            None => {
                if self.t > self.wander_until {
                    self.wander = 0.15 + 0.7 * self.rand();
                    self.wander_until = self.t + 4.0 + 4.0 * self.rand();
                }
                self.wander
            }
        };
        // mit steigendem Tempo wird auch der Wal flinker; satt treibt er nur noch
        let v = if self.ist_satt() {
            0.02
        } else if target.is_some() {
            0.45 + 0.35 * (self.schwung / 150.0).min(1.0)
        } else {
            0.12
        };
        self.swim(tx, dt, v);

        // Runde vorbei? Erst schläft der Wal kurz, dann kommt das Ergebnis
        if self.screen == Screen::Play && self.satt_ab.is_some_and(|t0| gt > t0 + 3.0) {
            self.ergebnis();
        }
    }

    /// Runde speichern und Ergebnis zeigen (ohne einen einzigen Buchstaben: zurück zum Namen).
    fn ergebnis(&mut self) {
        self.paused = false;
        if self.caught.is_empty() && self.eaten.is_empty() {
            self.screen = Screen::Name;
            return;
        }
        self.save_result();
        self.screen = Screen::End;
        if self.ton {
            self.sound.ende();
        }
    }

    fn swim(&mut self, tx: f32, dt: f32, max_v: f32) {
        let d = tx - self.wx;
        let want = (d * 2.5).clamp(-max_v, max_v);
        self.wv += (want - self.wv) * (dt * 4.0).min(1.0);
        self.wx = (self.wx + self.wv * dt).clamp(0.08, 0.92);
        if self.wv.abs() > 0.02 {
            self.facing = self.wv.signum();
        }
    }

    fn key(&mut self, c: char, play: Rect, water_y: f32) {
        let c = c.to_ascii_uppercase();
        if !c.is_ascii_uppercase() {
            return;
        }
        let gt = self.gt;
        // der tiefste passende Buchstabe wird gefangen
        let Some(idx) = self
            .falling
            .iter()
            .enumerate()
            .filter(|(_, f)| f.ch == c)
            .max_by(|a, b| ((gt - a.1.t0) / a.1.dur).total_cmp(&((gt - b.1.t0) / b.1.dur)))
            .map(|(i, _)| i)
        else {
            return; // Falsche Taste: es passiert nichts.
        };
        let f = self.falling.remove(idx);
        let from = bubble_pos(&f, gt, play, water_y);
        let slot = self.caught.len() % STUFE;
        self.flies.push(Fly { ch: f.ch, color: f.color, from, target: Target::Caught(slot), start: gt, dur: 0.7 });
        self.caught.push((f.ch, f.color, gt + 0.7));
        if self.ton {
            self.sound.catch(self.streak);
        }
        self.streak += 1;
        self.schwung += SCHWUNG_FANG;
        self.funken(from, if f.gold { 60 } else { 22 }, f.color);

        if f.gold {
            // Goldblase: der Wal pustet Buchstaben aus, es ist wieder Platz
            let n = self.bauch.len().min(GOLD_LEERT);
            self.bauch.drain(..n);
            self.chomp_at = gt + 0.45;
            let wal = pos2(play.min.x + self.wx * play.width(), water_y - 40.0);
            self.funken(wal, 40, GOLD);
            self.melde("Platz im Bauch!");
            if self.ton {
                self.sound.gold();
            }
        }
        if self.caught.len() % STUFE == 0 {
            // neue Stufe: Regenschauer, von Stufe zu Stufe kräftiger
            self.schauer += (1 + self.stufe()).min(8);
            self.melde(format!("Stufe {}", self.stufe()));
            if self.ton {
                self.sound.stufe();
            }
        }
        if self.best > 0 && self.caught.len() == self.best + 1 {
            self.melde("Neuer Rekord!");
        }
    }
}

fn bubble_pos(f: &Falling, gt: f32, play: Rect, water_y: f32) -> Pos2 {
    let p = ((gt - f.t0) / f.dur).clamp(0.0, 1.0);
    let top = play.min.y + 70.0;
    let x = play.min.x + f.x * play.width() + (gt * 1.1 + f.phase).sin() * 14.0;
    pos2(x, top + p * (water_y - top))
}

fn slot_rect(panel: Rect, idx: usize) -> Rect {
    let cols = 2usize;
    let pad = 14.0;
    let rows = STUFE.max(BAUCH).div_ceil(cols) as f32;
    let s = ((panel.width() - 2.0 * pad) / cols as f32 - 8.0)
        .min((panel.height() - 110.0) / rows - 8.0)
        .min(56.0);
    let total_w = cols as f32 * (s + 8.0) - 8.0;
    let x0 = panel.center().x - total_w / 2.0;
    let y0 = panel.min.y + 96.0;
    let (r, c) = (idx / cols, idx % cols);
    Rect::from_min_size(pos2(x0 + c as f32 * (s + 8.0), y0 + r as f32 * (s + 8.0)), Vec2::splat(s))
}

// ---------- Zeichnen ----------

fn vgrad(p: &Painter, r: Rect, top: Color32, bot: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bot);
    m.colored_vertex(r.left_bottom(), bot);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(m);
}

fn ellipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..48)
        .map(|i| {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            c + vec2(a.cos() * rx, a.sin() * ry)
        })
        .collect()
}

fn cloud(p: &Painter, c: Pos2, s: f32, col: Color32) {
    for (dx, dy, r) in [(-0.55, 0.12, 0.38), (-0.18, -0.12, 0.5), (0.25, -0.05, 0.42), (0.6, 0.15, 0.3)] {
        p.circle_filled(c + vec2(dx * s, dy * s), r * s, col);
    }
    p.rect_filled(
        Rect::from_min_max(c + vec2(-0.85 * s, 0.05 * s), c + vec2(0.85 * s, 0.45 * s)),
        CornerRadius::same((0.2 * s) as u8),
        col,
    );
}

fn waves(p: &Painter, x0: f32, x1: f32, y: f32, t: f32, col: Color32, amp: f32, phase: f32) {
    let r = 22.0;
    let mut x = x0 - r;
    while x < x1 + r {
        let dy = (t * 1.3 + x * 0.025 + phase).sin() * amp;
        p.circle_filled(pos2(x, y + dy + r * 0.55), r, col);
        x += 30.0;
    }
}

fn star(p: &Painter, c: Pos2, r: f32, col: Color32) {
    let ri = r * 0.46;
    let pt = |k: usize, rad: f32| {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
        c + vec2(a.cos(), a.sin()) * rad
    };
    let inner: Vec<Pos2> = (0..5).map(|k| pt(2 * k + 1, ri)).collect();
    p.add(Shape::convex_polygon(inner.clone(), col, Stroke::NONE));
    for k in 0..5 {
        p.add(Shape::convex_polygon(vec![inner[(k + 4) % 5], pt(2 * k, r), inner[k]], col, Stroke::NONE));
    }
}

/// Runder, freundlicher Wal. `w` = Breite, `f` = Blickrichtung (+1 rechts, -1 links),
/// `chomp` = 0..1 Fressen (Augen zu, Mund auf, Fontäne), `schlaf` = Augen zu.
fn whale(p: &Painter, c: Pos2, w: f32, f: f32, t: f32, chomp: f32, schlaf: bool) {
    let h = w * 0.6;
    let at = |dx: f32, dy: f32| c + vec2(dx * w * f, dy * h);

    // Schwanz
    let wag = (t * 3.0).sin() * 0.06;
    p.add(Shape::convex_polygon(
        vec![at(-0.36, -0.12), at(-0.62, -0.42 + wag), at(-0.55, 0.05), at(-0.34, 0.22)],
        WHALE,
        Stroke::NONE,
    ));
    p.add(Shape::convex_polygon(ellipse(at(-0.70, -0.44 + wag), w * 0.11, h * 0.1), WHALE, Stroke::NONE));
    p.add(Shape::convex_polygon(ellipse(at(-0.57, -0.50 + wag), w * 0.08, h * 0.12), WHALE, Stroke::NONE));

    // Körper
    let body = ellipse(c, w * 0.5, h * 0.5);
    p.add(Shape::convex_polygon(body.clone(), WHALE, Stroke::NONE));
    // Bauch = unterer Teil der Körper-Ellipse
    let thr = c.y + h * 0.1;
    let belly: Vec<Pos2> = body.iter().copied().filter(|q| q.y >= thr).collect();
    p.add(Shape::convex_polygon(belly, BELLY, Stroke::NONE));
    // Flosse
    p.add(Shape::convex_polygon(ellipse(at(-0.02, 0.22), w * 0.11, h * 0.08), WHALE_DARK, Stroke::NONE));

    // Fontäne beim Fressen
    if chomp > 0.0 {
        let k = chomp;
        for (i, dx) in [-0.06f32, 0.0, 0.06].iter().enumerate() {
            let rise = k * h * (0.7 + 0.15 * i as f32);
            p.circle_filled(at(0.12 + dx, -0.5) - vec2(0.0, rise), w * 0.03 * (1.0 - k * 0.5), hex(0xBFE8F7));
        }
    }

    // Auge
    let eye = at(0.28, -0.1);
    if chomp > 0.0 {
        let pts: Vec<Pos2> = (0..=8)
            .map(|i| {
                let a = std::f32::consts::PI * (1.0 + i as f32 / 8.0);
                eye + vec2(a.cos() * w * 0.045, a.sin() * w * 0.035 + w * 0.015)
            })
            .collect();
        p.add(Shape::line(pts, Stroke::new(w * 0.018, INK)));
    } else if schlaf {
        let pts: Vec<Pos2> = (0..=8)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / 8.0;
                eye + vec2(a.cos() * w * 0.045, a.sin() * w * 0.03)
            })
            .collect();
        p.add(Shape::line(pts, Stroke::new(w * 0.018, INK)));
    } else {
        p.circle_filled(eye, w * 0.042, INK);
        p.circle_filled(eye + vec2(w * 0.014 * f, -w * 0.015), w * 0.014, Color32::WHITE);
    }
    // Bäckchen
    p.circle_filled(at(0.36, 0.06), w * 0.04, CHEEK.gamma_multiply(0.8));
    // Mund
    if chomp > 0.0 {
        p.add(Shape::convex_polygon(ellipse(at(0.4, 0.13), w * 0.06, h * 0.06 * (0.4 + chomp)), hex(0x5A4A6E), Stroke::NONE));
    } else {
        let pts: Vec<Pos2> = (0..=10)
            .map(|i| {
                let k = i as f32 / 10.0;
                at(0.3 + 0.16 * k, 0.13 + 0.06 * (k * std::f32::consts::PI).sin() - 0.05 * k)
            })
            .collect();
        p.add(Shape::line(pts, Stroke::new(w * 0.016, INK)));
    }
}

fn mouth_pos(c: Pos2, w: f32, f: f32) -> Pos2 {
    c + vec2(0.4 * w * f, 0.13 * w * 0.6)
}

fn bubble(p: &Painter, c: Pos2, r: f32, ch: char, col: Color32) {
    if r < 2.0 {
        return;
    }
    p.circle_filled(c + vec2(0.0, r * 0.08), r, Color32::from_black_alpha(18));
    p.circle_filled(c, r, Color32::WHITE);
    p.circle_filled(c, r * 0.9, col);
    p.circle_filled(c + vec2(-r * 0.38, -r * 0.4), r * 0.16, Color32::from_white_alpha(170));
    p.text(c + vec2(0.0, -r * 0.04), Align2::CENTER_CENTER, ch.to_string(), FontId::proportional(r * 1.15), INK);
}

fn tile(p: &Painter, r: Rect, ch: char, col: Color32) {
    if r.height() < 2.0 {
        return;
    }
    p.rect_filled(r, CornerRadius::same((r.width() * 0.28) as u8), col);
    p.text(r.center(), Align2::CENTER_CENTER, ch.to_string(), FontId::proportional(r.height() * 0.62), INK);
}

fn button(ui: &mut egui::Ui, r: Rect, id: &str, text: &str, fill: Color32, fg: Color32, size: f32) -> egui::Response {
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::CLICK);
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same((r.height() / 2.0) as u8), fill.lerp_to_gamma(Color32::BLACK, 0.07 * h));
    p.text(r.center(), Align2::CENTER_CENTER, text, FontId::proportional(size), fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

const ROWS: [&str; 3] = ["QWERTZUIOPÜ", "ASDFGHJKLÖÄ", "<YXCVBNM,.-"];
const ROW_OFF: [f32; 3] = [0.0, 0.25, -0.25];

// ---------- App ----------

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // WALPHABET_TEMPO=4 beschleunigt das Spiel (nur zum Testen)
        let tempo: f32 = std::env::var("WALPHABET_TEMPO").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        let dt = ctx.input(|i| i.stable_dt).min(0.05) * tempo;
        self.t += dt;
        let full = ctx.content_rect();
        let p = ui.painter().clone();

        // ---- Layout ----
        let top_h = 64.0;
        let kb_h = if self.hilfe && self.screen == Screen::Play { (full.height() * 0.2).clamp(120.0, 180.0) } else { 0.0 };
        let scene = Rect::from_min_max(pos2(full.min.x, full.min.y + top_h), pos2(full.max.x, full.max.y - kb_h));
        let side = if self.screen == Screen::Play { (scene.width() * 0.12).clamp(140.0, 210.0) } else { 0.0 };
        let play = Rect::from_min_max(pos2(scene.min.x + side, scene.min.y), pos2(scene.max.x - side, scene.max.y));
        let water_y = scene.max.y - scene.height() * 0.24;
        // je voller der Bauch, desto runder der Wal
        let voll = if self.screen == Screen::Name { 0.0 } else { self.bauch.len() as f32 / BAUCH as f32 };
        let voll = ctx.animate_value_with_time(egui::Id::unique("bauch"), voll, 0.6);
        let whale_w = (play.width() * 0.17).clamp(130.0, 230.0) * (1.0 + 0.45 * voll);
        let whale_c = pos2(
            play.min.x + self.wx * play.width(),
            water_y + whale_w * 0.12 + (self.t * 1.6).sin() * 4.0,
        );

        // ---- Eingabe ----
        let events = ctx.input(|i| i.events.clone());
        let focused = ctx.input(|i| i.focused);
        if self.screen == Screen::Play && !focused {
            self.paused = true;
        }
        for e in events {
            match (self.screen, e) {
                (Screen::Name, egui::Event::Text(t)) => {
                    for c in t.chars() {
                        if (c.is_alphabetic() || c == ' ' || c == '-') && self.name.chars().count() < 14 {
                            let c = if self.name.is_empty() { c.to_uppercase().next().unwrap_or(c) } else { c };
                            self.name.push(c);
                        }
                    }
                }
                (Screen::Name, egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. }) => {
                    self.name.pop();
                }
                (Screen::Name, egui::Event::Key { key: egui::Key::Enter, pressed: true, .. }) => {
                    if !self.name.trim().is_empty() {
                        self.start_round();
                    }
                }
                (Screen::Play, egui::Event::Text(t)) if !self.paused => {
                    for c in t.chars() {
                        self.key(c, play, water_y);
                    }
                }
                (Screen::Play, egui::Event::Key { key: egui::Key::Escape, pressed: true, .. }) => {
                    self.paused = !self.paused;
                }
                (Screen::Play, egui::Event::Key { key: egui::Key::Space | egui::Key::Enter, pressed: true, .. })
                    if self.paused =>
                {
                    self.paused = false;
                }
                (Screen::End, egui::Event::Key { key: egui::Key::Enter, pressed: true, .. }) => self.start_round(),
                _ => {}
            }
        }

        // ---- Logik ----
        if self.screen == Screen::Play && !self.paused {
            self.update_game(dt, play, water_y);
        } else {
            if self.t > self.wander_until {
                self.wander = 0.15 + 0.7 * self.rand();
                self.wander_until = self.t + 4.0 + 4.0 * self.rand();
            }
            let w = self.wander;
            self.swim(w, dt, 0.1);
        }
        let gt = self.gt;

        // ---- Hintergrund ----
        let (sky_top, sky_bot) = {
            let i = self.himmel as usize;
            let (a, b) = (HIMMEL[i % HIMMEL.len()], HIMMEL[(i + 1) % HIMMEL.len()]);
            let k = self.himmel.fract();
            (hex(a.0).lerp_to_gamma(hex(b.0), k), hex(a.1).lerp_to_gamma(hex(b.1), k))
        };
        vgrad(&p, Rect::from_min_max(full.min, pos2(full.max.x, water_y + 10.0)), sky_top, sky_bot);
        for (cx, cy, s) in self.clouds.iter_mut() {
            *cx += dt * 0.004 * *s;
            if *cx > 1.15 {
                *cx = -0.15;
            }
            let c = pos2(scene.min.x + *cx * scene.width(), scene.min.y + 30.0 + *cy * 40.0);
            cloud(&p, c, 70.0 * *s, Color32::from_white_alpha(235));
        }
        // Regenschauer
        if self.regen > 0.0 && self.screen == Screen::Play {
            let col = hex(0x7FB4E6).gamma_multiply(0.55 * self.regen);
            for i in 0..70 {
                let a = (i as f32 * 0.618_034).fract();
                let k = (self.t * (0.9 + 0.5 * a) + (i as f32 * 0.414_214).fract()).fract();
                let q = pos2(play.min.x + a * play.width() - 12.0 * k, scene.min.y + 50.0 + k * (water_y - scene.min.y - 50.0));
                p.line_segment([q, q + vec2(-2.0, 14.0)], Stroke::new(2.0, col));
            }
        }
        waves(&p, scene.min.x, scene.max.x, water_y - 8.0, self.t + 1.0, SEA_BACK, 3.0, 1.7);
        vgrad(&p, Rect::from_min_max(pos2(scene.min.x, water_y + 6.0), scene.max), SEA_TOP, SEA_BOT);
        waves(&p, scene.min.x, scene.max.x, water_y - 2.0, self.t, SEA_TOP, 4.0, 0.0);

        // ---- Wal ----
        let chomp = {
            let k = (gt - self.chomp_at + 0.45) / 0.8;
            if self.screen == Screen::Play && (0.0..1.0).contains(&k) { (k * std::f32::consts::PI).sin() } else { 0.0 }
        };
        let schlaf = self.ist_satt() && self.screen != Screen::Name && chomp <= 0.0;
        whale(&p, whale_c, whale_w, self.facing, self.t, chomp, schlaf);
        if schlaf && self.screen == Screen::Play {
            for i in 0..3 {
                let k = (self.t * 0.35 + i as f32 / 3.0).fract();
                let pos = whale_c + vec2(whale_w * (0.3 + 0.25 * k) * self.facing, -whale_w * (0.25 + 0.45 * k));
                let col = INK.gamma_multiply((k * std::f32::consts::PI).sin());
                p.text(pos, Align2::CENTER_CENTER, "z", FontId::proportional(whale_w * (0.1 + 0.1 * k)), col);
            }
        }
        // Wasser vor dem Wal (er schwimmt halb untergetaucht)
        let front_y = whale_c.y + whale_w * 0.6 * 0.18;
        vgrad(
            &p,
            Rect::from_min_max(pos2(scene.min.x, front_y), scene.max),
            SEA_TOP.gamma_multiply(0.75),
            SEA_BOT.gamma_multiply(0.85),
        );
        waves(&p, scene.min.x, scene.max.x, front_y - 12.0, self.t * 0.8, SEA_TOP.gamma_multiply(0.75), 3.0, 3.1);

        // ---- Spiel ----
        if self.screen == Screen::Play {
            // Seitenleisten
            let left = Rect::from_min_max(scene.min + vec2(12.0, 12.0), pos2(play.min.x - 4.0, scene.max.y - 12.0));
            let right = Rect::from_min_max(pos2(play.max.x + 4.0, scene.min.y + 12.0), scene.max - vec2(12.0, 12.0));
            let im_bauch = self.bauch.iter().filter(|e| gt >= e.2).count();
            let gefangen = self.caught.iter().filter(|e| gt >= e.2).count();
            for (r, n, dx) in [(left, im_bauch, 32.0), (right, gefangen, 20.0)] {
                p.rect_filled(r, CornerRadius::same(24), PANEL);
                p.text(pos2(r.center().x + dx, r.min.y + 46.0), Align2::CENTER_CENTER, n.to_string(), FontId::proportional(30.0), INK);
            }
            whale(&p, pos2(left.center().x - 16.0, left.min.y + 48.0), 54.0, 1.0, self.t, 0.0, false);
            star(&p, pos2(right.center().x - 32.0, right.min.y + 46.0), 22.0, GOLD);
            // leere Plätze: links Platz im Bauch, rechts bis zur nächsten Stufe
            for (r, n) in [(left, BAUCH), (right, STUFE)] {
                for i in 0..n {
                    let q = slot_rect(r, i);
                    p.rect_filled(q, CornerRadius::same((q.width() * 0.28) as u8), Color32::from_black_alpha(12));
                }
            }
            for (i, (ch, col, at)) in self.bauch.iter().enumerate() {
                if gt >= *at {
                    tile(&p, slot_rect(left, i), *ch, col.gamma_multiply(0.9));
                }
            }
            // nur die laufende Stufe zeigen, die volle Reihe bleibt bis zum nächsten Fang stehen
            let ab = gefangen.saturating_sub(1) / STUFE * STUFE;
            for (i, (ch, col, at)) in self.caught[ab..gefangen].iter().enumerate() {
                let r = slot_rect(right, i);
                let pop = ((gt - at) / 0.25).clamp(0.0, 1.0);
                let s = 1.0 + 0.25 * (pop * std::f32::consts::PI).sin();
                tile(&p, Rect::from_center_size(r.center(), r.size() * s), *ch, *col);
            }

            // Meldung (Stufe, Rekord, …) – hinter den Buchstaben, damit sie keinen verdeckt
            if let Some((text, t0)) = &self.banner {
                let age = gt - t0;
                let dauer = if self.ist_satt() { 4.0 } else { 1.8 };
                if age < dauer {
                    let alpha = (age / 0.2).min((dauer - age) / 0.4).clamp(0.0, 1.0);
                    let c = pos2(play.center().x, play.min.y + play.height() * 0.2);
                    let g = p.layout_no_wrap(text.clone(), FontId::proportional(44.0), INK);
                    let rr = Rect::from_center_size(c, g.size() + vec2(64.0, 22.0));
                    p.rect_filled(rr, CornerRadius::same((rr.height() / 2.0) as u8), Color32::from_white_alpha((215.0 * alpha) as u8));
                    p.galley_with_override_text_color(c - g.size() / 2.0, g, INK.gamma_multiply(alpha));
                }
            }

            // fallende Buchstaben
            let r = (play.width() * 0.045).clamp(30.0, 46.0);
            for f in &self.falling {
                let k = (gt - f.t0) / f.dur;
                let appear = ((gt - f.t0) / 0.5).clamp(0.0, 1.0);
                let wob = if k > 0.8 { 1.0 + (gt * 12.0).sin() * 0.04 } else { 1.0 };
                let c = bubble_pos(f, gt, play, water_y);
                if f.gold {
                    for i in 0..6 {
                        let a = gt * 1.5 + i as f32 * std::f32::consts::TAU / 6.0;
                        star(&p, c + vec2(a.cos(), a.sin()) * r * appear * 1.3, r * 0.2 * appear, GOLD);
                    }
                }
                bubble(&p, c, r * appear * wob, f.ch, f.color);
            }
            // fliegende Buchstaben
            let mouth = mouth_pos(whale_c, whale_w, self.facing);
            for fl in &self.flies {
                let k = ((gt - fl.start) / fl.dur).clamp(0.0, 1.0);
                let e = 1.0 - (1.0 - k).powi(3);
                match fl.target {
                    Target::Caught(i) => {
                        let to = slot_rect(right, i);
                        let pos = fl.from.lerp(to.center(), e) - vec2(0.0, (k * std::f32::consts::PI).sin() * 80.0);
                        let s = r + (to.width() / 2.0 - r) * e;
                        bubble(&p, pos, s, fl.ch, fl.color);
                    }
                    Target::Whale => {
                        let pos = fl.from.lerp(mouth, e);
                        bubble(&p, pos, r * (1.0 - 0.8 * e), fl.ch, fl.color);
                    }
                }
            }

            // Tastatur-Hilfe
            if kb_h > 0.0 {
                let kb = Rect::from_min_max(pos2(full.min.x, full.max.y - kb_h), full.max);
                p.rect_filled(kb, CornerRadius::ZERO, hex(0xF6F3FA));
                let ks = ((kb.width() - 80.0) / 12.0).min((kb_h - 24.0) / 3.0 - 6.0).min(56.0);
                let gap = ks * 0.12;
                let row_w = 11.0 * (ks + gap) - gap;
                for (ri, row) in ROWS.iter().enumerate() {
                    let y = kb.min.y + 12.0 + ri as f32 * (ks + gap);
                    let x0 = kb.center().x - row_w / 2.0 + ROW_OFF[ri] * ks;
                    for (ci, ch) in row.chars().enumerate() {
                        let kr = Rect::from_min_size(pos2(x0 + ci as f32 * (ks + gap), y), Vec2::splat(ks));
                        let letter = ch.is_ascii_uppercase();
                        let active = self.falling.iter().find(|f| f.ch == ch);
                        let (fill, fg) = match active {
                            Some(f) => {
                                let k = ((gt - f.t0) / f.dur).clamp(0.0, 1.0);
                                let pulse = 0.75 + 0.25 * (gt * (3.0 + 6.0 * k)).sin().abs();
                                (f.color.lerp_to_gamma(Color32::WHITE, 1.0 - pulse), INK)
                            }
                            None if letter => (Color32::WHITE, INK),
                            None => (hex(0xECEAF1), hex(0xC4C2CC)),
                        };
                        let rr = if active.is_some() { kr.expand(ks * 0.06) } else { kr };
                        p.rect_filled(rr.translate(vec2(0.0, ks * 0.06)), CornerRadius::same((ks * 0.2) as u8), hex(0xD6D2E0));
                        p.rect_filled(rr, CornerRadius::same((ks * 0.2) as u8), fill);
                        p.text(rr.center(), Align2::CENTER_CENTER, ch.to_string(), FontId::proportional(ks * 0.5), fg);
                        if ch == 'F' || ch == 'J' {
                            p.line_segment(
                                [kr.center_bottom() + vec2(-ks * 0.12, -ks * 0.16), kr.center_bottom() + vec2(ks * 0.12, -ks * 0.16)],
                                Stroke::new(2.0, MUTED),
                            );
                        }
                    }
                }
            }

            if self.paused {
                p.rect_filled(full, CornerRadius::ZERO, Color32::from_black_alpha(70));
                let card = Rect::from_center_size(full.center(), vec2(420.0, 240.0));
                p.rect_filled(card, CornerRadius::same(32), Color32::WHITE);
                p.text(card.center() - vec2(0.0, 50.0), Align2::CENTER_CENTER, "Pause", FontId::proportional(48.0), INK);
                if button(ui, Rect::from_center_size(card.center() + vec2(-90.0, 50.0), vec2(150.0, 56.0)), "weiter", "Weiter", GREEN, Color32::WHITE, 24.0).clicked() {
                    self.paused = false;
                }
                if button(ui, Rect::from_center_size(card.center() + vec2(90.0, 50.0), vec2(150.0, 56.0)), "beenden", "Beenden", LIGHT, INK, 22.0).clicked() {
                    self.ergebnis();
                }
            }
        }

        // ---- Funken ----
        let t = self.t;
        self.particles.retain_mut(|q| {
            let age = t - q.born;
            if age > 0.9 {
                return false;
            }
            q.vel *= 0.96;
            q.vel.y += 120.0 * dt;
            q.pos += q.vel * dt;
            let a = 1.0 - age / 0.9;
            star(&p, q.pos, q.size, q.color.gamma_multiply(a));
            true
        });

        // ---- Namens-Bildschirm ----
        if self.screen == Screen::Name {
            let card = Rect::from_center_size(
                pos2(scene.center().x, scene.min.y + (water_y - scene.min.y) * 0.5),
                vec2(620.0_f32.min(scene.width() * 0.8), 400.0_f32.min((water_y - scene.min.y) * 0.92)),
            );
            p.rect_filled(card, CornerRadius::same(36), Color32::from_white_alpha(240));
            title(&p, card.center_top() + vec2(0.0, 62.0), 58.0);
            p.text(card.center_top() + vec2(0.0, 128.0), Align2::CENTER_CENTER, "Wie heißt du?", FontId::proportional(26.0), MUTED);
            let field = Rect::from_center_size(card.center_top() + vec2(0.0, 196.0), vec2(card.width() * 0.75, 72.0));
            p.rect_filled(field, CornerRadius::same(20), hex(0xF3F1F8));
            p.rect_stroke(field, CornerRadius::same(20), Stroke::new(2.0, hex(0xA9C8FF)), egui::StrokeKind::Inside);
            let g = p.layout_no_wrap(self.name.clone(), FontId::proportional(40.0), INK);
            let gx = field.center().x - g.size().x / 2.0 - 8.0;
            let gw = g.size().x;
            p.galley(pos2(gx, field.center().y - g.size().y / 2.0), g, INK);
            // Block-Cursor (nicht blinkend)
            p.rect_filled(Rect::from_min_size(pos2(gx + gw + 4.0, field.center().y - 20.0), vec2(10.0, 40.0)), CornerRadius::ZERO, hex(0x7C9CF0));

            let names = self.known_names();
            let mut x = card.center().x;
            let chip_y = field.max.y + 40.0;
            let widths: Vec<f32> = names
                .iter()
                .map(|n| p.layout_no_wrap(n.clone(), FontId::proportional(20.0), INK).size().x + 30.0)
                .collect();
            let total: f32 = widths.iter().sum::<f32>() + 10.0 * names.len().saturating_sub(1) as f32;
            x -= total / 2.0;
            for (n, w) in names.iter().zip(widths) {
                let r = Rect::from_min_size(pos2(x, chip_y - 20.0), vec2(w, 40.0));
                if button(ui, r, &format!("name-{n}"), n, hex(0xE4ECFF), INK, 20.0).clicked() {
                    self.name = n.clone();
                }
                x += w + 10.0;
            }
            let go = Rect::from_center_size(pos2(card.center().x, card.max.y - 52.0), vec2(220.0, 64.0));
            let ok = !self.name.trim().is_empty();
            if button(ui, go, "los", "Los geht's!", if ok { GREEN } else { hex(0xCFE9DC) }, Color32::WHITE, 28.0).clicked() && ok {
                self.start_round();
            }
        }

        // ---- Ergebnis ----
        if self.screen == Screen::End {
            let card = Rect::from_center_size(
                pos2(scene.center().x, scene.min.y + (water_y - scene.min.y) * 0.5),
                vec2(640.0_f32.min(scene.width() * 0.85), 430.0_f32.min((water_y - scene.min.y) * 0.95)),
            );
            p.rect_filled(card, CornerRadius::same(36), Color32::from_white_alpha(242));
            p.text(card.center_top() + vec2(0.0, 58.0), Align2::CENTER_CENTER, format!("Super, {}!", self.name), FontId::proportional(48.0), INK);
            let c = self.caught.len();
            star(&p, card.center_top() + vec2(-70.0, 140.0), 40.0, GOLD);
            p.text(card.center_top() + vec2(10.0, 140.0), Align2::LEFT_CENTER, c.to_string(), FontId::proportional(64.0), INK);
            p.text(card.center_top() + vec2(0.0, 196.0), Align2::CENTER_CENTER, format!("Du hast {c} Buchstaben gefangen – Stufe {}!", self.stufe()), FontId::proportional(24.0), MUTED);
            if self.best > 0 {
                let txt = if c > self.best { "Neuer Rekord!".to_owned() } else { format!("Dein Rekord: {}", self.best) };
                p.text(card.center_top() + vec2(0.0, 230.0), Align2::CENTER_CENTER, txt, FontId::proportional(20.0), MUTED);
            }
            if !self.eaten.is_empty() {
                let s = 40.0;
                let mut seen: Vec<(char, Color32)> = Vec::new();
                for (ch, col, _) in &self.eaten {
                    if !seen.iter().any(|x| x.0 == *ch) {
                        seen.push((*ch, *col));
                    }
                }
                let seen = &seen[..seen.len().min(10)];
                let row_w = 70.0 + seen.len() as f32 * (s + 8.0);
                let mut x = card.center().x - row_w / 2.0;
                let y = card.max.y - 140.0;
                whale(&p, pos2(x + 28.0, y + s / 2.0), 56.0, 1.0, self.t, 0.0, false);
                x += 70.0;
                for (ch, col) in seen {
                    tile(&p, Rect::from_min_size(pos2(x, y), Vec2::splat(s)), *ch, *col);
                    x += s + 8.0;
                }
            }
            let b1 = Rect::from_center_size(pos2(card.center().x - 120.0, card.max.y - 50.0), vec2(210.0, 60.0));
            let b2 = Rect::from_center_size(pos2(card.center().x + 120.0, card.max.y - 50.0), vec2(210.0, 60.0));
            if button(ui, b1, "nochmal", "Nochmal", GREEN, Color32::WHITE, 26.0).clicked() {
                self.start_round();
            }
            if button(ui, b2, "anderes", "Anderes Kind", LIGHT, INK, 22.0).clicked() {
                self.name.clear();
                self.screen = Screen::Name;
            }
        }

        // ---- Kopfzeile ----
        let bar = Rect::from_min_max(full.min, pos2(full.max.x, full.min.y + top_h));
        p.rect_filled(bar, CornerRadius::ZERO, Color32::from_white_alpha(150));
        title(&p, pos2(bar.min.x + 110.0, bar.center().y), 30.0);
        if self.screen != Screen::Name && !self.name.is_empty() {
            let text = if self.screen == Screen::Play { format!("{} · Stufe {}", self.name, self.stufe()) } else { self.name.clone() };
            let g = p.layout_no_wrap(text, FontId::proportional(26.0), INK);
            // mittig, aber nie unter die Knöpfe rechts
            let gx = (bar.center().x - g.size().x / 2.0).min(bar.max.x - 420.0 - g.size().x);
            p.galley(pos2(gx, bar.center().y - g.size().y / 2.0), g, INK);
        }
        let mut x = bar.max.x - 16.0;
        let mut right_btn = |ui: &mut egui::Ui, id: &str, text: &str, w: f32| {
            let r = Rect::from_min_size(pos2(x - w, bar.center().y - 22.0), vec2(w, 44.0));
            x -= w + 10.0;
            button(ui, r, id, text, LIGHT, INK, 18.0)
        };
        if self.screen == Screen::Play && right_btn(ui, "pause", if self.paused { "Weiter" } else { "Pause" }, 100.0).clicked() {
            self.paused = !self.paused;
        }
        if right_btn(ui, "ton", if self.ton { "Ton an" } else { "Ton aus" }, 100.0).clicked() {
            self.ton = !self.ton;
        }
        if right_btn(ui, "hilfe", if self.hilfe { "Tasten-Hilfe an" } else { "Tasten-Hilfe aus" }, 170.0).clicked() {
            self.hilfe = !self.hilfe;
        }

        ctx.request_repaint_after(Duration::from_millis(16));
    }

    /// Fenster mitten im Spiel geschlossen: Ergebnis trotzdem behalten.
    fn on_exit(&mut self) {
        if self.screen == Screen::Play {
            self.save_result();
        }
    }
}

/// „Walphabet“ in bunten Pastell-Buchstaben.
fn title(p: &Painter, c: Pos2, size: f32) {
    let word = "Walphabet";
    let cols = [0xE07A9B, 0xE89B5A, 0xD6B23A, 0x5DB57A, 0x3FAFC4, 0x5B8BE0, 0x8C74DE, 0xD26FC9, 0xE07A9B];
    let font = FontId::proportional(size);
    let ws: Vec<f32> = word.chars().map(|ch| p.layout_no_wrap(ch.to_string(), font.clone(), INK).size().x).collect();
    let total: f32 = ws.iter().sum();
    let mut x = c.x - total / 2.0;
    for (i, ch) in word.chars().enumerate() {
        p.text(pos2(x, c.y), Align2::LEFT_CENTER, ch.to_string(), font.clone(), hex(cols[i]));
        x += ws[i];
    }
}

/// Fenster-/Dock-Icon. Ohne eigenes Icon zeigt eframe sein Standard-Logo.
fn icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../packaging/walphabet.png")).unwrap_or_default()
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Walphabet")
            .with_app_id("walphabet")
            .with_icon(icon())
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([1000.0, 680.0])
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native("Walphabet", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
