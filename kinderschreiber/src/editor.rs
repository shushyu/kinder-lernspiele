//! Editor: Tippen, Löschen, Cursor, Ausrichtung – ohne Oberfläche.
//!
//! Jede Änderung wird erst an einer Kopie ausprobiert: passt sie nicht mehr auf die Seite,
//! bleibt alles beim Alten und die Methode gibt `false` zurück (die Oberfläche lässt das Blatt
//! wackeln). Übernommene Änderungen erhöhen `generation`, damit die Seitentextur neu entsteht.

use ab_glyph::FontRef;
use gemeinsam::seite::{self as page, Align, Caret, Doc, Layout, Letter, Rgb};

pub struct Editor {
    pub font: FontRef<'static>,
    pub doc: Doc,
    pub lay: Layout,
    /// Einfügeposition (0..=letters.len())
    pub cursor: usize,
    /// Zählt übernommene Änderungen am Dokument
    pub generation: u64,
    /// Merkt sich die x-Position bei ↑/↓
    goal_x: Option<f32>,
}

impl Editor {
    pub fn new(paper: Rgb, size_pt: f32) -> Self {
        let font = page::font();
        let doc = Doc::new(paper, size_pt);
        let lay = page::layout(&font, &doc);
        Self { font, doc, lay, cursor: 0, generation: 0, goal_x: None }
    }

    /// Übernimmt das Dokument nur, wenn es noch auf die Seite passt.
    fn try_apply(&mut self, doc: Doc) -> bool {
        let lay = page::layout(&self.font, &doc);
        if lay.overflow {
            return false;
        }
        self.doc = doc;
        self.lay = lay;
        self.generation += 1;
        true
    }

    pub fn caret(&self) -> Caret {
        self.lay.carets[self.cursor]
    }

    /// Zeichen an der Cursorposition einfügen. Zeichen, die die Schrift nicht kann, werden übergangen.
    pub fn tippe(&mut self, ch: char, color: Rgb) -> bool {
        self.goal_x = None;
        if !page::supported(&self.font, ch) {
            return true;
        }
        let mut d = self.doc.clone();
        let para = d.para_of(self.cursor);
        d.letters.insert(self.cursor, Letter { ch, color });
        if ch == '\n' {
            // neuer Absatz übernimmt die Ausrichtung des aktuellen
            d.aligns.insert(para + 1, d.aligns[para]);
        }
        let ok = self.try_apply(d);
        if ok {
            self.cursor += 1;
        }
        ok
    }

    /// Löscht das Zeichen an Index `idx`.
    fn remove_at(&mut self, idx: usize) -> bool {
        let mut d = self.doc.clone();
        let removed = d.letters.remove(idx);
        if removed.ch == '\n' {
            // Absätze verschmelzen: der obere behält seine Ausrichtung
            let para = d.para_of(idx);
            d.aligns.remove(para + 1);
        }
        self.try_apply(d)
    }

    pub fn ruecktaste(&mut self) -> bool {
        self.goal_x = None;
        if self.cursor == 0 {
            return true;
        }
        let ok = self.remove_at(self.cursor - 1);
        if ok {
            self.cursor -= 1;
        }
        ok
    }

    pub fn entf(&mut self) -> bool {
        self.goal_x = None;
        if self.cursor >= self.doc.letters.len() {
            return true;
        }
        self.remove_at(self.cursor)
    }

    pub fn links(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
        self.goal_x = None;
    }

    pub fn rechts(&mut self) {
        self.cursor = (self.cursor + 1).min(self.doc.letters.len());
        self.goal_x = None;
    }

    pub fn hoch(&mut self) {
        self.move_v(-1);
    }

    pub fn runter(&mut self) {
        self.move_v(1);
    }

    /// Eine Zeile hoch/runter, möglichst in derselben Spalte (auch über kurze Zeilen hinweg).
    fn move_v(&mut self, dir: i64) {
        let cur = self.lay.carets[self.cursor];
        let gx = *self.goal_x.get_or_insert(cur.x);
        let target = cur.line as i64 + dir;
        let best = self
            .lay
            .carets
            .iter()
            .enumerate()
            .filter(|(_, c)| c.line as i64 == target)
            .min_by(|a, b| (a.1.x - gx).abs().total_cmp(&(b.1.x - gx).abs()));
        self.cursor = match best {
            Some((i, _)) => i,
            None if dir < 0 => 0,
            None => self.doc.letters.len(),
        };
    }

