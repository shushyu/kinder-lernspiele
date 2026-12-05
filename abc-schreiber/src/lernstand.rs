//! Lernstand: welcher Buchstabe und welches Wort dran ist, wie weit getippt wurde, Sterne.
//! Ohne Oberfläche – Tasten liefern [`Ereignis`]se, die Oberfläche macht daraus Blatt, Klang
//! und Konfetti und ruft nach der Freude-Pause [`Lernstand::weiter`] auf.

use crate::Wort;
use crate::fortschritt::Fortschritt;
use crate::woerter::ABC;

/// Wörter je Buchstabe. Daran hängen auch der Typ von `ABC` in `woerter.rs`,
/// die Obergrenze in `fortschritt.rs` und die Punkte auf der Karte.
pub const WOERTER: usize = 5;

#[derive(Debug, PartialEq)]
pub enum Ereignis {
    /// Richtiger Buchstabe; `nr` = Stelle im Wort (für die steigende Tonleiter).
    Richtig { ch: char, nr: usize },
    /// Wort geschafft, der Buchstabe hat noch weitere Wörter.
    WortFertig,
    /// Fünftes Wort geschafft: Stern für den Buchstaben.
    BuchstabeFertig,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lernstand {
    /// Index in `ABC`
    pub letter: usize,
    /// Index des Worts beim Buchstaben (0..5)
    pub word: usize,
    /// Wie viele Buchstaben des aktuellen Worts schon richtig getippt sind
    pub pos: usize,
    /// Geschaffte Wörter je Buchstabe in der laufenden Runde (0..5)
    pub progress: [u8; 26],
    pub stars: [bool; 26],
    /// true = GROSSBUCHSTABEN (wie auf den Tasten), false = normale Schreibweise
    pub gross: bool,
    pub ton: bool,
    /// Wort geschafft, Freude-Pause läuft: `Some(buchstabe_fertig)`. Tasten zählen dann nicht.
    pub fertig: Option<bool>,
}

impl Lernstand {
    pub fn aus(f: Fortschritt) -> Self {
        Self {
            letter: f.letter,
            word: f.progress[f.letter] as usize % WOERTER,
            pos: 0,
            progress: f.progress,
            stars: f.stars,
            gross: f.gross,
            ton: f.ton,
            fertig: None,
        }
    }

    /// Was in `fortschritt.txt` gehört.
    pub fn fortschritt(&self) -> Fortschritt {
        Fortschritt {
            letter: self.letter,
            gross: self.gross,
            ton: self.ton,
            progress: self.progress,
            stars: self.stars,
        }
    }

    pub fn wort(&self) -> &'static Wort {
        &ABC[self.letter].1[self.word]
    }

    /// Zielwort in der gewählten Schreibweise.
    pub fn ziel(&self) -> Vec<char> {
        schreibweise(self.wort().text, self.gross)
    }

    /// Mitten in einem Wort (angefangen, noch nicht fertig)?
    pub fn angefangen(&self) -> bool {
        self.pos > 0 && self.fertig.is_none()
    }

    /// Taste gedrückt. Falsche Taste → keine Ereignisse, nichts ändert sich.
    pub fn taste(&mut self, c: char) -> Vec<Ereignis> {
        let mut ev = Vec::new();
        if self.fertig.is_some() {
            return ev;
        }
        let t = self.ziel();
        let Some(&want) = t.get(self.pos) else { return ev };
        if !c.to_uppercase().eq(want.to_uppercase()) {
            return ev; // Falsche Taste: es passiert nichts.
        }
        ev.push(Ereignis::Richtig { ch: want, nr: self.pos });
        self.pos += 1;
        if self.pos == t.len() {
            let letter_done = self.word == WOERTER - 1;
            self.fertig = Some(letter_done);
            if letter_done {
                self.progress[self.letter] = 0;
                self.stars[self.letter] = true;
                ev.push(Ereignis::BuchstabeFertig);
            } else {
                self.progress[self.letter] = (self.word + 1) as u8;
                ev.push(Ereignis::WortFertig);
            }
        }
        ev
    }

    /// Nach der Freude-Pause: nächstes Wort bzw. nächster Buchstabe (nach Z wieder A).
    pub fn weiter(&mut self) {
        let Some(letter_done) = self.fertig.take() else { return };
        if letter_done {
            self.letter = (self.letter + 1) % ABC.len();
            self.word = self.progress[self.letter] as usize % WOERTER;
        } else {
            self.word += 1;
        }
        self.pos = 0;
    }

    /// Buchstabe in der ABC-Leiste gewählt: dort weiter, wo das Kind aufgehört hat.
    pub fn waehle(&mut self, l: usize) {
        self.letter = l;
        self.word = self.progress[l] as usize % WOERTER;
        self.pos = 0;
        self.fertig = None;
    }

    /// Angefangenes Wort von vorn (z. B. neues Blatt).
    pub fn wort_neu(&mut self) {
        self.pos = 0;
    }

    /// Alles zurücksetzen: Fortschritt, Sterne – Start bei A. Einstellungen bleiben.
    pub fn von_vorn(&mut self) {
        *self = Self { gross: self.gross, ton: self.ton, ..Self::aus(Fortschritt::default()) };
    }
}

