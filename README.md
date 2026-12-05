# Kinder-Lernspiele

Drei kleine Programme für Kinder (ca. 4–6 Jahre): schreiben, Buchstaben lernen, Tastatur entdecken.
Für Linux, Windows und macOS. Geschrieben in Rust (egui), schlicht, ohne Internet, ohne Werbung, ohne Konto.

| | Programm | Worum es geht |
|---|---|---|
| ✏️ | **[Kinderschreiber](kinderschreiber/)** | Freies Tippen auf einer A4-Seite: bunte Stifte, Papierfarben, Ausrichtung, Tabulator. Speichern als PNG (300 dpi). |
| 🍎 | **[ABC-Schreiber](abc-schreiber/)** | Bild ansehen, Wort nachtippen. 26 Buchstaben × 5 Bildkarten, vom kurzen zum langen Wort. |
| 🐋 | **[Walphabet](walphabet/)** | Buchstaben fallen aus den Wolken – Taste finden, bevor der Wal sie frisst. Endlos, immer schneller, immer mehr Buchstaben. Ergebnisse pro Kind. |

![Kinderschreiber](docs/kinderschreiber.png)
![ABC-Schreiber](docs/abc-schreiber.png)
![Walphabet](docs/walphabet.png)

## Installieren

Fertige Pakete: **[Releases → neueste Version](../../releases/latest)**

### Linux (Ubuntu 20.04 und neuer, 64 Bit)

```bash
sudo apt install ./kinderschreiber_*_amd64.deb
sudo apt install ./abc-schreiber_*_amd64.deb
sudo apt install ./walphabet_*_amd64.deb
```

Danach im Startmenü unter „Bildung“. Entfernen: `sudo apt remove kinderschreiber abc-schreiber walphabet`

### Windows (10 und neuer, 64 Bit)

`…_windows_x64.zip` herunterladen, entpacken, `.exe` starten. Nichts zu installieren.
Das Programm ist nicht signiert. Meldet sich SmartScreen: **Weitere Informationen → Trotzdem ausführen**.

### macOS (11 und neuer, Intel und Apple Silicon)

`…_macos_universal.zip` herunterladen, entpacken, App in „Programme“ ziehen und öffnen.
Die App ist nicht von Apple signiert und muss einmal freigegeben werden:
- macOS 15 und neuer: **Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“**
- macOS 11 bis 14: **Rechtsklick auf die App → Öffnen**

### Wo liegen die Dateien?

| | Bilder | Spielstände, Ergebnisse |
|---|---|---|
| Linux | `~/Bilder/<Programm>` | `~/.local/share/<programm>` |
| Windows | `Bilder\<Programm>` | `%APPDATA%\<programm>` |
| macOS | `~/Pictures/<Programm>` | `~/Library/Application Support/<programm>` |

## Selbst bauen

```bash
# Rust 1.95 oder neuer: https://rustup.rs
cargo build --release              # alle drei
cargo run --release -p walphabet   # eins starten
```

`.deb` bauen:

```bash
scripts/build-deb.sh walphabet     # → dist/walphabet_<version>_amd64.deb
```

Mit [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) (`pip install ziglang && cargo install cargo-zigbuild`)
wird gegen glibc 2.31 gebaut, die Pakete laufen dann ab Ubuntu 20.04. Ohne zigbuild gegen die glibc des Build-Systems.

Windows und macOS werden auf dem jeweiligen System gebaut:

```bash
scripts/build-windows.sh walphabet   # Git Bash, MSVC-Toolchain, 7z
scripts/build-macos.sh walphabet     # rustup target add aarch64-apple-darwin x86_64-apple-darwin
```

## Release veröffentlichen

```bash
git tag v1.0.0
git push origin v1.0.0
```

GitHub Actions (`.github/workflows/release.yml`) baut die Pakete für Linux, Windows und macOS und hängt sie an das Release (erst wenn alle drei gelungen sind).
Versionsnummern der Pakete stehen in `*/Cargo.toml`.

## Aufbau

```
kinderschreiber/   abc-schreiber/   walphabet/
  src/             Quellcode
  assets/          Bilder, Wortliste (ABC-Schreiber)
  packaging/       .desktop, Icons, Debian-control
gemeinsam/         gemeinsamer Code: Seite, Ton, Schrift (Andika), Zufall, Pfade
walphabet-kern/    Spielregeln von Walphabet, ohne Oberfläche (mit Tests)
scripts/           build-deb.sh, build-windows.sh, build-macos.sh
.github/workflows/ ci.yml (bauen, Clippy, Tests bei jedem Push), release.yml (Pakete)
```

## Mitmachen

Fehler melden, Ideen, Pull Requests: siehe [CONTRIBUTING.md](CONTRIBUTING.md).

## Lizenz

Quellcode: [MIT](LICENSE).

### Drittinhalte

- Schrift **Andika** (SIL International) – SIL Open Font License 1.1 (`gemeinsam/assets/OFL.txt`)
- ABC-Schreiber: 126 Bilder aus **Fluent Emoji** (Microsoft) – MIT (`abc-schreiber/assets/LICENSE-fluentui-emoji.txt`), 4 Bilder selbst gezeichnet
- Klänge und Grafik in Walphabet werden im Programm erzeugt
