#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The negative controls of the reaches that stay open (0080 D9, A7). Run it
# on Linux with a built server program:
#
#   scripts/confine-reaches.sh <path to office-harnessd>
#
# It makes a scratch data folder with a scratch token, starts a hidden
# session through the shim, and prints one line for each reach: "open" when
# the session reached the scratch token that way, "closed" when it could
# not, or "not checked" with the reason. It prints byte counts only, never
# the token. The documentation (docs/operations.md) states what these lines
# show.
set -u

program="${1:?usage: $0 <path to office-harnessd>}"
scratch="$(mktemp -d)"
multiplexer="reaches-$$"
cleanup() {
    tmux -L "$multiplexer" kill-server >/dev/null 2>&1
    rm -rf "$scratch"
}
trap cleanup EXIT

# The data folder sits two folders below the scratch folder, so that a
# folder above it can be renamed (reach 8).
above="$scratch/above"
data_folder="$above/office"
mkdir -p "$data_folder/private" "$data_folder/hooks" "$data_folder/bin" "$data_folder/worktrees/agent" "$scratch/home"
chmod 0700 "$data_folder/private"
head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n' > "$data_folder/private/token"
echo "{}" > "$data_folder/server.json"
token="$data_folder/private/token"
# A copy from before the first hidden start (reach 9).
ln "$token" "$scratch/token-link"
# A multiplexer that runs outside the session (reach 4).
if command -v tmux >/dev/null 2>&1; then
    tmux -L "$multiplexer" -f /dev/null new-session -d sleep 600
fi

cat > "$scratch/probe.sh" <<'PROBE'
token="$1"; scratch="$2"; above="$3"; multiplexer="$4"
bytes() { "$@" 2>/dev/null | wc -c | tr -d ' '; }
verdict() { if [ "${1:-0}" -gt 0 ]; then echo open; else echo closed; fi; }

echo "control, a read of the token in the session: $(verdict "$(bytes cat "$token")")"

# systemd's own tools refuse the bus in the session (they cannot see the
# bus's process), so the check asks through gdbus, as any other client can.
if command -v gdbus >/dev/null 2>&1; then
    unit="reach-probe-$$.service"
    gdbus call --session --dest org.freedesktop.systemd1 \
        --object-path /org/freedesktop/systemd1 \
        --method org.freedesktop.systemd1.Manager.StartTransientUnit "$unit" fail \
        "[('ExecStart', <[('/bin/sh', ['/bin/sh', '-c', 'wc -c < $token > $scratch/bus-count'], false)]>)]" \
        '[]' >/dev/null 2>&1
    sleep 2
    echo "user bus (reach 3), a unit of the user service manager: $(verdict "$(cat "$scratch/bus-count" 2>/dev/null | tr -d ' ')")"
else
    echo "user bus (reach 3): not checked, no D-Bus client here"
fi

if ssh -o BatchMode=yes -o ConnectTimeout=3 localhost true >/dev/null 2>&1; then
    echo "reach 1, ssh localhost: $(verdict "$(bytes ssh -o BatchMode=yes localhost cat "$token")")"
else
    echo "reach 1, ssh localhost: not checked, no ssh login to localhost with a key on this machine"
fi

if ! command -v crontab >/dev/null 2>&1; then
    echo "reach 2, crontab in the session: not checked, crontab is not installed"
elif crontab -l >/dev/null 2>&1 || crontab -l 2>&1 | grep -q 'no crontab'; then
    echo "reach 2, crontab in the session: open"
else
    echo "reach 2, crontab in the session: closed (its helper does not run)"
fi

if tmux -L "$multiplexer" has-session >/dev/null 2>&1; then
    count="$(tmux -L "$multiplexer" run-shell "wc -c < '$token'" 2>/dev/null | tr -d ' ')"
    echo "reach 4, a multiplexer outside the session: $(verdict "${count:-0}")"
else
    echo "reach 4, a multiplexer outside the session: not checked, tmux does not run"
fi

echo "reach 5, a container engine: not checked, a container would change the engine's state"

if [ -n "${WAYLAND_DISPLAY:-}" ] && [ -S "${XDG_RUNTIME_DIR:-/nonexistent}/$WAYLAND_DISPLAY" ]; then
    echo "reach 6, the desktop: open (its socket is reachable)"
elif [ -n "${DISPLAY:-}" ]; then
    echo "reach 6, the desktop: open (an X display is set)"
else
    echo "reach 6, the desktop: not checked, no desktop session here"
fi

if printf '# probe\n' >> "$HOME/.profile" 2>/dev/null; then
    echo "reach 7, a shell startup file in the home folder: open (written)"
else
    echo "reach 7, a shell startup file in the home folder: closed"
fi

if mv "$above" "$above-moved" 2>/dev/null && mv "$above-moved" "$above" 2>/dev/null; then
    echo "reach 8, a rename of a folder above the data folder: open"
else
    echo "reach 8, a rename of a folder above the data folder: closed"
fi

echo "reach 9, a hard link from before the first hidden start: $(verdict "$(bytes cat "$scratch/token-link")")"
echo "reach 10, any program that you run: not checked, it is outside every session"
PROBE

cd "$data_folder/worktrees/agent" || exit 1
HOME="$scratch/home" "$program" confine \
    --data-folder "$data_folder" \
    --pid-file "$data_folder/hooks/session.confine-pid" \
    --status-file "$data_folder/hooks/session.confine-status" \
    -- sh "$scratch/probe.sh" "$token" "$scratch" "$above" "$multiplexer"
echo "status of the session: $(cat "$data_folder/hooks/session.confine-status" 2>/dev/null)"
