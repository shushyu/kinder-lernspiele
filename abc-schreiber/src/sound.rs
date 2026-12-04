//! Klänge werden beim Start als WAV erzeugt und über `gemeinsam::ton::Ausgabe` abgespielt.

use gemeinsam::ton::{Ausgabe, RATE, write_wav};
use std::{f32::consts::TAU, path::PathBuf};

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


impl Sound {
    pub fn new() -> Self {
        let dir = gemeinsam::pfade::cache("abc-schreiber");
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
