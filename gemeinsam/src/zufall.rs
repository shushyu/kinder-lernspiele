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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gleicher_startwert_gleiche_folge() {
        let (mut a, mut b) = (Zufall::mit_startwert(42), Zufall::mit_startwert(42));
        for _ in 0..100 {
            assert_eq!(a.zahl(), b.zahl());
        }
    }

    #[test]
    fn zahlen_liegen_in_0_bis_1_und_streuen() {
        let mut z = Zufall::mit_startwert(7);
        let v: Vec<f32> = (0..10_000).map(|_| z.zahl()).collect();
        assert!(v.iter().all(|x| (0.0..1.0).contains(x)));
        let mittel = v.iter().sum::<f32>() / v.len() as f32;
        assert!((mittel - 0.5).abs() < 0.02, "Mittelwert {mittel}");
    }

    #[test]
    fn startwert_null_bleibt_nicht_haengen() {
        let mut z = Zufall::mit_startwert(0);
        let a = z.zahl();
        assert_ne!(a, z.zahl());
    }
}
