# Kinder-Lernspiele

Drei kleine Linux-Programme für Kinder (ca. 4–6 Jahre): schreiben, Buchstaben lernen, Tastatur entdecken.
Geschrieben in Rust (egui), schlicht, ohne Internet, ohne Werbung, ohne Konto.

| | Programm | Worum es geht |
|---|---|---|
| ✏️ | **[Kinderschreiber](kinderschreiber/)** | Freies Tippen auf einer A4-Seite: bunte Stifte, Papierfarben, Ausrichtung, Tabulator. Speichern als PNG (300 dpi). |
| 🍎 | **[ABC-Schreiber](abc-schreiber/)** | Bild ansehen, Wort nachtippen. 26 Buchstaben × 5 Bildkarten, vom kurzen zum langen Wort. |
| 🐋 | **[Walphabet](walphabet/)** | Buchstaben fallen aus den Wolken – Taste finden, bevor der Wal sie frisst. Endlos, immer schneller, immer mehr Buchstaben. Ergebnisse pro Kind. |

![Kinderschreiber](docs/kinderschreiber.png)
![ABC-Schreiber](docs/abc-schreiber.png)
![Walphabet](docs/walphabet.png)

## Installieren (Ubuntu 20.04 und neuer, 64 Bit)

Fertige Pakete: **[Releases → neueste Version](../../releases/latest)**

```bash
sudo apt install ./kinderschreiber_*_amd64.deb
sudo apt install ./abc-schreiber_*_amd64.deb
sudo apt install ./walphabet_*_amd64.deb
```

Danach im Startmenü unter „Bildung“. Entfernen: `sudo apt remove kinderschreiber abc-schreiber walphabet`

## Selbst bauen

```bash
# Rust: https://rustup.rs
cargo build --release              # alle drei
cargo run --release -p walphabet   # eins starten
```

`.deb` bauen:

```bash
scripts/build-deb.sh walphabet     # → dist/walphabet_<version>_amd64.deb
```

Mit [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) (`pip install ziglang && cargo install cargo-zigbuild`)
wird gegen glibc 2.31 gebaut, die Pakete laufen dann ab Ubuntu 20.04. Ohne zigbuild gegen die glibc des Build-Systems.

## Release veröffentlichen

```bash
git tag v1.0.0
git push origin v1.0.0
```

GitHub Actions (`.github/workflows/release.yml`) baut die drei `.deb` und hängt sie an das Release.
Versionsnummern der Pakete stehen in `*/Cargo.toml`.

## Aufbau

```
kinderschreiber/   abc-schreiber/   walphabet/
  src/             Quellcode
  assets/          Schrift, Bilder, Lizenzen
  packaging/       .desktop, Icon, Debian-control
scripts/build-deb.sh
.github/workflows/release.yml
```

## Drittinhalte

- Schrift **Andika** (SIL International) – SIL Open Font License 1.1 (`*/assets/OFL.txt`)
- ABC-Schreiber: 126 Bilder aus **Fluent Emoji** (Microsoft) – MIT (`abc-schreiber/assets/LICENSE-fluentui-emoji.txt`), 4 Bilder selbst gezeichnet
- Klänge und Grafik in Walphabet werden im Programm erzeugt
