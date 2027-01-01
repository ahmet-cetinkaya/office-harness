# Install

For a step-by-step guide on Linux, including NixOS, see [Getting started on Linux](getting-started-linux.md).

Download the installer for your OS from the [Releases page](https://github.com/ahmet-cetinkaya/office-harness/releases), or build it from source.

| OS                   | Installer                        |
| -------------------- | -------------------------------- |
| Linux, x86-64        | `.deb` package, `.AppImage` file |
| macOS, Apple silicon | `.dmg` image                     |
| Windows, x86-64      | `.exe` installer (NSIS)          |

The Linux installers need glibc 2.39 or later, for example Ubuntu 24.04. `ldd --version` shows your version. There is no installer for a Mac with an Intel processor.

Each release also has the file `SHA256SUMS`. To check a download on Linux, put that file beside the installer and run `sha256sum --check --ignore-missing SHA256SUMS`.

The installers are not signed. Your OS can warn you when you open them. Use an installer only if you built it yourself or got it from a source that you trust.

- **Linux, deb:** run `sudo apt install ./<file>.deb`.
- **Linux, AppImage:** run `chmod +x <file>.AppImage`, then start the file. An AppImage adds nothing to the application menu, so the desktop can show a plain icon for the app and its notifications. To add the menu entry, run `./<file>.AppImage --appimage-extract 'usr/share/*'`, copy the folders `applications` and `icons` from `squashfs-root/usr/share/` into `~/.local/share/`, and set `Exec=` in `office-harness.desktop` to the full path of the AppImage. Put a path with a space in double quotes, and change the line again when you move the file or use a newer AppImage.
- **NixOS, x86-64:** run `nix profile install github:ahmet-cetinkaya/office-harness/v0.1.0`. Nix builds the app from source. See [NixOS](getting-started-linux.md#a-nixos) for a configuration, updates, and removal.
- **macOS:** open the `.dmg` and move the app to the Applications folder. macOS can refuse to open an app that is not signed. If it does, open System Settings, go to Privacy & Security, and choose the option to open the app anyway.
- **Windows:** start the `.exe`. Windows SmartScreen can show a "Windows protected your PC" notice for an unsigned installer. Choose "More info", then "Run anyway".

The exact wording of these OS notices depends on the OS version. The macOS installer has not been tested by hand yet, and the Windows installer only once, in a virtual machine with an earlier build (see [Known limits](operations.md#known-limits)).

## Get installers of a version that is not released

The `release` workflow in `.github/workflows/release.yml` builds the installers on Linux, macOS, and Windows. A manual run in the Actions tab of the repository on GitHub keeps them as workflow artifacts and publishes nothing. A pushed `v*` tag also creates a draft release with the installers and the `SHA256SUMS` file, which a maintainer reviews and publishes.

| OS      | Artifact                    |
| ------- | --------------------------- |
| Linux   | `installers-ubuntu-24.04`   |
| macOS   | `installers-macos-latest`   |
| Windows | `installers-windows-latest` |

## Build the Linux installers yourself

You need the tools of the [Development](development.md#development) section. In the repository root, run `bun install --frozen-lockfile`. Then run `bun run tauri build` in `src/apps/desktop`. The installers appear in `target/release/bundle/deb/` and `target/release/bundle/appimage/`. The build also makes `.dmg` and `.exe` targets only on macOS and Windows. Install the `.deb` as shown above, or start the AppImage. The app starts `office-harnessd` for you, and it needs no other setup.

To update, first stop the server and copy the office, because the database upgrade cannot go back (see [Copy the office before an update](operations.md#copy-the-office-before-an-update)). Then install the new package over the old one. To remove the app, run `sudo apt remove office-harness`. The data folder stays (see [Data folder](operations.md#data-folder)).
