#!/usr/bin/env bash
# play.sh [bin dir]: runs the title on vkback with the standard switch set, for playing or a manual check.
# Each start gets a fresh run folder under VKTORY_RUNS with log.txt (the PE side) and vk.log (vkback).
#
# Env:
#   RUN_SECS=N      end the run after N seconds (default: no limit, quit the title to end)
#   AUTOPRESS=0     do not press Enter (pad A) at start-up; by default it is pressed every 2 s until the
#                   world shows (>= 1000 draws a frame three samples in a row), then you drive
#   SKIP_HOLD=N     once world frames appear, hold pad A for N seconds to skip the first cutscene
#                   (default 0; independent of AUTOPRESS)
#   STORE_WARM=0    skip the shader store's warm step (tools/store-warm.sh)
#   MEASURE=1       with VKTORY_LOCK=1: also hold the build lock for the whole run (measurement runs)
#   MANGOHUD=0      disable the overlay (on by default for the game)
#   MANGOHUD_CONFIGFILE=<file>  override the existing user MangoHud.conf
#   BOXON_MESA_ARM=patched|stock|system  select the isolated or system RADV for this launch
#   EXTRA_ENV="A=1 B=2"  more switches (each VKB_*/UMEM_*/VICTORY_* switch is documented where it is read;
#                   the list is greenfield/tools/policy/toggles.txt)
# F9 in the game window marks a moment: a "vkback mark N" line in vk.log and the frame as <run>/shot-markN.png.
set -euo pipefail
. "$(dirname "$0")/lib.sh"
export AUTOPRESS=${AUTOPRESS:-1} SKIP_HOLD=${SKIP_HOLD:-0}
if [[ ! "$SKIP_HOLD" =~ ^(0|[1-9][0-9]{0,2})$ ]]; then
    echo 'SKIP_HOLD must be a duration in whole seconds (0–999)' >&2
    exit 2
fi
select_radv
B=$(realpath -m "${1:-$VKTORY_BIN}")
need "$B/victory.exe" "victory.exe (tools/build.sh)"
need "$B/libvkback_unix.so" "libvkback_unix.so (tools/build.sh)"
need "$B/translate-dir" "translate-dir (tools/build.sh)"
need "$B/rect-gs" "rect-gs (tools/build.sh)"
need "$VKTORY_GAME_DIR/$VKTORY_TITLE_EXE" "the title executable (VKTORY_GAME_DIR, VKTORY_TITLE_EXE)"

D=$VKTORY_RUNS/$(date +%Y%m%d-%H%M%S)
mkdir -p "$D"
cat "$B/commit.txt" > "$D/build.txt" 2>/dev/null || true

"$(dirname "$0")/store-warm.sh" "$B" > "$D/store-warm.txt" 2>&1 || echo "store warm failed (see $D/store-warm.txt); the run translates on its own"

# The switches a run needs. Paths must be absolute: the title runs with another working directory.
export VICTORY_UMEM_SO=$B/libvkback_unix.so
export VKB_TRANSLATE_DIR=$B/translate-dir
export VKB_DXIL_PROBE=${VKB_DXIL_PROBE:-$VKTORY_DATA/vkback/dxil-probe}
export VICTORY_SHADER_LOOP_LIMIT=${VICTORY_SHADER_LOOP_LIMIT:-4096}
export VKB_LIVE_DIR=$D/vk VKB_LIVE_LOG=$D/vk.log VKB_LIVE_SHOT=$D/shot
export VKB_STATS=1
export VICTORY_KEYS_FILE="Z:${D//\//\\}\\keys.txt"
: > "$D/keys.txt"

# vkback uses the system Vulkan loader inside Wine; activate its implicit layer there,
# not during shader-store warm-up. Keep the user's config and capture-run overrides.
export MANGOHUD=${MANGOHUD:-1}
if [ -z "${MANGOHUD_CONFIGFILE:-}" ]; then
    mango_config=${XDG_CONFIG_HOME:-$HOME/.config}/MangoHud/MangoHud.conf
    if [ -r "$mango_config" ]; then
        export MANGOHUD_CONFIGFILE=$mango_config
    fi
fi
# shellcheck disable=SC2086
[ -n "${EXTRA_ENV:-}" ] && export $EXTRA_ENV
need "$VKB_DXIL_PROBE" "dxil-probe (tools/build-dxil-probe.sh)"

assist_input() {
    local L=$D/log.txt K=$D/keys.txt
    sleep 5
    until grep -aq '^EXIT [0-9]' "$L" 2>/dev/null; do
        if { grep -aoE ' [0-9]+ draws/frame' "$L" 2>/dev/null || true; } |
            tail -3 | awk '$1 >= 1000 { n++ } END { exit n < 3 }'; then
            if [ "$SKIP_HOLD" != 0 ]; then
                printf 'Enter %s\n' "$SKIP_HOLD" >> "$K"
                echo "cutscene: holding pad A for ${SKIP_HOLD}s at $(date +%T)"
            else
                echo "autopress: in the world at $(date +%T)"
            fi
            return 0
        fi
        if [ "$AUTOPRESS" = 1 ]; then
            echo Enter >> "$K"
        fi
        sleep 2
    done
}

run() {
    local rc=0 assistant_pid=
    if [ "$AUTOPRESS" = 1 ] || [ "$SKIP_HOLD" != 0 ]; then
        assist_input > "$D/autopress.txt" 2>&1 &
        assistant_pid=$!
    fi
    if [ -n "${RUN_SECS:-}" ] && [ "$RUN_SECS" != 0 ]; then
        timeout "$RUN_SECS" "$VKTORY_ROOT/tools/proton-run.sh" "$B/victory.exe" run "$VKTORY_GAME_DIR/$VKTORY_TITLE_EXE" --execute > "$D/log.txt" 2>&1 || rc=$?
    else
        "$VKTORY_ROOT/tools/proton-run.sh" "$B/victory.exe" run "$VKTORY_GAME_DIR/$VKTORY_TITLE_EXE" --execute > "$D/log.txt" 2>&1 || rc=$?
    fi
    # On a line of its own: a killed run leaves the last log line cut.
    printf '\nEXIT %s\n' "$rc" >> "$D/log.txt"
    if [ -n "$assistant_pid" ]; then
        kill "$assistant_pid" 2>/dev/null || true
        wait "$assistant_pid" 2>/dev/null || true
    fi
    WINEPREFIX=$VKTORY_PREFIX/pfx "$VKTORY_PROTON/files/bin/wineserver" -k || true
    return "$rc"
}

echo "run folder $D (build $(cat "$B/commit.txt" 2>/dev/null || echo '?'))"
# The private mixer lives through the complete run, including wineserver cleanup.
export -f run assist_input
export B D VKTORY_ROOT
if [ "${VKTORY_LOCK:-0}" = 1 ]; then
    sh "$VKTORY_ROOT/tools/perf/mixer-muted-run.sh" --log "$D/mixer.jsonl" -- \
        "$VKTORY_ROOT/tools/lock.sh" gpu play bash -c 'set -euo pipefail; run'
else
    sh "$VKTORY_ROOT/tools/perf/mixer-muted-run.sh" --log "$D/mixer.jsonl" -- \
        bash -c 'set -euo pipefail; run'
fi
