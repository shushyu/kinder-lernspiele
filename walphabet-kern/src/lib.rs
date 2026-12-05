//! Spiellogik von Walphabet – ohne Oberfläche, ohne Ton, ohne Bildschirmkoordinaten.
//!
//! Die Darstellung ruft je Bild [`Spiel::schritt`] und je Taste [`Spiel::taste`] auf und
//! reagiert auf die zurückgegebenen [`Ereignis`]se (Klang, Funken, Meldungen, Flug-Animationen).
//! Positionen sind relativ: `x` von 0 bis 1 über die Spielfläche, [`Blase::tiefe`] von 0 (Wolke)
//! bis 1 (Wasser). Die Zeit ist Spielzeit in Sekunden; bei Pause wird einfach nicht `schritt` gerufen.

use gemeinsam::zufall::Zufall;

// ---------- Einstellungen ----------

// Endlos: Das Spiel wird von `schwung` gesteuert. Er wächst mit der Zeit und mit jedem Fang,
// frisst der Wal, gibt es eine kleine Verschnaufpause. Nach oben gibt es kaum eine Grenze.

/// So viele Buchstaben passen in den Wal – dann ist er satt und schläft ein (Rundenende).
pub const BAUCH: usize = 10;
/// Gefangene Buchstaben je Stufe. Jede neue Stufe: neuer Himmel + Regenschauer.
pub const STUFE: usize = 10;

/// Fallzeit zu Beginn (Sekunden), halbiert sich bei schwung = FALL_HALB
pub const FALL_START: f32 = 12.0;
pub const FALL_HALB: f32 = 90.0;
pub const FALL_MIN: f32 = 1.6;
/// Abstand zwischen zwei Buchstaben zu Beginn (Sekunden), halbiert sich bei schwung = ABSTAND_HALB
pub const ABSTAND_START: f32 = 4.5;
pub const ABSTAND_HALB: f32 = 30.0;
pub const ABSTAND_MIN: f32 = 0.14;
/// Höchstens so viele Buchstaben gleichzeitig in der Luft (muss deutlich unter 26 bleiben)
pub const MAX_LUFT: usize = 16;

pub const SCHWUNG_ZEIT: f32 = 0.3; // je Sekunde
pub const SCHWUNG_FANG: f32 = 0.5; // je gefangenem Buchstaben
pub const SCHWUNG_PAUSE: f32 = 7.0; // Abzug, wenn der Wal frisst
/// Mindest-Schwung je Spielsekunde: auch mit Verschnaufpausen wird es immer schneller
pub const SCHWUNG_BODEN: f32 = 0.12;

/// Goldblase: Wahrscheinlichkeit je Buchstabe (nur wenn der Wal etwas im Bauch hat) und Wirkung
pub const GOLD_CHANCE: f32 = 0.08;
pub const GOLD_LEERT: usize = 2;

/// Wartezeit vor dem allerersten Buchstaben
const ERSTER_NACH: f32 = 1.5;
/// Satt: so lange nach dem letzten Bissen schläft der Wal, bevor die Runde endet
const SATT_NACH: f32 = 0.6;
const SCHLAF: f32 = 3.0;

// ---------- Daten ----------

/// Farbe einer Blase. Die Palette kennt nur die Darstellung: `Blase(i)` = i-te Farbe reihum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Farbe {
    Blase(usize),
    Gold,
}

/// Ein fallender Buchstabe.
#[derive(Clone, Debug, PartialEq)]
pub struct Blase {
    pub ch: char,
    /// 0..1 der Spielfläche
    pub x: f32,
    /// Spielzeit beim Erscheinen
    pub t0: f32,
    /// Fallzeit bis zum Wasser
    pub dur: f32,
    pub farbe: Farbe,
    /// Für das sanfte Hin-und-her-Schaukeln der Darstellung
    pub phase: f32,
}

impl Blase {
    /// 0 = gerade erschienen, 1 = am Wasser.
    pub fn tiefe(&self, gt: f32) -> f32 {
        (gt - self.t0) / self.dur
    }

    pub fn gold(&self) -> bool {
        self.farbe == Farbe::Gold
    }
}

/// Ein gefangener oder gefressener Buchstabe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eintrag {
    pub ch: char,
    pub farbe: Farbe,
    /// Spielzeit, zu der es passiert ist
    pub zeit: f32,
}

/// Was in einem Schritt oder bei einer Taste passiert ist – die Darstellung reagiert darauf.
#[derive(Clone, Debug, PartialEq)]
pub enum Ereignis {
    /// Ein neuer Buchstabe kommt aus der Wolke (nur gemeldet, wenn der letzte länger als 1 s her ist –
    /// bei dichtem Regen kein Dauer-Pling).
    Pling,
    /// Richtige Taste. `platz` = Platz in der Reihe der laufenden Stufe, `serie` = Fänge in Folge davor.
    Gefangen { blase: Blase, platz: usize, serie: usize },
    /// Goldblase gefangen: der Wal hat wieder Platz.
    Gold,
    /// Neue Stufe erreicht (Zahl ab 2).
    Stufe(usize),
    /// Bisherigen Rekord gerade übertroffen.
    Rekord,
    /// Buchstabe hat das Wasser erreicht, der Wal frisst ihn.
    Gefressen(Blase),
    /// Bauch voll: die übrigen Blasen zerplatzen, der Wal schläft ein.
    Satt { geplatzt: Vec<Blase> },
    /// Der Wal hat ausgeschlafen – Runde vorbei.
    Ende,
}

