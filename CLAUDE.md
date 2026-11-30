# CLAUDE.md

Drei eigenständige Lernprogramme für Kinder (4–6 Jahre), Rust + eframe/egui 0.37, ausgeliefert als `.deb` sowie als ZIP für Windows und macOS (unsigniert).
Sprache im Projekt ist Deutsch: Oberfläche, READMEs, Kommentare, Commit-Texte. Fachbegriffe im Code teils deutsch (`Wort`, `gefangen`, `ton`, `hilfe`), Technisches englisch.

## Befehle

```bash
cargo build --release                  # alle drei
cargo run -p walphabet                 # eins starten (dev-Profil ist bereits optimiert)
cargo clippy --workspace
scripts/build-deb.sh walphabet         # → dist/walphabet_<version>_amd64.deb (braucht dpkg-deb)
```

- **Es gibt keine Tests.** Prüfen heißt: bauen und ansehen. Hilfen dafür:
  - `cargo run -p kinderschreiber -- --demo out.png` – rendert eine Beispielseite ohne GUI (prüft `page.rs`)
  - `WALPHABET_TEMPO=4 cargo run -p walphabet` – Spiel 4× schneller
- Kein `rustfmt.toml`, Zeilen sind teils über 100 Zeichen lang. Nicht ganze Dateien mit `cargo fmt` umbrechen; nur den geänderten Code im vorhandenen Stil halten.

## Aufbau

| Crate | Inhalt |
|---|---|
| `kinderschreiber` | Freies Schreiben auf A4. `main.rs` (UI, Editor), `page.rs` (Layout/Rasterung/PNG) |
| `abc-schreiber` | Wort zum Bild nachtippen. `main.rs`, `page.rs`, `sound.rs`, `woerter.rs` (26 × 5 Wörter) |
| `walphabet` | Fallende Buchstaben fangen. `main.rs` (Spiel, Zeichnung), `sound.rs` |

Je Crate: `assets/` (per `include_bytes!` eingebettet), `packaging/` (`.desktop`, `control` mit `@VERSION@`/`@SIZE@`, Icon als `.svg` – daraus abgeleitet `.png`/`.ico`/`.icns`, bei Änderung alle neu erzeugen).

**Keine gemeinsame Bibliothek – Code ist kopiert:**
- `page.rs` in `kinderschreiber` und `abc-schreiber` ist bis auf `#![allow(dead_code)]` (nur abc) identisch → Änderungen immer in beiden.
- `sound.rs` gibt es zweimal, die Fassungen sind inzwischen verschieden (andere Klänge); nur Fehler in gemeinsamen Teilen (WAV, Player) doppelt beheben.
- `Andika-Bold.ttf` liegt dreimal, gleiche Datei.

## Technische Besonderheiten

- **egui 0.37**: `eframe::App` implementiert `fn ui(&mut self, ui, frame)` (nicht `update`), dazu `egui::Panel::top/bottom`, `Sense::CLICK`, `Id::unique`, `ctx.content_rect()`. Ältere egui-Beispiele passen nicht; am vorhandenen Code orientieren.
- Widgets und Grafik werden von Hand per `Painter` gezeichnet (Pillen-Knöpfe, Sterne, Wal). `Shape::convex_polygon` nur für konvexe Formen – Sterne deshalb aus Teilen.
- **`page.rs` ist die einzige Quelle für Bildschirm und Export** (2480 × 3508 px, 300 dpi). Alle Koordinaten in Seiten-Pixeln, erst `render` skaliert. Invarianten: `carets.len() == letters.len() + 1`, `aligns.len() == Anzahl '\n' + 1`.
- Dokument ändern: Kopie anlegen, `layout`, `overflow` prüfen, dann übernehmen und `generation` erhöhen – sonst wird die Seitentextur nicht neu gerendert. Kinderschreiber lehnt bei voller Seite ab (Wackeln), ABC-Schreiber speichert automatisch und beginnt ein neues Blatt.
- **Walphabet hat zwei Uhren**: `gt` = Spielzeit (steht bei Pause), `t` = Animation (läuft immer). Spiellogik nur mit `gt`.
- **Walphabet ist endlos**: `schwung` steuert Falltempo und Buchstabenzahl (Konstanten oben in `main.rs`). Ende nur, wenn `bauch` voll ist. `eaten` = alle gefressenen (für CSV), `bauch` = aktueller Inhalt (Goldblasen leeren ihn).
- Klang: WAVs werden beim Start nach `~/.cache/<app>/` erzeugt und über `paplay`/`pw-play`/`aplay` abgespielt, macOS über `afplay`. Nur Windows nutzt ein Audio-Crate (`rodio`); Linux soll bewusst ohne bleiben. Geht nichts, bleibt es still.
- Zufall: eigener Xorshift (`rand()`), kein `rand`-Crate. Abhängigkeiten bewusst klein halten.
- Animation braucht `ctx.request_repaint_after(...)`; bei neuen Animationen im ABC-Schreiber die Bedingung `animating` am Ende von `ui` ergänzen.

