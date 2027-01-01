# SPDX-License-Identifier: AGPL-3.0-or-later
# The desktop app and the office server, built from this source.
{
  lib,
  stdenvNoCC,
  makeRustPlatform,
  rustToolchain,
  adwaita-icon-theme,
  bun,
  dconf,
  diffutils,
  gdk-pixbuf,
  glib-networking,
  gsettings-desktop-schemas,
  gtk3,
  librsvg,
  makeShellWrapper,
  nodejs_24,
  pkg-config,
  tauriLibraries,
}:

let
  rustPlatform = makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };
  tauriConfig = lib.importJSON ../src/apps/desktop/src-tauri/tauri.conf.json;
  inherit (tauriConfig) version;

  # After a change of bun.lock, put lib.fakeHash here, build, and take the hash
  # that nix reports. Without that, nix keeps using the old packages.
  nodeModulesHash = "sha256-QG5yjoAsFo0H89q4UkgJFGquy0cqyNf3T0uTKdAnuRQ=";

  nodeModules = stdenvNoCC.mkDerivation {
    pname = "office-harness-node-modules";
    inherit version;
    src = lib.fileset.toSource {
      root = ../.;
      fileset = lib.fileset.unions [
        ../bun.lock
        ../bunfig.toml
        ../package.json
        ../src/apps/desktop/package.json
      ];
    };
    nativeBuildInputs = [ bun ];
    dontConfigure = true;
    buildPhase = ''
      runHook preBuild
      export HOME=$TMPDIR BUN_INSTALL_CACHE_DIR=$TMPDIR/bun-cache
      bun install --frozen-lockfile --ignore-scripts --no-progress
      # Bun links the commands of the packages while it installs them side by
      # side, and the order decides which links it makes. The build uses only
      # the commands of the app's own folder; with the others the hash would
      # differ from one run to the next.
      find node_modules/.bun -type d -name .bin -prune -exec rm -r {} +
      runHook postBuild
    '';
    installPhase = ''
      runHook preInstall
      mkdir $out
      find . -name node_modules -type d -prune -exec cp -R --parents {} $out \;
      runHook postInstall
    '';
    # A fixed hash must not hold paths of the store, which the fixup would write.
    dontFixup = true;
    outputHash = nodeModulesHash;
    outputHashMode = "recursive";
  };
in
rustPlatform.buildRustPackage {
  pname = "office-harness";
  inherit version;

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.lock
      ../Cargo.toml
      ../LICENSE
      ../THIRD_PARTY_LICENSES
      ../bun.lock
      ../bunfig.toml
      ../package.json
      ../src
    ];
  };
  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [
    bun
    makeShellWrapper
    nodejs_24
    pkg-config
  ];
  buildInputs = tauriLibraries;

  postPatch = ''
    cp -R ${nodeModules}/. .
    chmod -R u+w .
    patchShebangs --build node_modules
  '';

  # The .deb bundle gives the desktop entry and the icons of the other Linux packages.
  buildPhase = ''
    runHook preBuild
    export HOME=$TMPDIR
    # nixpkgs asks for the SQLite of the system; the app is tested with its own.
    export LIBSQLITE3_SYS_USE_PKG_CONFIG=0
    (cd src/apps/desktop && bun run tauri build --ci --bundles deb)
    runHook postBuild
  '';

  # CI runs the tests.
  doCheck = false;

  # The app looks for the server beside its own program file, so both stand in
  # one folder and only the command in `bin` is a wrapper.
  installPhase = ''
    runHook preInstall
    programs=$out/libexec/office-harness
    install -Dm755 -t $programs target/release/office-harness-desktop target/release/office-harnessd
    mkdir -p $out/bin $out/share
    ln -s $programs/office-harnessd $out/bin/office-harnessd
    cp -R target/release/bundle/deb/*/data/usr/share/{applications,icons} $out/share/
    install -Dm644 -t $out/share/licenses/office-harness LICENSE THIRD_PARTY_LICENSES

    # The app and the server take every path inside $APPDIR out of the
    # environment of the programs that they start, such as an agent or a
    # browser. So each path that only the app needs goes through this folder.
    runtime=$out/lib/office-harness/runtime
    mkdir -p $runtime
    ln -s ${glib-networking}/lib/gio/modules $runtime/gio-tls
    ln -s ${lib.getLib dconf}/lib/gio/modules $runtime/gio-dconf
    ln -s ${librsvg}/${dirOf gdk-pixbuf.moduleDir}/loaders.cache $runtime/loaders.cache
    ln -s ${gtk3}/share/gsettings-schemas/${gtk3.name} $runtime/gtk
    ln -s ${gsettings-desktop-schemas}/share/gsettings-schemas/${gsettings-desktop-schemas.name} $runtime/desktop
    ln -s ${adwaita-icon-theme}/share $runtime/icons

    makeShellWrapper $programs/office-harness-desktop $out/bin/office-harness-desktop \
      --set APPDIR $runtime \
      --set-default XDG_DATA_DIRS /usr/local/share:/usr/share \
      --suffix XDG_DATA_DIRS : $runtime/gtk:$runtime/desktop:$runtime/icons \
      --prefix GIO_EXTRA_MODULES : $runtime/gio-tls:$runtime/gio-dconf \
      --set-default GDK_PIXBUF_MODULE_FILE $runtime/loaders.cache \
      --run ". $out/lib/office-harness/keep-libraries.sh"
    substitute ${./keep-libraries.sh} $out/lib/office-harness/keep-libraries.sh \
      --subst-var out --subst-var-by cmp ${lib.getExe' diffutils "cmp"}
    runHook postInstall
  '';

  passthru = { inherit nodeModules; };

  meta = {
    description = tauriConfig.bundle.shortDescription;
    inherit (tauriConfig.bundle) homepage;
    license = lib.licenses.agpl3Plus;
    mainProgram = "office-harness-desktop";
    platforms = [ "x86_64-linux" ];
  };
}
