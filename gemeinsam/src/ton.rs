//! Tonausgabe. Die Klänge erzeugt jedes Programm selbst als WAV (`write_wav`) im Cache-Ordner;
//! abgespielt wird unter Linux über paplay / pw-play / aplay, unter macOS über afplay,
//! unter Windows über rodio. Fehlt die Möglichkeit, bleibt es einfach still.

use std::path::{Path, PathBuf};

/// Abtastrate aller Klänge.
pub const RATE: u32 = 44_100;

/// Schreibt 16 Bit mono mit `RATE`. Der Windows-Teil von `Ausgabe` liest genau dieses Format.
pub fn write_wav(path: &Path, buf: &[f32]) -> std::io::Result<()> {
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

/// Linux und macOS: vorhandenes Abspielprogramm starten.
#[cfg(not(windows))]
pub struct Ausgabe {
    player: Option<(&'static str, &'static [&'static str])>,
}

#[cfg(not(windows))]
impl Ausgabe {
    #[cfg(not(target_os = "macos"))]
    const PLAYER: &'static [(&'static str, &'static [&'static str])] =
        &[("paplay", &[]), ("pw-play", &[]), ("aplay", &["-q"])];
    #[cfg(target_os = "macos")]
    const PLAYER: &'static [(&'static str, &'static [&'static str])] = &[("afplay", &[])];

    pub fn new() -> Self {
        Self { player: Self::PLAYER.iter().copied().find(|(bin, _)| in_path(bin)) }
    }

    pub fn play(&self, path: PathBuf) {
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
pub struct Ausgabe {
    geraet: Option<rodio::MixerDeviceSink>,
}

#[cfg(windows)]
impl Ausgabe {
    pub fn new() -> Self {
        let mut geraet = rodio::DeviceSinkBuilder::open_default_sink().ok();
        if let Some(g) = &mut geraet {
            g.log_on_drop(false);
        }
        Self { geraet }
    }

    pub fn play(&self, path: PathBuf) {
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

impl Default for Ausgabe {
    fn default() -> Self {
        Self::new()
    }
}
