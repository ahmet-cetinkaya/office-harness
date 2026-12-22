#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Checks on Ubuntu 23.10 or later that the AppArmor profile of the `.deb`
# package lets agent sessions start hidden (0080 D8). It installs and removes
# the package and switches the restriction of user namespaces on, so it runs
# only on a throwaway CI machine:
#
#   scripts/check-deb-apparmor.sh <path to the .deb>
set -euo pipefail

readonly RESTRICTION=kernel.apparmor_restrict_unprivileged_userns
readonly PROFILE=office-harnessd
readonly PROFILE_FILE=/etc/apparmor.d/office-harnessd
readonly INSTALLED_PROGRAM=/usr/bin/office-harnessd
# The probe codes of src/apps/office-harnessd/src/confine/cause.rs.
readonly NAMESPACES_OFF=81
readonly MOUNT_REFUSED=83

fail() {
  echo "FAILED: $*" >&2
  exit 1
}

profile_is_loaded() {
  sudo grep "^$PROFILE " /sys/kernel/security/apparmor/profiles >/dev/null
}

probe_code() {
  local code=0
  "$1" confine --probe --data-folder "$data_folder" || code=$?
  echo "$code"
}

[ "${CI:-}" = true ] || fail "this script changes the system; it runs in CI only"
package="$(realpath "${1:?usage: $0 <path to the .deb>}")"
package_name="$(dpkg-deb --field "$package" Package)"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
data_folder="$scratch/office"
mkdir -p "$data_folder"/{private,hooks,bin,worktrees}

sudo sysctl -w "$RESTRICTION=1"
sudo apt-get install -y "$package"

profile_is_loaded || fail "the profile is not loaded after the install"
echo "profile loaded: ok"

cache_file="$(sudo find /var/cache/apparmor -type f -name "$PROFILE" -size +0)"
[ -n "$cache_file" ] || fail "the profile has no cache file"
echo "profile cache: ok ($cache_file)"

code="$(probe_code "$INSTALLED_PROGRAM")"
[ "$code" = 0 ] || fail "the probe of the installed program ended with $code"
echo "probe of the installed program: ok"

# The same program without a profile must be refused. If it passes, the
# restriction was off and the check above proves nothing.
cp "$INSTALLED_PROGRAM" "$scratch/office-harnessd"
code="$(probe_code "$scratch/office-harnessd")"
case "$code" in
  "$NAMESPACES_OFF" | "$MOUNT_REFUSED") echo "probe of a copy elsewhere: ok (refused with $code)" ;;
  *) fail "the probe of a copy elsewhere ended with $code, not with a refusal" ;;
esac

sudo apt-get remove -y "$package_name"
if profile_is_loaded; then fail "the profile is still loaded after the removal"; fi
[ ! -e "$PROFILE_FILE" ] || fail "$PROFILE_FILE is still there after the removal"
echo "profile removed: ok"
