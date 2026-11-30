//! Klänge werden beim Start als WAV erzeugt und abgespielt: Linux über paplay / pw-play / aplay,
//! macOS über afplay, Windows über rodio. Fehlt die Möglichkeit, bleibt es einfach still.

use std::{
    f32::consts::TAU,
    path::{Path, PathBuf},
};

const RATE: u32 = 44_100;

/// Pentatonik (C-Dur): klingt in jeder Reihenfolge freundlich.
const PENTA: [f32; 12] = [
    523.25, 587.33, 659.25, 783.99, 880.00, 1046.50, 1174.66, 1318.51, 1567.98, 1760.00, 2093.00, 2349.32,
];

pub struct Sound {
    dir: PathBuf,
    ausgabe: Ausgabe,
}

/// Weicher Glocken-/Marimba-Ton: Grundton + leise Obertöne, kurzer Anschlag, exponentielles Ausklingen.
fn add_note(buf: &mut [f32], start: f32, freq: f32, dur: f32, amp: f32) {
    let s0 = (start * RATE as f32) as usize;
    let n = (dur * RATE as f32) as usize;
    for i in 0..n {
        let idx = s0 + i;
        if idx >= buf.len() {
            break;
        }
        let t = i as f32 / RATE as f32;
        let attack = (t / 0.006).min(1.0);
        let env = attack * (-t * 5.5 / dur.max(0.05)).exp();
        let v = (TAU * freq * t).sin() + 0.25 * (TAU * 2.0 * freq * t).sin() * (-t * 9.0).exp()
            + 0.08 * (TAU * 3.0 * freq * t).sin() * (-t * 14.0).exp();
        buf[idx] += v * env * amp;
    }
}

fn write_wav(path: &Path, buf: &[f32]) -> std::io::Result<()> {
    let mut out = Vec::with_capacity(44 + buf.len() * 2);
    let data_len = (buf.len() * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in buf {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    std::fs::write(path, out)
}

impl Sound {
    pub fn new() -> Self {
        let dir = dirs::cache_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("abc-schreiber");
        let _ = std::fs::create_dir_all(&dir);

        // Ein Ton pro Buchstabenposition im Wort, aufsteigend
        for (i, f) in PENTA.iter().enumerate() {
            let mut b = vec![0.0; (RATE as f32 * 0.45) as usize];
            add_note(&mut b, 0.0, *f, 0.45, 0.22);
            let _ = write_wav(&dir.join(format!("ton{i}.wav")), &b);
        }
        // Wort geschafft: kleines Arpeggio
        {
            let mut b = vec![0.0; (RATE as f32 * 1.2) as usize];
            for (k, f) in [523.25, 659.25, 783.99, 1046.50].iter().enumerate() {
                add_note(&mut b, k as f32 * 0.09, *f, 0.7, 0.2);
            }
            add_note(&mut b, 0.36, 1318.51, 0.8, 0.12);
            add_note(&mut b, 0.36, 1567.98, 0.8, 0.08);
            let _ = write_wav(&dir.join("wort.wav"), &b);
        }
        // Buchstabe geschafft (5 Wörter): etwas größere Melodie
        {
            let mut b = vec![0.0; (RATE as f32 * 2.0) as usize];
            let mel = [(0.0, 783.99), (0.12, 1046.50), (0.24, 1318.51), (0.36, 1567.98), (0.56, 1318.51), (0.68, 1567.98)];
            for (t, f) in mel {
                add_note(&mut b, t, f, 0.6, 0.18);
            }
            for f in [1046.50, 1318.51, 1567.98, 2093.0] {
                add_note(&mut b, 0.86, f, 1.1, 0.09);
            }
            let _ = write_wav(&dir.join("buchstabe.wav"), &b);
        }

        Self { dir, ausgabe: Ausgabe::new() }
    }

    fn play_file(&self, name: &str) {
        self.ausgabe.play(self.dir.join(name));
    }

    /// Ton für den i-ten richtigen Buchstaben im Wort.
    pub fn letter(&self, i: usize) {
        self.play_file(&format!("ton{}.wav", i.min(PENTA.len() - 1)));
    }

    pub fn word_done(&self) {
        self.play_file("wort.wav");
    }

    pub fn letter_done(&self) {
        self.play_file("buchstabe.wav");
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
