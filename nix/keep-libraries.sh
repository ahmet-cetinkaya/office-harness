# SPDX-License-Identifier: AGPL-3.0-or-later
# Read by the command `office-harness-desktop` of the nix package.
#
# The server that starts at login is a copy in the data folder, which still
# needs the C library of the package it came from. While an upgrade of the
# office waits or has failed, that copy is of an older package than the app. So
# two links keep a package each after an update and a garbage collection: the
# package of the app, and the package of the login copy.
(
  links="${XDG_STATE_HOME:-$HOME/.local/state}/office-harness"
  app_link="$links/nix-package"
  login_link="$links/nix-login-package"

  login_copy=
  for item in "$HOME/.config/systemd/user/office-harnessd.service" "$HOME/.config/autostart/office-harnessd.desktop"; do
    [ -f "$item" ] || continue
    while IFS= read -r line; do
      case $line in
        Exec=\"*\"* | ExecStart=\"*\"*)
          login_copy=${line#*\"}
          login_copy=${login_copy%%\"*}
          ;;
      esac
    done <"$item"
  done

  login_package=
  for package in @out@ "$app_link" "$login_link"; do
    if @cmp@ -s "$login_copy" "$package/libexec/office-harness/office-harnessd"; then
      login_package=$(readlink -f "$package")
      break
    fi
  done

  mkdir -p "$links"
  # The link of the app may be the only one to the package of the login copy, so
  # it moves only after that package has its own.
  if [ -n "$login_package" ]; then
    nix-store --realise "$login_package" --add-root "$login_link" || exit 1
  else
    rm -f "$login_link"
  fi
  nix-store --realise @out@ --add-root "$app_link"
) </dev/null >/dev/null 2>&1 &
