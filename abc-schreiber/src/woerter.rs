// Generiert aus woerter.tsv – Bilder: Fluent Emoji Flat (MIT) bzw. eigene SVGs.
use crate::Wort;
use crate::lernstand::WOERTER;

pub static ABC: [(char, [Wort; WOERTER]); 26] = [
    ('A', [
        Wort { text: "AFFE", svg: include_bytes!("../assets/bilder/affe.svg") },
        Wort { text: "AUTO", svg: include_bytes!("../assets/bilder/auto.svg") },
        Wort { text: "APFEL", svg: include_bytes!("../assets/bilder/apfel.svg") },
        Wort { text: "ANANAS", svg: include_bytes!("../assets/bilder/ananas.svg") },
        Wort { text: "AVOCADO", svg: include_bytes!("../assets/bilder/avocado.svg") },
    ]),
    ('B', [
        Wort { text: "BUS", svg: include_bytes!("../assets/bilder/bus.svg") },
        Wort { text: "BAUM", svg: include_bytes!("../assets/bilder/baum.svg") },
        Wort { text: "BIENE", svg: include_bytes!("../assets/bilder/biene.svg") },
        Wort { text: "BANANE", svg: include_bytes!("../assets/bilder/banane.svg") },
        Wort { text: "BROKKOLI", svg: include_bytes!("../assets/bilder/brokkoli.svg") },
    ]),
    ('C', [
        Wort { text: "CD", svg: include_bytes!("../assets/bilder/cd.svg") },
        Wort { text: "CLOWN", svg: include_bytes!("../assets/bilder/clown.svg") },
        Wort { text: "COWBOY", svg: include_bytes!("../assets/bilder/cowboy.svg") },
        Wort { text: "CUPCAKE", svg: include_bytes!("../assets/bilder/cupcake.svg") },
        Wort { text: "COMPUTER", svg: include_bytes!("../assets/bilder/computer.svg") },
    ]),
    ('D', [
        Wort { text: "DINO", svg: include_bytes!("../assets/bilder/dino.svg") },
        Wort { text: "DONUT", svg: include_bytes!("../assets/bilder/donut.svg") },
        Wort { text: "DELFIN", svg: include_bytes!("../assets/bilder/delfin.svg") },
        Wort { text: "DUSCHE", svg: include_bytes!("../assets/bilder/dusche.svg") },
        Wort { text: "DRACHEN", svg: include_bytes!("../assets/bilder/drachen.svg") },
    ]),
    ('E', [
        Wort { text: "ERDE", svg: include_bytes!("../assets/bilder/erde.svg") },
        Wort { text: "ENTE", svg: include_bytes!("../assets/bilder/ente.svg") },
        Wort { text: "ENGEL", svg: include_bytes!("../assets/bilder/engel.svg") },
        Wort { text: "ELEFANT", svg: include_bytes!("../assets/bilder/elefant.svg") },
        Wort { text: "ERDBEERE", svg: include_bytes!("../assets/bilder/erdbeere.svg") },
    ]),
    ('F', [
        Wort { text: "FEE", svg: include_bytes!("../assets/bilder/fee.svg") },
        Wort { text: "FISCH", svg: include_bytes!("../assets/bilder/fisch.svg") },
        Wort { text: "FROSCH", svg: include_bytes!("../assets/bilder/frosch.svg") },
        Wort { text: "FAHRRAD", svg: include_bytes!("../assets/bilder/fahrrad.svg") },
        Wort { text: "FLUGZEUG", svg: include_bytes!("../assets/bilder/flugzeug.svg") },
    ]),
    ('G', [
        Wort { text: "GANS", svg: include_bytes!("../assets/bilder/gans.svg") },
        Wort { text: "GURKE", svg: include_bytes!("../assets/bilder/gurke.svg") },
        Wort { text: "GIRAFFE", svg: include_bytes!("../assets/bilder/giraffe.svg") },
        Wort { text: "GITARRE", svg: include_bytes!("../assets/bilder/gitarre.svg") },
        Wort { text: "GESCHENK", svg: include_bytes!("../assets/bilder/geschenk.svg") },
    ]),
    ('H', [
        Wort { text: "HUND", svg: include_bytes!("../assets/bilder/hund.svg") },
        Wort { text: "HAUS", svg: include_bytes!("../assets/bilder/haus.svg") },
        Wort { text: "HONIG", svg: include_bytes!("../assets/bilder/honig.svg") },
        Wort { text: "HAMMER", svg: include_bytes!("../assets/bilder/hammer.svg") },
        Wort { text: "HAMBURGER", svg: include_bytes!("../assets/bilder/hamburger.svg") },
    ]),
    ('I', [
        Wort { text: "ICE", svg: include_bytes!("../assets/bilder/ice.svg") },
        Wort { text: "IGEL", svg: include_bytes!("../assets/bilder/igel.svg") },
        Wort { text: "IGLU", svg: include_bytes!("../assets/bilder/iglu.svg") },
        Wort { text: "INSEL", svg: include_bytes!("../assets/bilder/insel.svg") },
        Wort { text: "INSEKT", svg: include_bytes!("../assets/bilder/insekt.svg") },
    ]),
    ('J', [
        Wort { text: "JOJO", svg: include_bytes!("../assets/bilder/jojo.svg") },
        Wort { text: "JACKE", svg: include_bytes!("../assets/bilder/jacke.svg") },
        Wort { text: "JUNGE", svg: include_bytes!("../assets/bilder/junge.svg") },
        Wort { text: "JAGUAR", svg: include_bytes!("../assets/bilder/jaguar.svg") },
        Wort { text: "JOGHURT", svg: include_bytes!("../assets/bilder/joghurt.svg") },
    ]),
    ('K', [
        Wort { text: "KUH", svg: include_bytes!("../assets/bilder/kuh.svg") },
        Wort { text: "KIWI", svg: include_bytes!("../assets/bilder/kiwi.svg") },
        Wort { text: "KATZE", svg: include_bytes!("../assets/bilder/katze.svg") },
        Wort { text: "KUCHEN", svg: include_bytes!("../assets/bilder/kuchen.svg") },
        Wort { text: "KROKODIL", svg: include_bytes!("../assets/bilder/krokodil.svg") },
    ]),
    ('L', [
        Wort { text: "LAMA", svg: include_bytes!("../assets/bilder/lama.svg") },
        Wort { text: "LÖWE", svg: include_bytes!("../assets/bilder/loewe.svg") },
        Wort { text: "LOLLI", svg: include_bytes!("../assets/bilder/lolli.svg") },
        Wort { text: "LEITER", svg: include_bytes!("../assets/bilder/leiter.svg") },
        Wort { text: "LUFTBALLON", svg: include_bytes!("../assets/bilder/luftballon.svg") },
    ]),
    ('M', [
        Wort { text: "MAUS", svg: include_bytes!("../assets/bilder/maus.svg") },
        Wort { text: "MANGO", svg: include_bytes!("../assets/bilder/mango.svg") },
        Wort { text: "MELONE", svg: include_bytes!("../assets/bilder/melone.svg") },
        Wort { text: "MUSCHEL", svg: include_bytes!("../assets/bilder/muschel.svg") },
        Wort { text: "MOTORRAD", svg: include_bytes!("../assets/bilder/motorrad.svg") },
    ]),
    ('N', [
        Wort { text: "NASE", svg: include_bytes!("../assets/bilder/nase.svg") },
        Wort { text: "NEST", svg: include_bytes!("../assets/bilder/nest.svg") },
        Wort { text: "NADEL", svg: include_bytes!("../assets/bilder/nadel.svg") },
        Wort { text: "NUDELN", svg: include_bytes!("../assets/bilder/nudeln.svg") },
        Wort { text: "NILPFERD", svg: include_bytes!("../assets/bilder/nilpferd.svg") },
    ]),
    ('O', [
        Wort { text: "OMA", svg: include_bytes!("../assets/bilder/oma.svg") },
        Wort { text: "OHR", svg: include_bytes!("../assets/bilder/ohr.svg") },
        Wort { text: "OLIVE", svg: include_bytes!("../assets/bilder/olive.svg") },
        Wort { text: "ORANGE", svg: include_bytes!("../assets/bilder/orange.svg") },
        Wort { text: "OKTOPUS", svg: include_bytes!("../assets/bilder/oktopus.svg") },
    ]),
    ('P', [
        Wort { text: "PILZ", svg: include_bytes!("../assets/bilder/pilz.svg") },
        Wort { text: "PANDA", svg: include_bytes!("../assets/bilder/panda.svg") },
        Wort { text: "PIZZA", svg: include_bytes!("../assets/bilder/pizza.svg") },
        Wort { text: "PINGUIN", svg: include_bytes!("../assets/bilder/pinguin.svg") },
        Wort { text: "PAPAGEI", svg: include_bytes!("../assets/bilder/papagei.svg") },
    ]),
    ('Q', [
        Wort { text: "QUIZ", svg: include_bytes!("../assets/bilder/quiz.svg") },
        Wort { text: "QUARK", svg: include_bytes!("../assets/bilder/quark.svg") },
        Wort { text: "QUALLE", svg: include_bytes!("../assets/bilder/qualle.svg") },
        Wort { text: "QUELLE", svg: include_bytes!("../assets/bilder/quelle.svg") },
        Wort { text: "QUADRAT", svg: include_bytes!("../assets/bilder/quadrat.svg") },
    ]),
    ('R', [
        Wort { text: "ROSE", svg: include_bytes!("../assets/bilder/rose.svg") },
        Wort { text: "RAUPE", svg: include_bytes!("../assets/bilder/raupe.svg") },
        Wort { text: "RAKETE", svg: include_bytes!("../assets/bilder/rakete.svg") },
        Wort { text: "ROBOTER", svg: include_bytes!("../assets/bilder/roboter.svg") },
        Wort { text: "REGENBOGEN", svg: include_bytes!("../assets/bilder/regenbogen.svg") },
    ]),
    ('S', [
        Wort { text: "SAFT", svg: include_bytes!("../assets/bilder/saft.svg") },
        Wort { text: "SONNE", svg: include_bytes!("../assets/bilder/sonne.svg") },
        Wort { text: "SOCKE", svg: include_bytes!("../assets/bilder/socke.svg") },
        Wort { text: "SEEHUND", svg: include_bytes!("../assets/bilder/seehund.svg") },
        Wort { text: "SONNENBLUME", svg: include_bytes!("../assets/bilder/sonnenblume.svg") },
    ]),
    ('T', [
        Wort { text: "TEE", svg: include_bytes!("../assets/bilder/tee.svg") },
        Wort { text: "TIGER", svg: include_bytes!("../assets/bilder/tiger.svg") },
        Wort { text: "TOMATE", svg: include_bytes!("../assets/bilder/tomate.svg") },
        Wort { text: "TRAKTOR", svg: include_bytes!("../assets/bilder/traktor.svg") },
        Wort { text: "TROMPETE", svg: include_bytes!("../assets/bilder/trompete.svg") },
    ]),
    ('U', [
        Wort { text: "UHR", svg: include_bytes!("../assets/bilder/uhr.svg") },
        Wort { text: "UFO", svg: include_bytes!("../assets/bilder/ufo.svg") },
        Wort { text: "UHU", svg: include_bytes!("../assets/bilder/uhu.svg") },
        Wort { text: "UNWETTER", svg: include_bytes!("../assets/bilder/unwetter.svg") },
        Wort { text: "UNTERHOSE", svg: include_bytes!("../assets/bilder/unterhose.svg") },
    ]),
    ('V', [
        Wort { text: "VASE", svg: include_bytes!("../assets/bilder/vase.svg") },
        Wort { text: "VOGEL", svg: include_bytes!("../assets/bilder/vogel.svg") },
        Wort { text: "VULKAN", svg: include_bytes!("../assets/bilder/vulkan.svg") },
        Wort { text: "VIOLINE", svg: include_bytes!("../assets/bilder/violine.svg") },
        Wort { text: "VOLLMOND", svg: include_bytes!("../assets/bilder/vollmond.svg") },
    ]),
    ('W', [
        Wort { text: "WAL", svg: include_bytes!("../assets/bilder/wal.svg") },
        Wort { text: "WURM", svg: include_bytes!("../assets/bilder/wurm.svg") },
        Wort { text: "WOLKE", svg: include_bytes!("../assets/bilder/wolke.svg") },
        Wort { text: "WAFFEL", svg: include_bytes!("../assets/bilder/waffel.svg") },
        Wort { text: "WÜRFEL", svg: include_bytes!("../assets/bilder/wuerfel.svg") },
    ]),
    ('X', [
        Wort { text: "AXT", svg: include_bytes!("../assets/bilder/axt.svg") },
        Wort { text: "TAXI", svg: include_bytes!("../assets/bilder/taxi.svg") },
        Wort { text: "HEXE", svg: include_bytes!("../assets/bilder/hexe.svg") },
        Wort { text: "NIXE", svg: include_bytes!("../assets/bilder/nixe.svg") },
        Wort { text: "XYLOPHON", svg: include_bytes!("../assets/bilder/xylophon.svg") },
    ]),
    ('Y', [
        Wort { text: "BABY", svg: include_bytes!("../assets/bilder/baby.svg") },
        Wort { text: "PONY", svg: include_bytes!("../assets/bilder/pony.svg") },
        Wort { text: "YOGA", svg: include_bytes!("../assets/bilder/yoga.svg") },
        Wort { text: "TEDDY", svg: include_bytes!("../assets/bilder/teddy.svg") },
        Wort { text: "ZYLINDER", svg: include_bytes!("../assets/bilder/zylinder.svg") },
    ]),
    ('Z', [
        Wort { text: "ZUG", svg: include_bytes!("../assets/bilder/zug.svg") },
        Wort { text: "ZAHN", svg: include_bytes!("../assets/bilder/zahn.svg") },
        Wort { text: "ZEBRA", svg: include_bytes!("../assets/bilder/zebra.svg") },
        Wort { text: "ZITRONE", svg: include_bytes!("../assets/bilder/zitrone.svg") },
        Wort { text: "ZAUBERSTAB", svg: include_bytes!("../assets/bilder/zauberstab.svg") },
    ]),
];