/// Eine Runde.
pub struct Spiel {
    /// Spielzeit
    pub gt: f32,
    pub fallend: Vec<Blase>,
    pub gefangen: Vec<Eintrag>,
    /// Alle, die der Wal je gefressen hat (für die Ergebnisse)
    pub gefressen: Vec<Eintrag>,
    /// Was gerade im Bauch ist (Goldblasen leeren ihn)
    pub bauch: Vec<Eintrag>,
    pub schwung: f32,
    /// So viele Buchstaben fallen noch aus dem Regenschauer
    pub schauer: usize,
    /// Bisheriger Rekord dieses Kindes (0 = keiner)
    pub rekord: usize,
    satt_ab: Option<f32>,
    vorbei: bool,
    /// Gefressene der letzten Runde kommen öfter
    vorher_gefressen: String,
    gefressen_zahl: [u8; 26],
    letzter: char,
    serie: usize,
    farbe_i: usize,
    erschienen: usize,
    letzter_neuer: f32,
    zufall: Zufall,
}

impl Spiel {
    pub fn neu(rekord: usize, vorher_gefressen: &str, zufall: Zufall) -> Self {
        Self {
            gt: 0.0,
            fallend: Vec::new(),
            gefangen: Vec::new(),
            gefressen: Vec::new(),
            bauch: Vec::new(),
            schwung: 0.0,
            schauer: 0,
            rekord,
            satt_ab: None,
            vorbei: false,
            vorher_gefressen: vorher_gefressen.to_owned(),
            gefressen_zahl: [0; 26],
            letzter: ' ',
            serie: 0,
            farbe_i: 0,
            erschienen: 0,
            letzter_neuer: -10.0,
            zufall,
        }
    }

    /// Aktuelle Stufe, ab 1.
    pub fn stufe(&self) -> usize {
        self.gefangen.len() / STUFE + 1
    }

    pub fn ist_satt(&self) -> bool {
        self.satt_ab.is_some()
    }

    /// Noch gar nichts passiert (weder gefangen noch gefressen).
    pub fn leer(&self) -> bool {
        self.gefangen.is_empty() && self.gefressen.is_empty()
    }

    /// Die gefressenen Buchstaben in Reihenfolge, wie sie in `ergebnisse.csv` stehen.
    pub fn gefressene_buchstaben(&self) -> String {
        self.gefressen.iter().map(|e| e.ch).collect()
    }

    pub fn fallzeit(&self) -> f32 {
        (FALL_START / (1.0 + self.schwung / FALL_HALB)).max(FALL_MIN)
    }

    pub fn abstand(&self) -> f32 {
        if self.schauer > 0 {
            return 0.45;
        }
        let a = (ABSTAND_START / (1.0 + self.schwung / ABSTAND_HALB)).max(ABSTAND_MIN);
        // leerer Himmel: gleich weiter, damit keine Langeweile aufkommt
        if self.fallend.is_empty() { a.min(0.5) } else { a }
    }

    /// So viele Buchstaben dürfen gleichzeitig fallen: erst 1, bald 2, dann immer mehr.
    pub fn max_gleichzeitig(&self) -> usize {
        if self.schauer > 0 {
            return MAX_LUFT;
        }
        (1 + ((self.schwung + 8.0) / 14.0) as usize).min(MAX_LUFT)
    }

    /// Spielzeit um `dt` weiter: neue Buchstaben, Wal frisst, satt, Ende.
    pub fn schritt(&mut self, dt: f32) -> Vec<Ereignis> {
        let mut ev = Vec::new();
        self.gt += dt;
        let gt = self.gt;

        // neue Buchstaben
        if !self.ist_satt() {
            self.schwung += dt * SCHWUNG_ZEIT;
            let erster = if self.erschienen == 0 { ERSTER_NACH } else { 0.0 };
            if self.fallend.len() < self.max_gleichzeitig() && gt - self.letzter_neuer > self.abstand() && gt > erster {
                self.neuer_buchstabe(&mut ev);
            }
        }

        // Buchstabe erreicht das Wasser → Wal frisst
        let mut i = 0;
        while i < self.fallend.len() && self.bauch.len() < BAUCH {
            if self.fallend[i].tiefe(gt) >= 1.0 {
                let b = self.fallend.remove(i);
                let e = Eintrag { ch: b.ch, farbe: b.farbe, zeit: gt };
                self.gefressen.push(e);
                self.bauch.push(e);
                let k = (b.ch as u8 - b'A') as usize;
                self.gefressen_zahl[k] = self.gefressen_zahl[k].saturating_add(1);
                self.schwung = (self.schwung - SCHWUNG_PAUSE).max(gt * SCHWUNG_BODEN);
                self.serie = 0;
                ev.push(Ereignis::Gefressen(b));
            } else {
                i += 1;
            }
        }

        // Bauch voll → die restlichen Buchstaben zerplatzen, der Wal schläft ein
        if self.bauch.len() >= BAUCH && !self.ist_satt() {
            self.satt_ab = Some(gt + SATT_NACH);
            self.schauer = 0;
            ev.push(Ereignis::Satt { geplatzt: std::mem::take(&mut self.fallend) });
        }

        // Erst schläft der Wal kurz, dann ist die Runde vorbei
        if !self.vorbei && self.satt_ab.is_some_and(|t0| gt > t0 + SCHLAF) {
            self.vorbei = true;
            ev.push(Ereignis::Ende);
        }
        ev
    }

