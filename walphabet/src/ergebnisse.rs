//! `ergebnisse.csv` lesen und Zeilen dafür bauen. Das Format muss kompatibel bleiben:
//! `datum;name;gefangen;gegessen;gegessene_buchstaben`, mit Kopfzeile, es wird nur angehängt.

pub const KOPF: &str = "datum;name;gefangen;gegessen;gegessene_buchstaben\n";

/// Eine gespielte Runde, soweit sie beim Start gebraucht wird
/// (bekannte Namen, Rekord, gefressene Buchstaben kommen öfter).
#[derive(Clone, Debug, PartialEq)]
pub struct Ergebnis {
    pub name: String,
    pub gefangen: usize,
    pub gegessen_buchstaben: String,
}

/// Kopfzeile und kaputte Zeilen werden übergangen – nie ein Fehler.
pub fn lesen(s: &str) -> Vec<Ergebnis> {
    s.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split(';').collect();
            if f.len() < 5 {
                return None;
            }
            Some(Ergebnis {
                name: f[1].to_owned(),
                gefangen: f[2].parse().ok()?,
                gegessen_buchstaben: f[4].to_owned(),
            })
        })
        .collect()
}

/// Eine Zeile zum Anhängen. Ein `;` im Namen wird zum Leerzeichen.
pub fn zeile(datum: &str, name: &str, gefangen: usize, gegessene: &str) -> String {
    format!("{datum};{};{gefangen};{};{gegessene}\n", name.replace(';', " "), gegessene.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeile_im_bisherigen_format() {
        assert_eq!(zeile("2026-12-05 10:30", "Mia", 23, "QXY"), "2026-12-05 10:30;Mia;23;3;QXY\n");
        assert_eq!(zeile("d", "Ma;ja", 0, ""), "d;Ma ja;0;0;\n");
    }

    #[test]
    fn kopfzeile_wird_uebersprungen() {
        let s = format!("{KOPF}{}{}", zeile("d", "Mia", 23, "QX"), zeile("d", "Ben", 5, ""));
        let e = lesen(&s);
        assert_eq!(e.len(), 2);
        assert_eq!(e[0], Ergebnis { name: "Mia".into(), gefangen: 23, gegessen_buchstaben: "QX".into() });
        assert_eq!(e[1].gegessen_buchstaben, "");
    }

    #[test]
    fn kaputte_zeilen_werden_uebergangen() {
        let s = format!("{KOPF}zu;kurz\nd;Mia;viele;0;\n\nd;Ben;7;1;A\n");
        let e = lesen(&s);
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].name, "Ben");
    }

    #[test]
    fn leere_datei() {
        assert!(lesen("").is_empty());
        assert!(lesen(KOPF).is_empty());
    }
}
