# CLAUDE.md

Drei eigenständige Lernprogramme für Kinder (4–6 Jahre), Rust (Edition 2024) + eframe/egui 0.37, ausgeliefert als `.deb` sowie als ZIP für Windows und macOS (unsigniert).
Sprache im Projekt ist Deutsch: Oberfläche, READMEs, Kommentare, Commit-Texte. Fachbegriffe im Code teils deutsch (`Wort`, `gefangen`, `ton`, `hilfe`), Technisches englisch.

## Befehle

```bash
cargo build --release                  # alle drei
cargo run -p walphabet                 # eins starten (dev-Profil ist bereits optimiert)
cargo clippy --workspace --all-targets -- -D warnings   # wie in der CI: muss sauber sein
cargo test --workspace
scripts/build-deb.sh walphabet         # → dist/walphabet_<version>_amd64.deb (braucht dpkg-deb)
```

- **Tests nur für reine Logik** (`#[cfg(test)]` im selben Modul): `seite.rs`, `zufall.rs`, `editor.rs`, `lernstand.rs`, `fortschritt.rs`, `ergebnisse.rs`, Walphabet-Kern (ganze Spielverläufe mit festem Zufall), Wortliste (`woerter.rs` prüft Anlaut, kurz → lang, Bilder ladbar). Oberfläche prüfen heißt weiterhin: bauen und ansehen. Hilfen dafür:
  - `cargo run -p kinderschreiber -- --demo out.png` – rendert eine Beispielseite ohne GUI (prüft `seite.rs`)
  - `WALPHABET_TEMPO=4 cargo run -p walphabet` – Spiel 4× schneller
- Windows und macOS werden nur auf GitHub Actions gebaut. Plattform-Code prüfen: Workflow „Release“ von Hand starten (Actions → Run workflow) → Pakete als Artefakt, **ohne** Release.
- CI baut Windows/macOS mit `--locked` → `Cargo.lock` muss zu den `Cargo.toml` passen.
- Kein `rustfmt.toml`, Zeilen sind teils über 100 Zeichen lang. Nicht ganze Dateien mit `cargo fmt` umbrechen; nur den geänderten Code im vorhandenen Stil halten.

## Aufbau

| Crate | Inhalt |
|---|---|
| `gemeinsam` | Bibliothek für alle drei: `seite.rs` (Layout/Rasterung/PNG), `ton.rs` (WAV schreiben, Abspielen), `schrift.rs` (Andika, egui-Einrichtung, Fenster-Icon), `bausteine.rs` (Knopf, Stern, Schatten, Toast), `zufall.rs`, `pfade.rs` |
| `kinderschreiber` | Freies Schreiben auf A4. `main.rs` (Oberfläche, `--demo`), `editor.rs` (Tippen, Löschen, Cursor, Ausrichtung – ohne egui) |
| `abc-schreiber` | Wort zum Bild nachtippen. `main.rs` (Oberfläche, `struct Wort`), `lernstand.rs` (Buchstabe, Wort, Sterne, `schreibweise()` – ohne egui), `fortschritt.rs` (Datei lesen/schreiben), `sound.rs` (Klänge), `woerter.rs` (26 × 5 Wörter) |
| `walphabet` | Fallende Buchstaben fangen – Darstellung. `main.rs` (Zeichnung, Wal, Animationen, reagiert auf `Ereignis`), `ergebnisse.rs` (CSV lesen, Zeile bauen), `sound.rs` (Klänge) |
| `walphabet-kern` | Spielregeln von Walphabet, **ohne egui**: `lib.rs` (Einstellungen, `Spiel`, `Ereignis`), `tests.rs` |

`gemeinsam` hat Features, jedes Programm bindet nur ein, was es braucht: `seite` (ab_glyph, png), `ton` (rodio nur unter Windows), `egui` (eframe; `schrift`, `bausteine`). `zufall` und `pfade` gehen immer und kommen ohne egui aus. Die Programme binden `seite` als `use gemeinsam::seite as page;` ein.

