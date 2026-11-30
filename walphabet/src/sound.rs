//! Klänge werden beim Start als WAV erzeugt und abgespielt: Linux über paplay / pw-play / aplay,
//! macOS über afplay, Windows über rodio. Fehlt die Möglichkeit, bleibt es einfach still.

use std::{
    f32::consts::TAU,
    path::{Path, PathBuf},
};

const RATE: u32 = 44_100;

/// Pentatonik (C-Dur) – klingt in jeder Reihenfolge freundlich.
const PENTA: [f32; 10] = [523.25, 587.33, 659.25, 783.99, 880.00, 1046.50, 1174.66, 1318.51, 1567.98, 1760.00];

pub struct Sound {
    dir: PathBuf,
    ausgabe: Ausgabe,
}

fn buf(secs: f32) -> Vec<f32> {
    vec![0.0; (secs * RATE as f32) as usize]
}

/// Glockenton: Grundton + leise Obertöne, kurzer Anschlag, weiches Ausklingen.
fn bell(b: &mut [f32], start: f32, f: f32, dur: f32, amp: f32) {
    let s0 = (start * RATE as f32) as usize;
    for i in 0..(dur * RATE as f32) as usize {
        let Some(slot) = b.get_mut(s0 + i) else { break };
        let t = i as f32 / RATE as f32;
        let env = (t / 0.005).min(1.0) * (-t * 5.0 / dur).exp();
        let v = (TAU * f * t).sin()
            + 0.3 * (TAU * 2.0 * f * t).sin() * (-t * 8.0).exp()
            + 0.1 * (TAU * 3.01 * f * t).sin() * (-t * 12.0).exp();
        *slot += v * env * amp;
    }
}

/// „Blubb“: weich fallender Ton mit leichtem Wabern.
fn blub(b: &mut [f32], start: f32, f0: f32, f1: f32, dur: f32, amp: f32) {
    let s0 = (start * RATE as f32) as usize;
    let mut ph = 0.0f32;
    for i in 0..(dur * RATE as f32) as usize {
        let Some(slot) = b.get_mut(s0 + i) else { break };
        let t = i as f32 / RATE as f32;
        let k = t / dur;
        let f = f0 + (f1 - f0) * k * k * 0.6 + (f1 - f0) * k * 0.4 + 12.0 * (TAU * 18.0 * t).sin();
        ph += TAU * f / RATE as f32;
        let env = (t / 0.01).min(1.0) * (1.0 - k).powf(1.6);
        *slot += ph.sin() * env * amp;
    }
}

fn write_wav(path: &Path, b: &[f32]) {
    let n = (b.len() * 2) as u32;
    let mut o = Vec::with_capacity(44 + b.len() * 2);
    o.extend_from_slice(b"RIFF");
    o.extend_from_slice(&(36 + n).to_le_bytes());
    o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&RATE.to_le_bytes());
    o.extend_from_slice(&(RATE * 2).to_le_bytes());
    o.extend_from_slice(&2u16.to_le_bytes());
    o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data");
    o.extend_from_slice(&n.to_le_bytes());
    for s in b {
        o.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    let _ = std::fs::write(path, o);
}

