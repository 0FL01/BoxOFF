# Sourced by the scripts in tools/: loads the configuration and defines small helpers.
# shellcheck shell=bash
VKTORY_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VKTORY_CONFIG=${VKTORY_CONFIG:-$VKTORY_ROOT/vktory.conf}
if [ ! -f "$VKTORY_CONFIG" ]; then
    echo "no configuration at $VKTORY_CONFIG: copy tools/vktory.example.conf there and set your paths" >&2
    exit 1
fi
# shellcheck source=vktory.example.conf
. "$VKTORY_CONFIG"
export VKTORY_GAME_DIR VKTORY_TITLE_EXE VKTORY_PROTON VKTORY_DATA VKTORY_PREFIX VKTORY_RUNS VKTORY_BIN VKTORY_JOBS VKTORY_LOCK

# heavy <label> <command...>: a CPU-heavy job (build, whole-store translation), through the build
# lock when VKTORY_LOCK=1, always at low priority.
heavy() {
    if [ "${VKTORY_LOCK:-0}" = 1 ]; then
        "$VKTORY_ROOT/tools/lock.sh" build "$@"
    else
        shift
        nice -n 19 ionice -c3 "$@"
    fi
}

# Select RADV only for an opted-in game run; don't change the global loader or
# require the local artifacts to build. Keep opaque Mesa and VkPipeline caches
# in separate namespaces for the stock/patched comparison.
select_radv() {
    local arm=${BOXON_MESA_ARM:-} icd path_file cache_subdir=
    case "$arm" in
        '') return 0 ;;
        system) icd=/usr/share/vulkan/icd.d/radeon_icd.x86_64.json ;;
        stock|patched)
            path_file=${BOXON_MESA_WORK:-$VKTORY_ROOT/.artifacts/mesa}/26.3.1/$arm/icd-path
            if [ ! -r "$path_file" ] || ! IFS= read -r icd < "$path_file"; then
                echo "Missing RADV driver selection: $path_file (tools/mesa/build-radv.sh $arm)" >&2
                return 2
            fi
            cache_subdir=/radv-26.3.1-$arm
            ;;
        *) echo 'BOXON_MESA_ARM must be patched, stock, or system' >&2; return 2 ;;
    esac
    need "$icd" "$arm RADV manifest"
    unset VK_ICD_FILENAMES
    export VK_DRIVER_FILES=$icd
    export XDG_CACHE_HOME=$VKTORY_DATA/cache$cache_subdir
    export MESA_SHADER_CACHE_DIR=$VKTORY_DATA/mesa-cache$cache_subdir
}

# need <path> <what>: fail loudly when a required file is missing.
need() {
    [ -e "$1" ] || { echo "missing $2: $1" >&2; exit 1; }
}