Je Programm:
- `assets/` (nur ABC-Schreiber) – per `include_bytes!` eingebettet. Schrift und `OFL.txt` liegen in `gemeinsam/assets/`. Die Build-Skripte legen `gemeinsam/assets/*.txt` und `<programm>/assets/*.txt` als Lizenzen ins Paket.
- `packaging/` – `.desktop`, `control` (`@VERSION@`/`@SIZE@` füllt `build-deb.sh`), Icon: `.svg` ist die Quelle (geht ins `.deb`), daraus `.png` 256 px (Fenster-Icon, per `include_bytes!` in `icon()`), `.ico` (Windows, über `build.rs`), `.icns` (macOS). Kein Erzeugungs-Skript im Repo; bei Icon-Änderung alle vier neu erzeugen.
- `build.rs` – nur das Windows-Icon (`winresource`).

Gemeinsame Bausteine der Oberfläche in `gemeinsam/src/bausteine.rs` (Feature `egui`): `pille` (Knopf), `stern`, `schatten`, `toast`, `hover`. Maße übergibt jedes Programm (Kinderschreiber Knöpfe 52 px, ABC-Schreiber 44 px). Eigene Widgets (Farbfelder, Lautsprecher, Wal) bleiben im Programm.
`OFL.txt` hat CRLF und steht in `.gitattributes` auf `-text` – Zeilenenden nicht „reparieren“.

## Technische Besonderheiten