    /// Pos1 / Ende innerhalb der aktuellen Zeile.
    pub fn zeilenrand(&mut self, ende: bool) {
        let line = self.lay.carets[self.cursor].line;
        let mut idx = self.lay.carets.iter().enumerate().filter(|(_, c)| c.line == line).map(|(i, _)| i);
        self.cursor = if ende { idx.max() } else { idx.next() }.unwrap_or(self.cursor);
        self.goal_x = None;
    }

    /// Ausrichtung des Absatzes, in dem der Cursor steht.
    pub fn ausrichtung(&self) -> Align {
        self.doc.aligns[self.doc.para_of(self.cursor)]
    }

    pub fn setze_ausrichtung(&mut self, a: Align) -> bool {
        self.goal_x = None;
        let mut d = self.doc.clone();
        let para = d.para_of(self.cursor);
        if d.aligns[para] == a {
            return true;
        }
        d.aligns[para] = a;
        self.try_apply(d)
    }

    pub fn setze_papier(&mut self, c: Rgb) -> bool {
        if self.doc.paper == c {
            return true;
        }
        let mut d = self.doc.clone();
        d.paper = c;
        self.try_apply(d)
    }

    pub fn setze_groesse(&mut self, pt: f32) -> bool {
        if self.doc.size_pt == pt {
            return true;
        }
        let mut d = self.doc.clone();
        d.size_pt = pt;
        self.try_apply(d)
    }