## Nutzerdaten – Formate kompatibel halten

| Datei | Format |
|---|---|
| `~/.local/share/abc-schreiber/fortschritt.txt` | `schlüssel=wert`: `buchstabe`, `gross`, `ton`, `sterne`, dazu `A=3` … |
| `~/.local/share/walphabet/ergebnisse.csv` | `datum;name;gefangen;gegessen;gegessene_buchstaben` (mit Kopfzeile, nur anhängen) |
| `~/Bilder/Kinderschreiber/Seite_*.png`, `~/Bilder/ABC-Schreiber/Blatt_*.png` | Export |

Ein-/Ausgabefehler dürfen nie abstürzen: still ignorieren oder als Toast melden.

## Wörter im ABC-Schreiber ändern

Drei Stellen müssen zusammenpassen: `assets/woerter.tsv` (Buchstabe, Wort, Emoji-Name oder `OWN`), `assets/bilder/<wort>.svg` (klein, Umlaute umschrieben: `loewe.svg`), `src/woerter.rs`. Der Kopf von `woerter.rs` sagt „Generiert“, ein Generator liegt aber nicht im Repo – **von Hand pflegen**.

- Genau 5 Wörter je Buchstabe, GROSS geschrieben, kurz → lang. Die 5 ist auch in `main.rs` fest verdrahtet (`% 5`, `word == 4`, `min(4)`, 5 Punkte).
- Klarer Anlaut (bei S kein Sch/Sp/St). X und Y dürfen den Buchstaben im Wort haben (AXT, BABY).
- Abkürzungen, die auch im Modus „Abc“ groß bleiben (CD, ICE), in `target()` eintragen.
- Bilder: Fluent Emoji Flat (MIT) oder selbst gezeichnet; Zahlen in README, `control` und Lizenzhinweis mitziehen.

## Gestaltungsregeln (bewusste Entscheidungen)

- **Falsche Taste → es passiert nichts.** Keine Fehlermeldung, kein Fehlerton, kein Punktabzug.
- Kein Internet, keine Werbung, kein Konto, keine Telemetrie.
- Großbuchstaben wie auf den Tasten; Groß/klein beim Tippen egal.
- Löschendes nur mit zweitem Klick („Wirklich?“, 3 s).
- Cursor blinkt nicht. Pastellfarben, weiche Klänge, große Klickflächen (Knöpfe meist ab 44 px). Schrift Andika.
- Texte kurz und freundlich („Speichern ging nicht“).

## Version und Release

- Version steht je Crate in `*/Cargo.toml`, unabhängig voneinander und vom Git-Tag. Bei Änderungen am Programm dort erhöhen; `Cargo.lock` mit committen.
- Tag `v*` pushen → `.github/workflows/release.yml` baut Linux, Windows und macOS und veröffentlicht ein Release, wenn alle gelingen. Nur nach ausdrücklicher Anweisung.
- Linux-Ziel: Ubuntu 20.04+, amd64, glibc 2.31 über `cargo-zigbuild`. Neue Systembibliotheken in allen `packaging/control` unter `Depends` eintragen.
- Windows: MSVC, `crt-static`, Icon über `build.rs`. macOS: universal, Ad-hoc-Signatur, ab 11.0. Plattform-Code per `cfg` in `sound.rs`; nur auf GitHub Actions gebaut.
- `scripts/postinst` wird auch als `postrm` installiert, muss also für beides passen.
- Neues Programm: Workspace in `Cargo.toml`, Schleifen in `release.yml`, `packaging/`, Haupt-README. `with_app_id` muss zu `StartupWMClass` im `.desktop` passen.

Bedienung und Didaktik im Detail: `README.md` je Crate – bei Verhaltensänderungen mitpflegen.