/// Wort in der gewählten Schreibweise: GROSS wie auf den Tasten, sonst „Affe“.
/// Abkürzungen bleiben immer groß.
pub fn schreibweise(wort: &str, gross: bool) -> Vec<char> {
    if gross || matches!(wort, "CD" | "ICE") {
        return wort.chars().collect();
    }
    let mut cs = wort.chars();
    let mut v: Vec<char> = cs.next().into_iter().collect();
    v.extend(cs.flat_map(|c| c.to_lowercase()));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(v: Vec<char>) -> String {
        v.into_iter().collect()
    }

    fn neu() -> Lernstand {
        Lernstand::aus(Fortschritt::default())
    }

    /// Tippt das aktuelle Wort ganz und gibt die Ereignisse zurück.
    fn wort_tippen(l: &mut Lernstand) -> Vec<Ereignis> {
        l.ziel().into_iter().flat_map(|c| l.taste(c)).collect()
    }

    #[test]
    fn schreibweise_gross_und_normal() {
        assert_eq!(text(schreibweise("AFFE", true)), "AFFE");
        assert_eq!(text(schreibweise("AFFE", false)), "Affe");
        assert_eq!(text(schreibweise("LÖWE", false)), "Löwe");
        assert_eq!(text(schreibweise("WÜRFEL", false)), "Würfel");
    }

    #[test]
    fn abkuerzungen_bleiben_gross() {
        assert_eq!(text(schreibweise("CD", false)), "CD");
        assert_eq!(text(schreibweise("ICE", false)), "ICE");
    }

    #[test]
    fn start_bei_a_mit_dem_ersten_wort() {
        let l = neu();
        assert_eq!((l.letter, l.word, l.pos), (0, 0, 0));
        assert_eq!(text(l.ziel()), "AFFE");
    }

    #[test]
    fn richtige_tasten_in_beliebiger_schreibung() {
        let mut l = neu();
        assert_eq!(l.taste('a'), vec![Ereignis::Richtig { ch: 'A', nr: 0 }]);
        assert_eq!(l.taste('F'), vec![Ereignis::Richtig { ch: 'F', nr: 1 }]);
        assert_eq!(l.pos, 2);
    }

    #[test]
    fn falsche_taste_aendert_nichts() {
        let mut l = neu();
        l.taste('A');
        let vorher = l.clone();
        for c in ['X', 'e', '1', 'ä'] {
            assert!(l.taste(c).is_empty(), "{c:?}");
        }
        assert_eq!(l, vorher);
    }

    #[test]
    fn wort_fertig_dann_pause_dann_naechstes_wort() {
        let mut l = neu();
        let ev = wort_tippen(&mut l);
        assert_eq!(ev.last(), Some(&Ereignis::WortFertig));
        assert_eq!(l.progress[0], 1);
        assert_eq!(l.fertig, Some(false));
        assert!(l.taste('A').is_empty(), "in der Pause zählen Tasten nicht");
        l.weiter();
        assert_eq!((l.letter, l.word, l.pos, l.fertig), (0, 1, 0, None));
        assert_eq!(text(l.ziel()), "AUTO");
    }

    #[test]
    fn fuenf_woerter_geben_einen_stern_und_den_naechsten_buchstaben() {
        let mut l = neu();
        for i in 0..WOERTER {
            let ev = wort_tippen(&mut l);
            let erwartet = if i == WOERTER - 1 { Ereignis::BuchstabeFertig } else { Ereignis::WortFertig };
            assert_eq!(ev.last(), Some(&erwartet));
            l.weiter();
        }
        assert!(l.stars[0]);
        assert_eq!(l.progress[0], 0, "Runde für A beginnt von vorn");
        assert_eq!((l.letter, l.word), (1, 0));
    }

    #[test]
    fn nach_z_kommt_a() {
        let mut l = neu();
        l.waehle(25);
        l.word = WOERTER - 1;
        wort_tippen(&mut l);
        l.weiter();
        assert_eq!(l.letter, 0);
    }

    #[test]
    fn gewaehlter_buchstabe_macht_dort_weiter() {
        let mut f = Fortschritt::default();
        f.progress[1] = 3;
        let mut l = Lernstand::aus(f);
        l.taste('A');
        assert!(l.angefangen());
        l.waehle(1);
        assert_eq!((l.letter, l.word, l.pos), (1, 3, 0));
        assert!(!l.angefangen());
    }

    #[test]
    fn fertiges_wort_gilt_nicht_als_angefangen() {
        // Klick in die ABC-Leiste während der Freude-Pause: keine zusätzliche Leerzeile
        let mut l = neu();
        wort_tippen(&mut l);
        assert!(!l.angefangen());
        l.waehle(2);
        assert_eq!(l.fertig, None);
        l.weiter(); // kommt die Pause danach noch, passiert nichts
        assert_eq!((l.letter, l.word), (2, 0));
    }

    #[test]
    fn gespeicherter_fortschritt_bestimmt_das_wort() {
        let mut f = Fortschritt { letter: 3, ..Default::default() };
        f.progress[3] = 2;
        let l = Lernstand::aus(f.clone());
        assert_eq!((l.letter, l.word), (3, 2));
        assert_eq!(l.fortschritt(), f);
    }

    #[test]
    fn normale_schreibweise_tippt_sich_genauso() {
        let mut l = Lernstand { gross: false, ..neu() };
        assert_eq!(text(l.ziel()), "Affe");
        let ev = wort_tippen(&mut l);
        assert_eq!(ev[1], Ereignis::Richtig { ch: 'f', nr: 1 });
        assert_eq!(ev.last(), Some(&Ereignis::WortFertig));
    }

    #[test]
    fn von_vorn_behaelt_die_einstellungen() {
        let mut l = Lernstand { gross: false, ton: false, ..neu() };
        for _ in 0..7 {
            wort_tippen(&mut l);
            l.weiter();
        }
        l.von_vorn();
        assert_eq!(l, Lernstand { gross: false, ton: false, ..neu() });
    }
}
