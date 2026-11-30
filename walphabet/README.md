# Walphabet

Tastatur-Spiel für Kinder von 4–6: Aus den Wolken fallen Buchstaben. Das Kind sucht die Taste und fängt den Buchstaben, bevor er ins Wasser fällt – sonst frisst ihn der Wal.

## Ablauf
1. Name eingeben (oder einen bekannten Namen anklicken) → „Los geht's!“ / Enter
2. Buchstaben fallen in Blasen herunter. Richtige Taste → Glitzern, Glockenton, Buchstabe fliegt nach rechts (Gefangen)
3. Erreicht ein Buchstabe das Wasser, frisst ihn der Wal → links (Wal hat gegessen)
4. Falsche Taste → nichts passiert
5. Nach 20 Buchstaben: Ergebnis, Rekord, Buchstaben zum Üben. Ergebnis wird gespeichert

## Schwierigkeit
- Start sehr langsam: erster Buchstabe braucht 16 s bis zum Wasser, der letzte 6 s
- Gleichzeitig fallende Buchstaben: 1 (Buchstabe 1–5), 2 (6–12), 3 (ab 13)
- Gefressene Buchstaben kommen öfter wieder, auch in der nächsten Runde
- Einstellbar in `src/main.rs`: `TOTAL`, `FALL_START`, `FALL_END`

## Hilfen
- **Tasten-Hilfe**: Tastatur (QWERTZ) unten am Bildschirm, gesuchte Taste leuchtet in der Farbe der Blase und pulsiert schneller, je tiefer der Buchstabe ist. F und J mit Tastmarke wie auf der echten Tastatur
- Großbuchstaben wie auf den Tasten, Groß/klein tippen ist egal
- **Pause**: Knopf oder Esc. Verliert das Fenster den Fokus, pausiert das Spiel automatisch
- **Ton an/aus**

## Ergebnisse
`~/.local/share/walphabet/ergebnisse.csv` – Datum; Name; gefangen; gegessen; gegessene Buchstaben

## Bauen
```bash
cargo build --release
```
Für ältere Ubuntu-Versionen (glibc 2.31): `cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31`

Schrift: Andika (SIL, OFL 1.1). Grafik und Klänge werden im Programm erzeugt.
