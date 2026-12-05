# Mitmachen

Fehlermeldungen, Ideen und Pull Requests sind willkommen – auf Deutsch oder Englisch.

## Fehler melden

Bitte angeben: Programm und Version, Betriebssystem, was passiert ist und was du erwartet hast.
Bei Darstellungsfehlern hilft ein Bildschirmfoto.

## Bauen

```bash
# Rust 1.95 oder neuer: https://rustup.rs
cargo build                       # alle drei
cargo run -p walphabet            # eins starten
cargo clippy --workspace --all-targets -- -D warnings   # muss ohne Warnung durchlaufen (CI)
cargo test --workspace
```

Automatische Tests decken nur die reine Logik ab. Die Oberfläche prüfen heißt: bauen, starten, ansehen. Hilfen:

- `cargo run -p kinderschreiber -- --demo out.png` rendert eine Beispielseite ohne Fenster.
- `WALPHABET_TEMPO=4 cargo run -p walphabet` lässt das Spiel viermal so schnell laufen.

## Leitlinien

Die Programme sind für Kinder von 4–6 Jahren. Einige Dinge sind bewusst so:

- **Falsche Taste → es passiert nichts.** Keine Fehlermeldung, kein Fehlerton, kein Punktabzug.
- Kein Internet, keine Werbung, kein Konto, keine Telemetrie.
- Großbuchstaben wie auf den Tasten, große Klickflächen, Pastellfarben, weiche Klänge, Schrift Andika.
- Löschen nur mit zweitem Klick („Wirklich?“).
- Wenige Abhängigkeiten. Unter Linux kein Audio-Crate.
- Gespeicherte Dateien (`fortschritt.txt`, `ergebnisse.csv`) bleiben kompatibel.

Oberfläche, Kommentare und Commit-Texte sind auf Deutsch.
Viele Details zum Aufbau stehen in [CLAUDE.md](CLAUDE.md), Bedienung und Didaktik in der README jedes Programms.

## Pull Requests

- Ein Thema pro Pull Request.
- Nur den geänderten Code im vorhandenen Stil halten, nicht ganze Dateien mit `cargo fmt` umformatieren.
- Bei Änderungen am Programm die Version in dessen `Cargo.toml` erhöhen und `Cargo.lock` mit committen.
- Neue Abhängigkeiten nur nach Rücksprache; Versionen stehen zentral in der Wurzel-`Cargo.toml`.
- Bei geänderter Bedienung die README des Programms anpassen.

Mit einem Pull Request stimmst du zu, dass dein Beitrag unter der [MIT-Lizenz](LICENSE) steht.