/// Prüft die von Hand gepflegte Liste gegen die Regeln aus CLAUDE.md.
#[cfg(test)]
mod tests {
    use super::ABC;

    #[test]
    fn alle_buchstaben_der_reihe_nach() {
        let b: String = ABC.iter().map(|(c, _)| *c).collect();
        assert_eq!(b, "ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    }

    #[test]
    fn woerter_gross_mit_anlaut_und_kurz_vor_lang() {
        for (c, ws) in ABC.iter() {
            for w in ws {
                assert_eq!(w.text, w.text.to_uppercase(), "{} nicht GROSS", w.text);
                // X und Y dürfen den Buchstaben irgendwo im Wort haben (AXT, BABY)
                if matches!(c, 'X' | 'Y') {
                    assert!(w.text.contains(*c), "{} ohne {c}", w.text);
                } else {
                    assert!(w.text.starts_with(*c), "{} beginnt nicht mit {c}", w.text);
                }
            }
            let laengen: Vec<usize> = ws.iter().map(|w| w.text.chars().count()).collect();
            assert!(laengen.windows(2).all(|p| p[0] <= p[1]), "{c}: nicht kurz → lang: {laengen:?}");
        }
    }

    #[test]
    fn jedes_wort_nur_einmal() {
        let mut alle: Vec<&str> = ABC.iter().flat_map(|(_, ws)| ws.iter().map(|w| w.text)).collect();
        alle.sort();
        let n = alle.len();
        alle.dedup();
        assert_eq!(alle.len(), n);
    }

    #[test]
    fn alle_bilder_lassen_sich_laden() {
        for (_, ws) in ABC.iter() {
            for w in ws {
                let baum = resvg::usvg::Tree::from_data(w.svg, &resvg::usvg::Options::default());
                assert!(baum.is_ok(), "Bild zu {} kaputt", w.text);
            }
        }
    }
}
