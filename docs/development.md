# Development

You need Rust 1.100.0 (the repository pins it in `rust-toolchain.toml`), Bun 1.4.4, and Node 24. On Linux you also need the Tauri system packages. The list is in the `Install Linux system packages for Tauri` step of `.github/workflows/ci.yml`.

With nix flakes enabled, run `nix develop` in the repository root. The shell has the Rust toolchain from `rust-toolchain.toml` (with rustfmt and clippy), Bun, Node 24, and on Linux the Tauri system packages. On macOS it has the toolchain, Bun, and Node only. With [direnv](https://direnv.net), run `direnv allow` once: the repository has an `.envrc` that loads the same shell whenever you enter the folder. The shell sets no `RUSTFLAGS`, and you do not need to. `nix build` builds the package of `nix/package.nix` and puts it at `result`. After a change of `bun.lock`, update `nodeModulesHash` in that file as its comment says; without that, nix builds with the old packages. The lines below are for people without flakes.

On a machine without rustup, run the Rust lint gates with scripts/lint-rust.sh through the pinned toolchain, so that a wrong rustc cannot hide lints from CI:

```sh
nix-shell -p rustup --run "rustup run 1.100.0 scripts/lint-rust.sh -p <crate>"
```

The `justfile` in the repository root runs every project command. Install [just](https://github.com/casey/just) with `cargo install just`, `brew install just`, `winget install Casey.Just`, or `scoop install just`. On NixOS, or anywhere with flakes, `nix develop` gives a shell that already has it, and `nix develop -c just check` runs a recipe without opening one. It needs just 1.56 or later. Run `just` to list the recipes:

| Command            | What it runs                                                                                                                         |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------ |
| `just setup`       | `bun install --frozen-lockfile`                                                                                                      |
| `just sidecar`     | builds the server program that the desktop app needs                                                                                 |
| `just dev`         | builds the sidecar, then `bun run tauri dev`                                                                                         |
| `just build`       | `bun run tauri build --no-bundle`                                                                                                    |
| `just test`        | the Rust tests and the webview unit tests (`just test-rust`, `just test-web`)                                                        |
| `just e2e-install` | installs Chromium and its system packages for Playwright (it calls `sudo`, so it does not work on NixOS)                             |
| `just e2e`         | Playwright                                                                                                                           |
| `just lint`        | the Rust format and clippy checks, the boundary check, and the webview checks (`just lint-rust`, `just boundaries`, `just lint-web`) |
| `just fmt`         | `cargo fmt --all` and Prettier on the webview (`just fmt-web`)                                                                       |
| `just check`       | every step of the Linux CI job, in its order                                                                                         |
| `just clean`       | removes the build output                                                                                                             |

Tauri needs the server program for the desktop app to exist, so the recipes that build or lint Rust build it first (`just sidecar`).

`bunfig.toml` in the repository root sets a minimum release age of 14 days. `bun install` and `bun add` then pick only package versions that are at least 14 days old, also when you run them in `src/apps/desktop`. Versions that are already in `bun.lock` are not checked again. To take a newer version early, add its exact version to `minimumReleaseAgeExcludes` in that file, and say why in the pull request.

The browser tests build the app and serve it on port 4173, and they use a server that already runs there. To run them beside another run, for example in a second worktree, give the run a port of its own: `E2E_PORT=4190 just e2e`. It then always serves its own build.

CI runs the Rust tests on Linux, macOS, and Windows, and the other steps on Linux. The `justfile` sets PowerShell as the Windows shell. Every recipe is written to run there, but CI does not run `just` on Windows. The boundary check runs through `bash`, which Git for Windows provides. The commands are the same ones that `.github/workflows/ci.yml` runs.

## A development build and an installed app

A build without `--release`, such as the one of `just dev`, is a development build. It has an office of its own, so you can run it beside the app that you installed and use every day. It never opens, stops, or registers over the office of that app, and its first start shows an empty office. Your agents and settings of the installed app do not come over.

| What                                   | Installed app                                                    | Development build                                       |
| -------------------------------------- | ---------------------------------------------------------------- | ------------------------------------------------------- |
| Data folder on Linux                   | `~/.local/share/office-harness`                                  | `~/.local/share/office-harness-dev`                     |
| Data folder on macOS                   | `~/Library/Application Support/me.ahmetcetinkaya.office-harness` | the same with `office-harness-dev` at the end           |
| Data folder on Windows                 | `%LOCALAPPDATA%\ahmetcetinkaya\office-harness\data`              | `%LOCALAPPDATA%\ahmetcetinkaya\office-harness-dev\data` |
| Folder of the webview                  | named after `me.ahmetcetinkaya.office-harness`                   | named after `me.ahmetcetinkaya.office-harness-dev`      |
| Login item                             | `office-harnessd`                                                | `office-harnessd-dev`                                   |
| Service name in the keyring            | `office-harness`                                                 | `office-harness-dev`                                    |
| Window title and application id        | `office-harness`                                                 | `office-harness-dev`                                    |
| Temporary copies of opened attachments | `office-harness-attachment-copies`                               | `office-harness-dev-attachment-copies`                  |

The names stand in `src/shared/wire/src/app_identity.rs`, and its tests fail when the two kinds of build share one. A new name outside the data folder belongs there.

- On macOS, an app bundle from `tauri build --debug` keeps the release identifier in its `Info.plist`, so its webview can share the folder of the installed app. `just dev` makes no bundle.
- `just build` and `nix build` make a release build. It uses the office of the installed app.
- A development build registers its own login item, as the installed app does. To remove it, run `target/debug/office-harnessd unregister`.
- A development build of the app refuses a release build of the server beside it: "Start server" then fails. Run `just sidecar`, and start the app again.
- Two things stay common, because they are yours and not of the app: the sessions and settings of your agent CLIs, and the repositories that you work in.

## Try the app in a scratch home

To try the desktop app by hand without touching your own office, build it with `bunx tauri build --debug --no-bundle` in `src/apps/desktop`, then run `scripts/scratch-desktop.sh <app binary> <office-harnessd binary>`. The script refuses your own data folder, runs the app in a scratch home, stops the scratch server at the end, and fails when your login items changed.

`bun run tauri build` builds the installers for your OS. They appear under `target/release/bundle/`.

## README screenshots

`scripts/readme-screenshots.sh` takes the screenshots of the README into `docs/images/`, in the dark and the light theme. It runs the desktop webview headless in the Playwright Chromium against the faked office server of the end-to-end tests, with a fixed demo office (`src/apps/desktop/screenshots/demo-office.ts`), a fixed clock, window size, time zone, and locale, and a scratch home folder. Each run gives the same pictures, so a changed picture in a diff is a changed view. Every name, folder, and text in the pictures is made up.

Run it after `bun install --frozen-lockfile` and the Playwright Chromium install (`just e2e-install`, or `bunx playwright install chromium` in `src/apps/desktop`):

```sh
scripts/readme-screenshots.sh
```

The script uses its own preview port (4391), so it never takes the pictures from a server that another checkout runs. To change what the pictures show, edit the demo office or `src/apps/desktop/screenshots/readme.spec.ts`, run the script, and commit the changed pictures.