- **egui 0.37**: `eframe::App` implementiert `fn ui(&mut self, ui, frame)` (nicht `update`), dazu `egui::Panel::top/bottom`, `Sense::CLICK`, `Id::unique`, `ctx.content_rect()`. Ältere egui-Beispiele passen nicht; am vorhandenen Code orientieren.
- Widgets und Grafik werden von Hand per `Painter` gezeichnet (Pillen-Knöpfe, Sterne, Wal). `Shape::convex_polygon` nur für konvexe Formen – Sterne deshalb aus Teilen.
- **`seite.rs` ist die einzige Quelle für Bildschirm und Export** (2480 × 3508 px, 300 dpi). Alle Koordinaten in Seiten-Pixeln, erst `render` skaliert. Invarianten: `carets.len() == letters.len() + 1`, `aligns.len() == Anzahl '\n' + 1`.
- Dokument ändern: Kopie anlegen, `layout`, `overflow` prüfen, dann übernehmen und `generation` erhöhen – sonst wird die Seitentextur nicht neu gerendert. Im Kinderschreiber macht das `Editor::try_apply`; Methoden geben `false` zurück, wenn die Seite voll ist, und die Oberfläche lässt das Blatt wackeln (`App::voll`). Der ABC-Schreiber (`sheet_push`) speichert bei vollem Blatt automatisch und beginnt ein neues (angefangenes Wort kommt mit).
- **Logik und Oberfläche getrennt** – in allen drei Programmen nach demselben Muster: Logik ohne egui (`Editor`, `Lernstand`, `walphabet_kern::Spiel`), bei Tasten gibt sie zurück, was passiert ist (`bool` bzw. `Ereignis`); die `App` macht daraus Klang, Animation, Blatt. Zeitabläufe (Freude-Pause, Flüge, Wackeln) gehören der Oberfläche. Neue Regel → in die Logik mit Test.
- **Walphabet hat keine Panels**: alles wird mit einem `Painter` über `ctx.content_rect()` gezeichnet, Zeichenreihenfolge = Ebenen. Klickflächen über `button()` → `ui.interact(rect, ui.scope_id().with(id), …)`.
- **Walphabet trennt Regeln und Darstellung**: `walphabet-kern` kennt keine Farben, Pixel, Töne oder Texte – nur `x` 0..1, `tiefe()` 0..1, Spielzeit und `Farbe::Blase(i)`/`Gold`. `Spiel::schritt(dt)` und `Spiel::taste(c)` liefern `Vec<Ereignis>`; `App::ereignis` macht daraus Klang, Funken, Flüge, Meldungen. Neue Spielregel → in den Kern mit Test; neue Wirkung → `Ereignis` erweitern. Keine egui-Abhängigkeit in den Kern holen.
- **Walphabet hat zwei Uhren**: `spiel.gt` = Spielzeit (steht bei Pause – dann wird `schritt` nicht gerufen), `t` = Animation (läuft immer). Spiellogik nur mit `gt`.
- **Walphabet ist endlos**: `schwung` steuert Falltempo und Buchstabenzahl (Konstanten oben in `walphabet-kern/src/lib.rs`). Ende nur, wenn `bauch` voll ist. `gefressen` = alle gefressenen (für CSV), `bauch` = aktueller Inhalt (Goldblasen leeren ihn). Gefangene/Gefressene erscheinen in den Seitenleisten erst nach der Flug-Animation (`FANG_FLUG`, `FRESS_FLUG` in `main.rs`). Es fallen nur A–Z; die Tasten-Hilfe ist fest QWERTZ (`ROWS`).
- Klang: WAVs werden beim Start nach `~/.cache/<app>/` erzeugt und über `paplay`/`pw-play`/`aplay` abgespielt, macOS über `afplay`. Nur Windows nutzt ein Audio-Crate (`rodio`); Linux soll bewusst ohne bleiben. Geht nichts, bleibt es still.
- Der Windows-Player liest die eigenen WAVs mit festem 44-Byte-Kopf als 16 Bit mono mit `RATE`. Wer `write_wav` ändert, muss den `#[cfg(windows)]`-Teil in `ton.rs` mitziehen – der Fehler fällt nur unter Windows auf.
- Zufall: eigener Xorshift (`gemeinsam::zufall::Zufall`, in den Programmen über `rand()`), kein `rand`-Crate. Abhängigkeiten bewusst klein halten.
- Neuzeichnen: Kinderschreiber alle 120 ms, Walphabet jedes Bild (16 ms), ABC-Schreiber nur bei `animating` mit 16 ms, sonst 250 ms → bei neuen Animationen im ABC-Schreiber die Bedingung `animating` am Ende von `ui` ergänzen.
- Kopf jeder `main.rs`: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` – Release-Build unter Windows ohne Konsolenfenster.

## Nutzerdaten – Formate kompatibel halten

Die Tests in `fortschritt.rs` und `ergebnisse.rs` legen das genaue Format fest – schlagen sie fehl, ist die Datei inkompatibel geworden.

Pfade über `gemeinsam::pfade` (`daten`, `bilder`, `cache` → `dirs`); unten die Linux-Pfade, Windows/macOS siehe Haupt-README.

| Datei | Format |
|---|---|
| `~/.local/share/abc-schreiber/fortschritt.txt` (`fortschritt.rs`) | `schlüssel=wert`: `buchstabe=A`, `gross=0/1`, `ton=0/1`, `sterne=` Buchstaben mit Stern, dazu `A=1`…`A=4` = geschaffte Wörter der laufenden Runde (beim 5. → Stern, Zähler 0, Zeile fällt weg) |
| `~/.local/share/walphabet/ergebnisse.csv` (`ergebnisse.rs`) | `datum;name;gefangen;gegessen;gegessene_buchstaben` (Kopfzeile, nur anhängen; `;` im Namen wird Leerzeichen). Daraus beim Start: bekannte Namen, Rekord, Gewichtung gefressener Buchstaben |
| `~/Bilder/Kinderschreiber/Seite_*.png`, `~/Bilder/ABC-Schreiber/Blatt_*.png` | Export |

Nicht gespeichert werden die Einstellungen des Kinderschreibers sowie Ton und Tasten-Hilfe im Walphabet.
Ein-/Ausgabefehler dürfen nie abstürzen: still ignorieren oder als Toast melden.

## Wörter im ABC-Schreiber ändern

Drei Stellen müssen zusammenpassen: `assets/woerter.tsv` (Buchstabe, Wort, englischer Fluent-Emoji-Name oder `OWN`), `assets/bilder/<wort>.svg` (klein, Umlaute umschrieben: `loewe.svg`), `src/woerter.rs`. Der Kopf von `woerter.rs` sagt „Generiert aus woerter.tsv“, ein Generator liegt aber nicht im Repo – **von Hand pflegen**. `woerter.tsv` kommt auch ins `.deb` (`/usr/share/doc`).

- Genau 5 Wörter je Buchstabe (`WOERTER` in `lernstand.rs`, daran hängen Typ von `ABC`, Obergrenze in `fortschritt.rs`, Punkte auf der Karte), GROSS geschrieben, kurz → lang.
- Klarer Anlaut (bei S kein Sch/Sp/St). X und Y dürfen den Buchstaben im Wort haben (AXT, BABY). Umlaute im Wort sind möglich (LÖWE, WÜRFEL).
- Abkürzungen, die auch im Modus „Abc“ groß bleiben (CD, ICE), in `schreibweise()` (`lernstand.rs`) eintragen.
- Bilder: Fluent Emoji Flat (MIT) oder selbst gezeichnet. Zahlen mitziehen: Haupt-README „Drittinhalte“ und `abc-schreiber/README.md` (126 + 4 eigene, mit Namen), `packaging/control` (130 Bildkarten).

## Gestaltungsregeln (bewusste Entscheidungen)

- **Falsche Taste → es passiert nichts.** Keine Fehlermeldung, kein Fehlerton, kein Punktabzug.
- Kein Internet, keine Werbung, kein Konto, keine Telemetrie.
- Großbuchstaben wie auf den Tasten; Groß/klein beim Tippen egal.
- Löschendes nur mit zweitem Klick („Wirklich?“, 3 s).
- Cursor blinkt nicht. Pastellfarben, weiche Klänge, große Klickflächen (Knöpfe meist ab 44 px). Schrift Andika.
- Texte kurz und freundlich („Speichern ging nicht“).

## Version und Release

- Version steht je Crate in `*/Cargo.toml`, unabhängig voneinander und vom Git-Tag. Bei Änderungen am Programm dort erhöhen; `Cargo.lock` mit committen.
- Alles andere zentral in der Wurzel-`Cargo.toml`: `[workspace.package]` (Edition, `rust-version` 1.95 wegen eframe 0.37, Lizenz, Repo), `[workspace.dependencies]` (Versionen aller Abhängigkeiten – in den Crates nur `x.workspace = true`), `[workspace.lints]` (`unsafe_code = "forbid"`). Neue Abhängigkeit → erst dort eintragen.
- `ci.yml` baut bei jedem Push/PR auf Linux, lässt Clippy (`-D warnings`: jede Warnung bricht ab) und `cargo test` laufen.
- Tag `v*` pushen → `.github/workflows/release.yml` baut Linux, Windows und macOS und veröffentlicht ein Release, wenn alle gelingen. Nur nach ausdrücklicher Anweisung.
- Linux-Ziel: Ubuntu 20.04+, amd64, glibc 2.31 über `cargo-zigbuild`. Neue Systembibliotheken in allen `packaging/control` unter `Depends` eintragen.
- Windows: MSVC, `crt-static`, Icon über `build.rs`. macOS: universal (`lipo`), Ad-hoc-Signatur, ab 11.0. Plattform-Code per `cfg` in `gemeinsam/src/ton.rs`.
- `scripts/postinst` wird auch als `postrm` installiert, muss also für beides passen.
- Neues Programm: `members` in `Cargo.toml`, die drei `for app in …`-Schleifen in `release.yml`, `packaging/` komplett, `build.rs` + `winresource`, `windows_subsystem`-Zeile, `icon()`, `gemeinsam` mit passenden Features, Haupt-README. Paketname = `with_app_id` = `StartupWMClass` im `.desktop`; dessen `Name=` wird zum Namen von `.exe` und `.app`.

Bedienung und Didaktik im Detail: `README.md` je Crate – bei Verhaltensänderungen mitpflegen.