    /// Taste gedrückt. Falsche Taste → keine Ereignisse, nichts ändert sich.
    pub fn taste(&mut self, c: char) -> Vec<Ereignis> {
        let mut ev = Vec::new();
        let c = c.to_ascii_uppercase();
        if !c.is_ascii_uppercase() {
            return ev;
        }
        let gt = self.gt;
        // der tiefste passende Buchstabe wird gefangen
        let Some(idx) = self
            .fallend
            .iter()
            .enumerate()
            .filter(|(_, b)| b.ch == c)
            .max_by(|a, b| a.1.tiefe(gt).total_cmp(&b.1.tiefe(gt)))
            .map(|(i, _)| i)
        else {
            return ev; // Falsche Taste: es passiert nichts.
        };
        let b = self.fallend.remove(idx);
        let platz = self.gefangen.len() % STUFE;
        self.gefangen.push(Eintrag { ch: b.ch, farbe: b.farbe, zeit: gt });
        let gold = b.gold();
        ev.push(Ereignis::Gefangen { blase: b, platz, serie: self.serie });
        self.serie += 1;
        self.schwung += SCHWUNG_FANG;

        if gold {
            // Goldblase: der Wal pustet Buchstaben aus, es ist wieder Platz
            let n = self.bauch.len().min(GOLD_LEERT);
            self.bauch.drain(..n);
            ev.push(Ereignis::Gold);
        }
        if self.gefangen.len().is_multiple_of(STUFE) {
            // neue Stufe: Regenschauer, von Stufe zu Stufe kräftiger
            self.schauer += (1 + self.stufe()).min(8);
            ev.push(Ereignis::Stufe(self.stufe()));
        }
        if self.rekord > 0 && self.gefangen.len() == self.rekord + 1 {
            ev.push(Ereignis::Rekord);
        }
        ev
    }

    fn neuer_buchstabe(&mut self, ev: &mut Vec<Ereignis>) {
        // Gewichtung: Buchstaben, die der Wal gefressen hat, kommen öfter wieder
        let mut w = [0f32; 26];
        for (i, c) in ('A'..='Z').enumerate() {
            let belegt = self.fallend.iter().any(|b| b.ch == c) || c == self.letzter;
            w[i] = if belegt {
                0.0
            } else {
                1.0 + 1.5 * (self.gefressen_zahl[i].min(2)) as f32
                    + if self.vorher_gefressen.contains(c) { 1.0 } else { 0.0 }
            };
        }
        let summe: f32 = w.iter().sum();
        let mut r = self.zufall.zahl() * summe;
        let mut ch = 'A';
        for (i, c) in ('A'..='Z').enumerate() {
            if r < w[i] {
                ch = c;
                break;
            }
            r -= w[i];
        }
        // x-Position: von mehreren Versuchen den mit dem größten Abstand zu den Buchstaben oben nehmen
        let (mut x, mut frei) = (0.5, -1.0);
        for _ in 0..12 {
            let vx = 0.08 + 0.84 * self.zufall.zahl();
            let d = self
                .fallend
                .iter()
                .filter(|b| b.tiefe(self.gt) < 0.45)
                .map(|b| (b.x - vx).abs())
                .fold(1.0, f32::min);
            if d > frei {
                (x, frei) = (vx, d);
            }
        }
        // leicht unterschiedlich schnell; im Schauer etwas sanfter
        let mut dur = self.fallzeit() * (0.88 + 0.24 * self.zufall.zahl());
        if self.schauer > 0 {
            dur *= 1.3;
            self.schauer -= 1;
        }
        let phase = self.zufall.zahl() * std::f32::consts::TAU;
        let gold = !self.bauch.is_empty() && !self.fallend.iter().any(Blase::gold) && self.zufall.zahl() < GOLD_CHANCE;
        let farbe = if gold { Farbe::Gold } else { Farbe::Blase(self.farbe_i) };
        self.farbe_i += 1;
        if self.gt - self.letzter_neuer > 1.0 {
            ev.push(Ereignis::Pling);
        }
        self.fallend.push(Blase { ch, x, t0: self.gt, dur, farbe, phase });
        self.erschienen += 1;
        self.letzter_neuer = self.gt;
        self.letzter = ch;
    }
}

#[cfg(test)]
mod tests;
