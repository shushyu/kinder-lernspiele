//! `fortschritt.txt` lesen und schreiben. Das Format muss kompatibel bleiben:
//! `buchstabe=A`, `gross=0/1`, `ton=0/1`, `sterne=` Buchstaben mit Stern,
//! dazu `A=1`…`A=4` = geschaffte Wörter der laufenden Runde (Zeile fehlt bei 0).

use crate::lernstand::WOERTER;
use crate::woerter::ABC;

/// Was zwischen zwei Starts erhalten bleibt.
#[derive(Clone, Debug, PartialEq)]
pub struct Fortschritt {
    pub letter: usize,
    pub gross: bool,
    pub ton: bool,
    pub progress: [u8; 26],
    pub stars: [bool; 26],
}

impl Default for Fortschritt {
    fn default() -> Self {
        Self { letter: 0, gross: true, ton: true, progress: [0; 26], stars: [false; 26] }
    }
}

/// Unbekannte oder kaputte Zeilen werden übergangen – nie ein Fehler.
pub fn lesen(s: &str) -> Fortschritt {
    let mut f = Fortschritt::default();
    for line in s.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match k {
            "buchstabe" => {
                if let Some(i) = ABC.iter().position(|(c, _)| c.to_string() == v) {
                    f.letter = i;
                }
            }
            "sterne" => {
                for c in v.chars() {
                    if let Some(i) = ABC.iter().position(|(l, _)| *l == c) {
                        f.stars[i] = true;
                    }
                }
            }
            "gross" => f.gross = v != "0",
            "ton" => f.ton = v != "0",
            _ => {
                if let (Some(i), Ok(n)) = (ABC.iter().position(|(l, _)| l.to_string() == k), v.parse::<u8>()) {
                    f.progress[i] = n.min(WOERTER as u8 - 1);
                }
            }
        }
    }
    f
}

pub fn schreiben(f: &Fortschritt) -> String {
    let mut s = format!("buchstabe={}\ngross={}\nton={}\nsterne=", ABC[f.letter].0, f.gross as u8, f.ton as u8);
    for (i, (c, _)) in ABC.iter().enumerate() {
        if f.stars[i] {
            s.push(*c);
        }
    }
    s.push('\n');
    for (i, (c, _)) in ABC.iter().enumerate() {
        if f.progress[i] > 0 {
            s.push_str(&format!("{c}={}\n", f.progress[i]));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leere_datei_gibt_startwerte() {
        assert_eq!(lesen(""), Fortschritt::default());
    }

    #[test]
    fn bestehende_datei_wird_gelesen() {
        let f = lesen("buchstabe=D\ngross=0\nton=1\nsterne=AC\nB=2\nD=4\n");
        assert_eq!(f.letter, 3);
        assert!(!f.gross);
        assert!(f.ton);
        assert!(f.stars[0] && !f.stars[1] && f.stars[2]);
        assert_eq!(f.progress[1], 2);
        assert_eq!(f.progress[3], 4);
    }

    #[test]
    fn schreiben_ergibt_genau_das_bisherige_format() {
        let mut f = Fortschritt { letter: 3, ton: false, ..Default::default() };
        f.stars[0] = true;
        f.stars[2] = true;
        f.progress[1] = 2;
        assert_eq!(schreiben(&f), "buchstabe=D\ngross=1\nton=0\nsterne=AC\nB=2\n");
    }

    #[test]
    fn hin_und_zurueck_bleibt_gleich() {
        let mut f = Fortschritt { letter: 25, gross: false, ton: false, ..Default::default() };
        f.stars = [true; 26];
        f.progress[7] = 1;
        f.progress[25] = 4;
        assert_eq!(lesen(&schreiben(&f)), f);
    }

    #[test]
    fn unsinn_wird_uebergangen() {
        let f = lesen("quatsch\nbuchstabe=ä\nA=99\nB=x\nsterne=a1!Z\n=\nfremd=1");
        assert_eq!(f.letter, 0);
        assert_eq!(f.progress[0], 4); // auf 4 begrenzt
        assert_eq!(f.progress[1], 0);
        assert!(f.stars[25] && f.stars.iter().filter(|s| **s).count() == 1);
    }
}
