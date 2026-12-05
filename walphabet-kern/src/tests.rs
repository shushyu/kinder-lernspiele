//! Ganze Spielverläufe mit festem Zufall: jeder Lauf geht gleich aus.

use super::*;

const DT: f32 = 1.0 / 60.0;

fn spiel() -> Spiel {
    Spiel::neu(0, "", Zufall::mit_startwert(12345))
}

/// Bis `sek` Sekunden laufen lassen; `fangen` entscheidet je Bild, welche Blasen gefangen werden.
fn laufen(s: &mut Spiel, sek: f32, mut fangen: impl FnMut(&Blase, f32) -> bool) -> Vec<Ereignis> {
    let mut alle = Vec::new();
    let ende = s.gt + sek;
    while s.gt < ende {
        alle.extend(s.schritt(DT));
        let gt = s.gt;
        let ziele: Vec<char> = s.fallend.iter().filter(|b| fangen(b, gt)).map(|b| b.ch).collect();
        for c in ziele {
            alle.extend(s.taste(c));
        }
    }
    alle
}

fn blase(ch: char, t0: f32, farbe: Farbe) -> Blase {
    Blase { ch, x: 0.5, t0, dur: 10.0, farbe, phase: 0.0 }
}

fn eintrag(ch: char) -> Eintrag {
    Eintrag { ch, farbe: Farbe::Blase(0), zeit: 0.0 }
}

#[test]
fn ohne_tasten_frisst_der_wal_bis_er_satt_ist() {
    let mut s = spiel();
    let ev = laufen(&mut s, 600.0, |_, _| false);
    let gefressen = ev.iter().filter(|e| matches!(e, Ereignis::Gefressen(_))).count();
    assert_eq!(gefressen, BAUCH);
    assert_eq!(s.bauch.len(), BAUCH);
    assert!(s.gefangen.is_empty());
    let satt = ev.iter().position(|e| matches!(e, Ereignis::Satt { .. })).expect("nie satt");
    let ende = ev.iter().position(|e| *e == Ereignis::Ende).expect("nie zu Ende");
    assert!(satt < ende);
    assert_eq!(ev.iter().filter(|e| **e == Ereignis::Ende).count(), 1, "Ende nur einmal");
    // nach dem Sattwerden kommt nichts Neues mehr
    assert!(!ev[satt..].iter().any(|e| matches!(e, Ereignis::Pling | Ereignis::Gefressen(_))));
    assert!(s.fallend.is_empty());
}

#[test]
fn erster_buchstabe_kommt_nach_kurzer_pause() {
    let mut s = spiel();
    laufen(&mut s, 1.4, |_, _| false);
    assert!(s.fallend.is_empty());
    laufen(&mut s, 0.2, |_, _| false);
    assert_eq!(s.fallend.len(), 1);
}

#[test]
fn falsche_taste_aendert_nichts() {
    let mut s = spiel();
    laufen(&mut s, 2.0, |_, _| false);
    let da = s.fallend[0].ch;
    let falsch = if da == 'A' { 'B' } else { 'A' };
    let (n, schwung) = (s.fallend.len(), s.schwung);
    for c in [falsch, '1', ' ', 'ä', '!'] {
        assert!(s.taste(c).is_empty(), "{c:?}");
    }
    assert_eq!((s.fallend.len(), s.schwung), (n, schwung));
    assert!(s.gefangen.is_empty());
}

#[test]
fn richtige_taste_faengt_den_tiefsten_auch_klein() {
    let mut s = spiel();
    s.gt = 5.0;
    s.fallend = vec![blase('M', 4.0, Farbe::Blase(0)), blase('M', 1.0, Farbe::Blase(1))];
    let ev = s.taste('m');
    assert!(matches!(&ev[0], Ereignis::Gefangen { blase, platz: 0, serie: 0 } if blase.t0 == 1.0));
    assert_eq!(s.fallend.len(), 1);
    assert_eq!(s.fallend[0].t0, 4.0);
    assert_eq!(s.schwung, SCHWUNG_FANG);
}

#[test]
fn zehn_faenge_ergeben_neue_stufe_mit_schauer() {
    let mut s = spiel();
    let mut ev = Vec::new();
    while s.gefangen.len() < STUFE {
        ev.extend(laufen(&mut s, DT, |b, gt| b.tiefe(gt) > 0.3));
    }
    assert_eq!(s.stufe(), 2);
    assert_eq!(ev.iter().filter(|e| **e == Ereignis::Stufe(2)).count(), 1);
    assert!(s.schauer > 0 || s.fallend.len() > 1, "Schauer sollte begonnen haben");
}

#[test]
fn serie_zaehlt_hoch_und_frisst_der_wal_von_vorn() {
    let mut s = spiel();
    s.gt = 5.0;
    s.fallend = vec![blase('A', 4.0, Farbe::Blase(0)), blase('B', 4.0, Farbe::Blase(1))];
    s.taste('A');
    let ev = s.taste('B');
    assert!(matches!(ev[0], Ereignis::Gefangen { serie: 1, platz: 1, .. }));
    s.fallend = vec![blase('C', -10.0, Farbe::Blase(2))]; // schon unten
    s.schritt(0.0);
    s.fallend = vec![blase('D', 4.0, Farbe::Blase(3))];
    assert!(matches!(s.taste('D')[0], Ereignis::Gefangen { serie: 0, .. }));
}

