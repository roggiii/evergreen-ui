# Evergreen UI

Grundprogramm für eine Desktop-UI in Rust (egui/eframe), aufgebaut wie die ArtCraft-Projekte
(z. B. pdfcraft): UI-freie Logik, dünne UI-Schicht, Tests, ein lokaler CI-Befehl und native Installer.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `crates/core` | Zustand und Befehle (`Command`, `State`), kennt keine UI. Unit-Tests direkt im Modul. |
| `crates/ui` | egui-Oberfläche. `EvergreenApp::show` zeichnet in ein `Ui`, damit Tests ohne Fenster laufen. |
| `crates/ui/tests/it` | Integrationstests mit `egui_kittest` (ein Test-Binary pro Crate). |
| `apps/evergreen` | Die ausführbare App (`main.rs`). |
| `xtask` | `cargo xtask ci` = `fmt --check`, `clippy -D warnings`, `test`. |
| `Packager.toml` | Installer-Definition für `cargo packager`. |
| `.github/workflows` | `ci.yml` (Linux, Windows, macOS) und `release.yml` (Installer als Entwurf-Release). |

Regel wie bei ArtCraft: Die Oberfläche ändert den Zustand nur über `Command`. So kann später
eine CLI oder Automatisierung alles, was ein Fenster kann.

## Entwickeln

Voraussetzung: Rust (<https://rustup.rs>), unter Linux zusätzlich
`libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev`.

```sh
cargo run -p evergreen        # App starten
cargo test --workspace      # Tests
cargo xtask ci              # alle Prüfungen wie in der CI
```

## Installer bauen

```sh
cargo install cargo-packager --locked
cargo build --release -p evergreen
cargo packager --release
```

Ergebnis in `dist/`: Windows `setup.exe` und `.msi`, macOS `.dmg`, Linux `.deb` und `.AppImage`.
Ein Release entsteht per Tag: `git tag v0.1.0 && git push --tags`. `release.yml` baut alle Plattformen
und legt einen **Entwurf** an, den du selbst veröffentlichst. Vorher in `Packager.toml` den
`identifier` auf eine eigene ID ändern.

## Automatische Updates (eigener Code, `crates/update`)

Die App prüft beim Start (abschaltbar) die GitHub-Releases, zeigt „Update auf x.y.z und Neustart“
und ersetzt sich nach einem Klick selbst. Sicherheit:

- Nur HTTPS zu `api.github.com`, `github.com/<repo>/releases/download/` und GitHubs Download-Hosts.
- Jedes Update-Paket muss mit **Ed25519** signiert sein (Dateiname und Inhalt); der öffentliche
  Schlüssel steckt in der App. Falscher Schlüssel, geänderte Bytes oder ein umbenanntes altes Paket
  werden abgelehnt. Keine Downgrades, keine Vorabversionen, kein Entwurf.
- Der Release-Workflow bricht ab, wenn der Signaturschlüssel fehlt: kein Release ohne Signatur.

Einmalig einrichten:

1. `UPDATE_REPO` in `crates/core/src/lib.rs` auf dein Repo setzen (`owner/name`).
2. `cargo xtask keygen <Datei außerhalb des Repos>` ausführen, den ausgegebenen öffentlichen
   Schlüssel in `UPDATE_PUBLIC_KEY` eintragen, den Inhalt der Datei als GitHub-Secret
   `EVERGREEN_UPDATE_KEY` speichern. Der private Schlüssel gehört nie ins Repo.
3. Tag pushen, Entwurf prüfen, veröffentlichen. Erst veröffentlichte Releases werden angeboten.

Solange Repo oder Schlüssel nicht gesetzt sind, bleiben Updates aus und die App sagt das.

## Betriebssystem-Signierung (Zertifikate)

- **Windows:** Secrets `WINDOWS_CERT_PFX_BASE64` und `WINDOWS_CERT_PASSWORD` setzen, dann signiert
  `release.yml` die EXE vor dem Verpacken. Ohne Secrets gibt es eine Warnung im Lauf und
  SmartScreen warnt Nutzer beim Installieren.
- **macOS:** Developer-ID-Signierung und Notarisierung sind noch nicht eingebaut. Das Update muss
  dort ein komplettes signiertes `.app` liefern, denn das Ersetzen nur der Programmdatei würde die
  Signatur des Bundles brechen. Bis dahin ist macOS-Update ungeprüft.

## Noch offen vor einem echten Release

Eigenes Icon in `assets/` (jetzt Platzhalter), `identifier` in `Packager.toml`, die Installer-
Konfiguration von `cargo packager` einmal real bauen (bisher nur aus der Doku geschrieben), und die
Update-Kette einmal mit einem echten Test-Release durchspielen (Download und Austausch der EXE sind
bisher nur mit gefälschtem Netzwerk getestet).
