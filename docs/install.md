# Install

For a step-by-step guide on Linux, including NixOS, see [Getting started on Linux](getting-started-linux.md).

There is no published release yet. Get the installers from a manual run of the `release` workflow, or build them from source.

The `release` workflow in `.github/workflows/release.yml` builds the installers on Linux, macOS, and Windows. A manual run keeps them as workflow artifacts and publishes nothing. A pushed `v*` tag also creates a draft GitHub Release for that tag, with the installers and a `SHA256SUMS` file. A maintainer reviews the draft and publishes it; the installers are then on the [Releases page](https://github.com/ahmet-cetinkaya/office-harness/releases).

To build them from a manual run:

1. Open the Actions tab of the repository on GitHub and run the `release` workflow.
2. When the run ends, download the artifact for your OS.

| OS      | Artifact                    | Installer                        |
| ------- | --------------------------- | -------------------------------- |
| Linux   | `installers-ubuntu-latest`  | `.deb` package, `.AppImage` file |
| macOS   | `installers-macos-latest`   | `.dmg` image                     |
| Windows | `installers-windows-latest` | `.exe` installer (NSIS)          |

The installers are not signed. Your OS can warn you when you open them. Use an installer only if you built it yourself or got it from a source that you trust.

- **Linux, deb:** run `sudo apt install ./<file>.deb`.
- **Linux, AppImage:** run `chmod +x <file>.AppImage`, then start the file.
- **macOS:** open the `.dmg` and move the app to the Applications folder. macOS can refuse to open an app that is not signed. If it does, open System Settings, go to Privacy & Security, and choose the option to open the app anyway.
- **Windows:** start the `.exe`. Windows SmartScreen can show a "Windows protected your PC" notice for an unsigned installer. Choose "More info", then "Run anyway".

The exact wording of these OS notices depends on the OS version. The macOS installer has not been tested by hand yet, and the Windows installer only once, in a virtual machine with an earlier build (see [Known limits](operations.md#known-limits)).

## Build the Linux installers yourself

You need the tools of the [Development](development.md#development) section. In the repository root, run `bun install --frozen-lockfile`. Then run `bun run tauri build` in `src/apps/desktop`. The installers appear in `target/release/bundle/deb/` and `target/release/bundle/appimage/`. The build also makes `.dmg` and `.exe` targets only on macOS and Windows. Install the `.deb` as shown above, or start the AppImage. The app starts `office-harnessd` for you, and it needs no other setup.

To update, install the new package over the old one. Copy `private/office.db` of the data folder first, because the database upgrade cannot go back (see [Known limits](operations.md#known-limits)). To remove the app, run `sudo apt remove office-harness`. The data folder stays (see [Data folder](operations.md#data-folder)).
