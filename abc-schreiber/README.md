# ABC-Schreiber

Buchstaben lernen für Kinder von 4–6: rechts ein Bild mit Wort, links ein Blatt. Das Kind tippt das Wort nach.

## So geht's
- Richtige Taste → Buchstabe färbt sich, erscheint auf dem Blatt, leiser Ton (Tonleiter steigt mit)
- Falsche Taste → es passiert nichts
- Wort fertig → Klang, Konfetti, nächstes Bild
- 5 Bilder je Buchstabe, kurz → lang. Danach Stern in der ABC-Leiste, weiter zum nächsten Buchstaben
- ABC-Leiste unten: Buchstaben frei wählen
- **ABC / Abc**: Großbuchstaben (wie auf den Tasten) oder normale Schreibweise. Groß/klein tippen ist egal
- **Ton**: Klänge an/aus
- **Von vorn**: zweimal klicken → Fortschritt, Sterne und Blatt zurücksetzen, Start bei A
- **Speichern** (Strg+S): Blatt als PNG, 300 dpi → `~/Bilder/ABC-Schreiber/`. Volles Blatt wird automatisch gespeichert
- Fortschritt bleibt erhalten: `~/.local/share/abc-schreiber/fortschritt.txt`

## Didaktik
- Großbuchstaben als Standard: sehen aus wie die Tastenbeschriftung → direkte Zuordnung
- Anlaut-Prinzip: Bild + Wort + Anlaut-Buchstabe in der Ecke
- Wörter mit klarem Anlaut, z. B. bei S keine Sch-/Sp-/St-Wörter
- Kurz → lang: je Buchstabe steigt die Wortlänge
- Fehlerfreies Lernen: keine Fehlermeldungen, kein Zeitdruck, keine Punkte
- Gestufte Hilfe: nächster Buchstabe unterstrichen, darunter die passende Taste; nach 4 s ohne Fortschritt hüpft der Hinweis sanft
- Sofortiges, freundliches Feedback; Fortschritt sichtbar (5 Punkte, Sterne)
- Schrift Andika: für Leseanfänger entworfen (eindeutige Buchstabenformen)

## Bilder
- 126 Bilder: Fluent Emoji (Flat) von Microsoft, MIT-Lizenz → `assets/LICENSE-fluentui-emoji.txt`
- 4 eigene SVGs: Iglu, Joghurt, Quelle, Xylophon
- Wortliste: `assets/woerter.tsv` (Buchstabe, Wort, Bildquelle). Neue Liste → `src/woerter.rs` anpassen

## Bauen
```bash
cargo build --release
```
Für ältere Ubuntu-Versionen (glibc 2.31): `cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31`
