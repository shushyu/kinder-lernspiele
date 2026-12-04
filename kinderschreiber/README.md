# Kinderschreiber

Eine Seite (A4), große Buchstaben, bunte Stifte. Speichern → PNG 2480 × 3508 px, 300 dpi.

## Bedienung
- Tippen schreibt in der gewählten Stiftfarbe (jeder Buchstabe behält seine Farbe)
- **Stift**: Buchstabenfarbe · **Blatt**: Papierfarbe · **Größe**: 36 / 54 / 80 pt (Start: 54)
- Enter = neuer Absatz, Tab = Einzug (Raster 12,5 mm)
- Pfeiltasten, Pos1/Ende = Cursor bewegen · Rücktaste/Entf = löschen
- **Ausrichtung**: links / mittig / rechts – gilt für den Absatz, in dem der Cursor steht
- Seite voll → Blatt wackelt, weitere Eingabe wird ignoriert
- **Neu**: zweimal klicken (Schutz gegen versehentliches Löschen)
- **Speichern** oder Strg+S → `~/Bilder/Kinderschreiber/Seite_<Datum>_<Zeit>.png`

## Bauen
Siehe [Haupt-README](../README.md). Fertiges Paket: Releases.

## Technik
- GUI: eframe/egui 0.37
- Seite wird mit `ab_glyph` selbst gerastert – Bildschirm und Export nutzen denselben Code (`gemeinsam/src/seite.rs`), das Bild sieht also exakt aus wie auf dem Schirm
- PNG mit pHYs-Chunk (11811 px/m = 300 dpi)
- Schrift: Andika Bold (SIL, für Leseanfänger entworfen), eingebettet, Lizenz OFL 1.1 → `gemeinsam/assets/OFL.txt`