impl Sound {
    pub fn new() -> Self {
        let dir = dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("walphabet");
        let _ = std::fs::create_dir_all(&dir);

        // Gefangen: Glocke + Oktav-Glitzern, Tonhöhe steigt mit der Serie
        for (i, f) in PENTA.iter().enumerate() {
            let mut b = buf(0.7);
            bell(&mut b, 0.0, *f, 0.6, 0.22);
            bell(&mut b, 0.06, f * 2.0, 0.4, 0.07);
            write_wav(&dir.join(format!("fang{i}.wav")), &b);
        }
        // Neuer Buchstabe aus der Wolke: ganz leises Pling
        {
            let mut b = buf(0.4);
            bell(&mut b, 0.0, 1567.98, 0.35, 0.05);
            write_wav(&dir.join("pling.wav"), &b);
        }
        // Wal frisst: zwei freundliche Blubbs
        {
            let mut b = buf(0.6);
            blub(&mut b, 0.0, 330.0, 170.0, 0.28, 0.28);
            blub(&mut b, 0.2, 260.0, 140.0, 0.3, 0.2);
            write_wav(&dir.join("blubb.wav"), &b);
        }
        // Spielstart
        {
            let mut b = buf(1.2);
            for (k, f) in [523.25, 659.25, 783.99, 1046.50].iter().enumerate() {
                bell(&mut b, k as f32 * 0.12, *f, 0.6, 0.18);
            }
            write_wav(&dir.join("start.wav"), &b);
        }
        // Neue Stufe: kleiner Lauf nach oben
        {
            let mut b = buf(1.2);
            for (k, f) in [783.99, 880.0, 1046.5, 1318.51, 1567.98].iter().enumerate() {
                bell(&mut b, k as f32 * 0.08, *f, 0.6, 0.14);
            }
            write_wav(&dir.join("stufe.wav"), &b);
        }
        // Goldblase: hohes Glitzern
        {
            let mut b = buf(1.2);
            for (k, f) in [1567.98, 2093.0, 1760.0, 2349.32, 2637.02].iter().enumerate() {
                bell(&mut b, k as f32 * 0.06, *f, 0.6, 0.09);
            }
            write_wav(&dir.join("gold.wav"), &b);
        }
        // Runde fertig
        {
            let mut b = buf(2.4);
            let mel = [
                (0.0, 783.99),
                (0.15, 880.0),
                (0.3, 1046.5),
                (0.45, 1318.51),
                (0.7, 1174.66),
                (0.85, 1318.51),
                (1.0, 1567.98),
            ];
            for (t, f) in mel {
                bell(&mut b, t, f, 0.6, 0.16);
            }
            for f in [523.25, 659.25, 783.99, 1046.5] {
                bell(&mut b, 1.2, f, 1.1, 0.08);
            }
            write_wav(&dir.join("ende.wav"), &b);
        }

        Self { dir, ausgabe: Ausgabe::new() }
    }

    fn play(&self, name: &str) {
        self.ausgabe.play(self.dir.join(name));
    }

    pub fn catch(&self, streak: usize) {
        self.play(&format!("fang{}.wav", streak.min(PENTA.len() - 1)));
    }
    pub fn pling(&self) {
        self.play("pling.wav");
    }
    pub fn blubb(&self) {
        self.play("blubb.wav");
    }
    pub fn start(&self) {
        self.play("start.wav");
    }
    pub fn stufe(&self) {
        self.play("stufe.wav");
    }
    pub fn gold(&self) {
        self.play("gold.wav");
    }
    pub fn ende(&self) {
        self.play("ende.wav");
    }
}

// ---------- Ausgabe ----------

/// Linux und macOS: vorhandenes Abspielprogramm starten.
#[cfg(not(windows))]
struct Ausgabe {
    player: Option<(&'static str, &'static [&'static str])>,
}

#[cfg(not(windows))]
impl Ausgabe {
    #[cfg(not(target_os = "macos"))]
    const PLAYER: &'static [(&'static str, &'static [&'static str])] =
        &[("paplay", &[]), ("pw-play", &[]), ("aplay", &["-q"])];
    #[cfg(target_os = "macos")]
    const PLAYER: &'static [(&'static str, &'static [&'static str])] = &[("afplay", &[])];

    fn new() -> Self {
        Self { player: Self::PLAYER.iter().copied().find(|(bin, _)| in_path(bin)) }
    }

    fn play(&self, path: PathBuf) {
        use std::process::{Command, Stdio};
        let Some((bin, args)) = self.player else { return };
        std::thread::spawn(move || {
            let _ = Command::new(bin)
                .args(args)
                .arg(path)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        });
    }
}

#[cfg(not(windows))]
fn in_path(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
        .unwrap_or(false)
}

/// Windows: kein passendes Abspielprogramm vorhanden, daher direkt über rodio.
#[cfg(windows)]
struct Ausgabe {
    geraet: Option<rodio::MixerDeviceSink>,
}

#[cfg(windows)]
impl Ausgabe {
    fn new() -> Self {
        let mut geraet = rodio::DeviceSinkBuilder::open_default_sink().ok();
        if let Some(g) = &mut geraet {
            g.log_on_drop(false);
        }
        Self { geraet }
    }

    fn play(&self, path: PathBuf) {
        let Some(g) = &self.geraet else { return };
        let Ok(wav) = std::fs::read(path) else { return };
        // eigene WAVs aus write_wav: 44 Byte Kopf, dann 16 Bit mono
        let Some(daten) = wav.get(44..) else { return };
        let samples: Vec<f32> =
            daten.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
        let (Some(mono), Some(rate)) = (std::num::NonZero::new(1), std::num::NonZero::new(RATE)) else { return };
        g.mixer().add(rodio::buffer::SamplesBuffer::new(mono, rate, samples));
    }
}