#[test]
fn goldblase_macht_zwei_plaetze_frei() {
    let mut s = spiel();
    s.gt = 5.0;
    s.bauch = vec![eintrag('X'), eintrag('Y'), eintrag('Z')];
    s.fallend = vec![blase('G', 4.0, Farbe::Gold)];
    let ev = s.taste('G');
    assert!(matches!(ev[0], Ereignis::Gefangen { .. }));
    assert_eq!(ev[1], Ereignis::Gold);
    assert_eq!(s.bauch.len(), 3 - GOLD_LEERT);
    assert_eq!(s.bauch[0].ch, 'Z', "die ältesten kommen zuerst raus");
}

#[test]
fn goldblase_nur_wenn_etwas_im_bauch_ist() {
    let mut s = spiel();
    // alles fangen → Bauch bleibt leer → nie Gold
    let ev = laufen(&mut s, 120.0, |b, gt| b.tiefe(gt) > 0.2);
    assert!(s.bauch.is_empty());
    assert!(!ev.contains(&Ereignis::Gold));
}

#[test]
fn rekord_wird_genau_einmal_gemeldet() {
    let mut s = Spiel::neu(2, "", Zufall::mit_startwert(5));
    let mut rekord_bei = Vec::new();
    while s.gefangen.len() < 6 {
        for e in laufen(&mut s, DT, |b, gt| b.tiefe(gt) > 0.3) {
            if e == Ereignis::Rekord {
                rekord_bei.push(s.gefangen.len());
            }
        }
    }
    assert_eq!(rekord_bei.len(), 1);
}

#[test]
fn kein_rekord_beim_ersten_spiel() {
    let mut s = spiel();
    let ev = laufen(&mut s, 60.0, |b, gt| b.tiefe(gt) > 0.3);
    assert!(s.gefangen.len() > 3);
    assert!(!ev.contains(&Ereignis::Rekord));
}

#[test]
fn nie_zwei_gleiche_buchstaben_und_nie_zu_viele_in_der_luft() {
    let mut s = spiel();
    let mut ende = s.gt + 400.0;
    while s.gt < ende && !s.ist_satt() {
        // spät fangen, damit viele gleichzeitig fallen
        laufen(&mut s, DT, |b, gt| b.tiefe(gt) > 0.85);
        let mut cs: Vec<char> = s.fallend.iter().map(|b| b.ch).collect();
        assert!(cs.len() <= MAX_LUFT);
        cs.sort();
        cs.dedup();
        assert_eq!(cs.len(), s.fallend.len(), "doppelter Buchstabe in der Luft");
        ende = ende.min(400.0);
    }
    assert!(s.gefangen.len() > 50, "Test sollte lange laufen ({} gefangen)", s.gefangen.len());
}

#[test]
fn tempo_steigt_und_hat_grenzen() {
    let mut s = spiel();
    let mut alt = (s.fallzeit(), s.max_gleichzeitig());
    assert_eq!(alt, (FALL_START, 1));
    for schwung in [10.0, 50.0, 100.0, 500.0, 5000.0] {
        s.schwung = schwung;
        let neu = (s.fallzeit(), s.max_gleichzeitig());
        assert!(neu.0 <= alt.0 && neu.1 >= alt.1, "bei schwung {schwung}");
        alt = neu;
    }
    assert_eq!(s.fallzeit(), FALL_MIN);
    assert_eq!(s.max_gleichzeitig(), MAX_LUFT);
    s.fallend = vec![blase('A', 0.0, Farbe::Blase(0))];
    assert_eq!(s.abstand(), ABSTAND_MIN);
}

#[test]
fn fressen_bremst_aber_nicht_unter_den_boden() {
    let mut s = spiel();
    s.gt = 10.0;
    s.schwung = 100.0;
    s.fallend = vec![blase('A', -10.0, Farbe::Blase(0))];
    s.erschienen = 1;
    s.letzter_neuer = 10.0; // keinen neuen Buchstaben in diesem Schritt
    s.schritt(0.0);
    assert_eq!(s.schwung, 100.0 - SCHWUNG_PAUSE);

    s.gt = 100.0;
    s.schwung = 2.0;
    s.letzter_neuer = 100.0;
    s.fallend = vec![blase('B', -10.0, Farbe::Blase(0))];
    s.schritt(0.0);
    assert_eq!(s.schwung, 100.0 * SCHWUNG_BODEN);
}

#[test]
fn gefressene_buchstaben_kommen_oefter() {
    let haeufigkeit = |vorher: &str| {
        let mut s = Spiel::neu(0, vorher, Zufall::mit_startwert(99));
        let mut q = 0;
        for _ in 0..20_000 {
            s.fallend.clear();
            s.letzter = ' ';
            let mut ev = Vec::new();
            s.neuer_buchstabe(&mut ev);
            q += (s.fallend[0].ch == 'Q') as usize;
        }
        q as f32 / 20_000.0
    };
    let normal = haeufigkeit("");
    let oefter = haeufigkeit("Q");
    assert!((normal - 1.0 / 26.0).abs() < 0.01, "normal {normal}");
    assert!((oefter - 2.0 / 27.0).abs() < 0.01, "öfter {oefter}");
}

#[test]
fn gleicher_startwert_gleicher_verlauf() {
    let verlauf = || {
        let mut s = spiel();
        laufen(&mut s, 300.0, |b, gt| b.tiefe(gt) > 0.5 && !"QXY".contains(b.ch))
    };
    let (a, b) = (verlauf(), verlauf());
    assert!(a.len() > 50);
    assert_eq!(a, b);
}

#[test]
fn ergebnis_daten() {
    let mut s = spiel();
    assert!(s.leer());
    s.gefressen = vec![eintrag('Q'), eintrag('X')];
    assert!(!s.leer());
    assert_eq!(s.gefressene_buchstaben(), "QX");
}