    /// Leeres Blatt, Papierfarbe und Größe bleiben.
    pub fn neu(&mut self) {
        let d = Doc::new(self.doc.paper, self.doc.size_pt);
        self.try_apply(d);
        self.cursor = 0;
        self.goal_x = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEISS: Rgb = Rgb(255, 255, 255);
    const ROT: Rgb = Rgb(230, 57, 70);

    fn ed(text: &str) -> Editor {
        let mut e = Editor::new(WEISS, 54.0);
        for ch in text.chars() {
            assert!(e.tippe(ch, ROT));
        }
        e
    }

    fn text(e: &Editor) -> String {
        e.doc.letters.iter().map(|l| l.ch).collect()
    }

    fn pruefe_invarianten(e: &Editor) {
        assert_eq!(e.lay.carets.len(), e.doc.letters.len() + 1);
        assert_eq!(e.doc.aligns.len(), text(e).matches('\n').count() + 1);
        assert!(e.cursor <= e.doc.letters.len());
    }

    #[test]
    fn tippen_fuegt_am_cursor_ein() {
        let mut e = ed("Hllo");
        e.cursor = 1;
        assert!(e.tippe('a', ROT));
        assert_eq!(text(&e), "Hallo");
        assert_eq!(e.cursor, 2);
        pruefe_invarianten(&e);
    }

    #[test]
    fn unbekannte_zeichen_werden_uebergangen() {
        let mut e = ed("a");
        let g = e.generation;
        assert!(e.tippe('\u{7}', ROT));
        assert!(e.tippe('\u{E000}', ROT)); // privates Zeichen, nicht in der Schrift
        assert_eq!(text(&e), "a");
        assert_eq!(e.generation, g);
    }

    #[test]
    fn neuer_absatz_uebernimmt_die_ausrichtung() {
        let mut e = ed("Titel");
        assert!(e.setze_ausrichtung(Align::Center));
        e.tippe('\n', ROT);
        e.tippe('x', ROT);
        assert_eq!(e.doc.aligns, vec![Align::Center, Align::Center]);
        pruefe_invarianten(&e);
    }

    #[test]
    fn ausrichtung_gilt_nur_fuer_den_absatz_mit_cursor() {
        let mut e = ed("a\nb\nc");
        e.cursor = 2; // Anfang von „b“
        e.setze_ausrichtung(Align::Right);
        assert_eq!(e.doc.aligns, vec![Align::Left, Align::Right, Align::Left]);
        assert_eq!(e.ausrichtung(), Align::Right);
    }

    #[test]
    fn absaetze_verschmelzen_und_der_obere_behaelt_die_ausrichtung() {
        let mut e = ed("a\nb");
        e.cursor = 0;
        e.setze_ausrichtung(Align::Center);
        e.cursor = 2;
        e.setze_ausrichtung(Align::Right);
        assert!(e.ruecktaste()); // löscht das '\n'
        assert_eq!(text(&e), "ab");
        assert_eq!(e.doc.aligns, vec![Align::Center]);
        assert_eq!(e.cursor, 1);
        pruefe_invarianten(&e);
    }

    #[test]
    fn loeschen_am_rand_tut_nichts() {
        let mut e = ed("ab");
        e.cursor = 0;
        assert!(e.ruecktaste());
        e.cursor = 2;
        assert!(e.entf());
        assert_eq!(text(&e), "ab");
        e.cursor = 0;
        assert!(e.entf());
        assert_eq!(text(&e), "b");
        assert_eq!(e.cursor, 0);
    }

    #[test]
    fn volle_seite_lehnt_ab_und_aendert_nichts() {
        let mut e = Editor::new(WEISS, 54.0);
        let mut n = 0;
        loop {
            let vorher = (text(&e), e.cursor, e.generation);
            if !e.tippe('\n', ROT) {
                assert_eq!((text(&e), e.cursor, e.generation), vorher, "abgelehnt → unverändert");
                break;
            }
            n += 1;
            assert!(n < 1000, "Seite wird nie voll");
        }
        assert!(n > 10);
        let g = e.generation;
        assert!(!e.setze_groesse(80.0), "größere Schrift passt nicht mehr");
        assert_eq!((e.doc.size_pt, e.generation), (54.0, g));
        assert!(e.setze_groesse(36.0), "kleinere passt");
        pruefe_invarianten(&e);
    }

    #[test]
    fn cursor_links_rechts_bleibt_im_text() {
        let mut e = ed("ab");
        e.rechts();
        assert_eq!(e.cursor, 2);
        e.links();
        e.links();
        e.links();
        assert_eq!(e.cursor, 0);
    }

    #[test]
    fn hoch_runter_merkt_sich_die_spalte() {
        let mut e = ed("Hallo\nA\nHallo");
        e.cursor = 4; // vor dem „o“ in Zeile 1
        let x = e.caret().x;
        e.runter();
        assert_eq!(e.caret().line, 1);
        e.runter();
        assert_eq!(e.caret().line, 2);
        assert!((e.caret().x - x).abs() < 1.0, "zurück in derselben Spalte");
        assert_eq!(e.cursor, 8 + 4);
        e.hoch();
        e.hoch();
        assert_eq!(e.cursor, 4);
        e.hoch();
        assert_eq!(e.cursor, 0, "über der ersten Zeile → Anfang");
    }

    #[test]
    fn pos1_und_ende_in_umbrochener_zeile() {
        let t = "Der Hund heißt Bello und spielt gern im Garten mit dem Ball";
        let mut e = ed(t);
        assert!(e.caret().line > 0, "Text muss umbrechen");
        e.zeilenrand(false);
        assert!(e.cursor > 0);
        assert_eq!(e.lay.carets[e.cursor - 1].line + 1, e.caret().line);
        e.zeilenrand(true);
        assert_eq!(e.cursor, t.chars().count());
    }

    #[test]
    fn neu_behaelt_papier_und_groesse() {
        let mut e = ed("abc");
        e.setze_papier(Rgb(1, 2, 3));
        e.setze_groesse(36.0);
        let g = e.generation;
        e.neu();
        assert_eq!(text(&e), "");
        assert_eq!((e.doc.paper, e.doc.size_pt, e.cursor), (Rgb(1, 2, 3), 36.0, 0));
        assert_eq!(e.generation, g + 1);
        pruefe_invarianten(&e);
    }

    #[test]
    fn cursor_bewegen_rendert_nicht_neu() {
        let mut e = ed("ab\ncd");
        let g = e.generation;
        e.links();
        e.hoch();
        e.zeilenrand(true);
        assert_eq!(e.generation, g);
        assert!(e.setze_ausrichtung(Align::Left), "gleiche Ausrichtung ist kein Fehler");
        assert_eq!(e.generation, g);
    }
}
