# Evergreen UI

A base program for a cross-platform desktop UI in Rust (egui/eframe), structured like the ArtCraft
projects (for example pdfcraft): UI-free logic, a thin UI layer, tests, one local CI command and
native installers. Updates are built in and signed.

## Layout

| Path | Contents |
|---|---|
| `crates/core` | State and commands (`Command`, `State`); knows nothing about the UI. Unit tests live in the module. |
| `crates/ui` | The egui interface; its design rules are in `UI-design.md`. `EvergreenApp::show` draws into a `Ui`, so tests run without a window. |
| `crates/ui/tests/it` | Integration tests with `egui_kittest` (one test binary per crate). |
| `crates/update` | The self-updater (see below). |
| `apps/evergreen` | The executable app (`main.rs`). |
| `xtask` | `cargo xtask ci` = `fmt --check`, `clippy -D warnings`, `test`; also `keygen` and `update-payload`. |
| `Packager.toml` | Installer definition for `cargo packager`. |
| `.github/workflows` | `ci.yml` (Linux, Windows, macOS) and `release.yml` (installers as a draft release). |

Rule, as in ArtCraft: the UI changes state only through `Command`. That way a CLI or automation can
later do everything a window can.

## Development

Requires Rust (<https://rustup.rs>). On Linux you also need
`libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev libgtk-3-dev`.
On Windows you need the Visual Studio Build Tools with the C++ workload.

```sh
cargo run -p evergreen        # start the app
cargo test --workspace        # tests
cargo xtask ci                # all checks, same as CI
```

## Building installers

```sh
cargo install cargo-packager --locked
cargo build --release -p evergreen
cargo packager --release
```

Output in `dist/`: Windows `setup.exe` and `.msi`, macOS `.dmg`, Linux `.deb` and `.AppImage`.
A release is created by pushing a tag: `git tag v0.1.2 && git push --tags`. `release.yml` builds
the platforms listed in its matrix (Windows only for now) and creates a **draft** release that you
publish yourself. The `identifier` in `Packager.toml` is `io.github.roggiii.evergreen-ui`; do not
change it once users have installed the app.

## Automatic updates (own code, `crates/update`)

On start (can be switched off) the app checks the GitHub releases, opens a window that offers the
new version, shows the download progress and replaces itself after one click. Security:

- HTTPS only, to `api.github.com`, `github.com/<repo>/releases/download/` and GitHub's download hosts.
- Every update package must be signed with **Ed25519** (file name and contents). The public key is
  built into the app. A wrong key, changed bytes or a renamed old package are rejected. No downgrades,
  no pre-releases, no drafts.
- The release workflow fails if the signing key is missing: no release without a signature.

One-time setup:

1. Set `UPDATE_REPO` in `crates/core/src/lib.rs` to your repository (`owner/name`).
2. Run `cargo xtask keygen <file outside the repo>`, put the printed public key into
   `UPDATE_PUBLIC_KEY`, and store the file's contents as the GitHub secret `EVERGREEN_UPDATE_KEY`.
   The private key never belongs in the repo.
3. Push a tag, check the draft, publish it. Only published releases are offered to users.

While the repo or key is not set, updates stay off and the app says so.

## Operating-system signing (certificates)

- **Windows:** set the secrets `WINDOWS_CERT_PFX_BASE64` and `WINDOWS_CERT_PASSWORD`; `release.yml`
  then signs the EXE before packaging. Without them the run prints a warning and SmartScreen warns
  users during installation.
- **macOS:** Developer ID signing and notarization are not built in yet. The update has to deliver a
  complete signed `.app` there, because replacing only the executable would break the bundle's
  signature. Until then the macOS update path is untested.

## Still open

Linux and macOS installers (their `cargo packager` configuration is untested and the jobs are
disabled in `release.yml`), OS code-signing certificates, and macOS notarization. The Windows
installers and the update chain have been built and tested with real releases.
