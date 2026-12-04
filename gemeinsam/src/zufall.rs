//! Kleiner Xorshift-Zufall – bewusst ohne `rand`-Crate.

pub struct Zufall(u64);

impl Zufall {
    /// Fester Startwert: gleiche Folge bei jedem Lauf (für Tests).
    pub fn mit_startwert(s: u64) -> Self {
        Self(if s == 0 { 0x9E37_79B9_7F4A_7C15 } else { s })
    }

    /// Startwert aus der Uhrzeit.
    pub fn aus_uhrzeit() -> Self {
        let ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        Self::mit_startwert(0x9E37_79B9_7F4A_7C15 ^ ns)
    }

    /// Gleichverteilt in 0..1.
    pub fn zahl(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
}
