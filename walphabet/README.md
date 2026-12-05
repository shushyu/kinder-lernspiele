# Walphabet

Tastatur-Spiel für Kinder von 4–6: Aus den Wolken fallen Buchstaben. Das Kind sucht die Taste und fängt den Buchstaben, bevor er ins Wasser fällt – sonst frisst ihn der Wal.

## Ablauf
1. Name eingeben (oder einen bekannten Namen anklicken) → „Los geht's!“ / Enter
2. Buchstaben fallen in Blasen herunter. Richtige Taste → Glitzern, Glockenton, Buchstabe fliegt nach rechts (Gefangen)
3. Erreicht ein Buchstabe das Wasser, frisst ihn der Wal → links (Wal hat gegessen)
4. Falsche Taste → nichts passiert
5. Das Spiel läuft endlos weiter. In den Wal passen 10 Buchstaben (leere Felder links) – ist er satt, schläft er ein: Ergebnis, Rekord, Buchstaben zum Üben. Ergebnis wird gespeichert, auch bei „Beenden“ oder Fenster schließen

## Immer schneller, immer mehr
- Anfang: ein einzelner Buchstabe, 12 s bis zum Wasser. Danach steigen Falltempo und Buchstabenzahl mit der Zeit und mit jedem Fang, fast ohne Obergrenze (bis 16 gleichzeitig)
- Alles gefangen? Der nächste Buchstabe kommt sofort
- Frisst der Wal, lässt das Tempo kurz nach. Auf Dauer wird es trotzdem schneller
- Alle 10 gefangenen Buchstaben: neue **Stufe** mit neuem Himmel und **Regenschauer** (viele Buchstaben auf einmal, von Stufe zu Stufe mehr)
- **Goldblase** (mit Sternchen): gefangen → der Wal hat wieder Platz für 2 Buchstaben
- Der Wal wird runder, je voller sein Bauch ist
- Gefressene Buchstaben kommen öfter wieder, auch in der nächsten Runde
- Einstellbar oben in [`walphabet-kern/src/lib.rs`](../walphabet-kern/src/lib.rs): `BAUCH`, `STUFE`, `FALL_*`, `ABSTAND_*`, `SCHWUNG_*`, `GOLD_*`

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
