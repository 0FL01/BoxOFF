#!/usr/bin/env bash
# Isolated x86_64 RADV only; never install into the system or change game caches.
# Build recipe adapted from AnyXboxX4309c955 and Victory-RDNA3-LINUX (see README).
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd -- "$here/../.." && pwd)
arm=${1:-patched}
case "$arm" in stock|patched) ;; *) echo 'usage: build-radv.sh [stock|patched]' >&2; exit 2 ;; esac
[[ $(uname -m) == x86_64 ]] || { echo 'x86_64 only' >&2; exit 2; }
version=26.3.1
sha=4e4e438eac7b840a9383988cbb7c08dad8041da544b9319fc26d319fa7348961
work=${BOXON_MESA_WORK:-"$repo/.artifacts/mesa"}
mkdir -p "$work/downloads" "$work/$version/$arm"
work=$(cd -- "$work" && pwd)
out="$work/$version/$arm"
src="$out/source"
build="$out/build"
prefix="$out/install"
tarball="$work/downloads/mesa-$version.tar.xz"
patch_file="$here/patches/nir-lower-memory-model-image-intrinsics.patch.txt"
for tool in curl tar sha256sum meson ninja cc c++ bison flex glslangValidator pkg-config; do
    command -v "$tool" >/dev/null || { echo "Missing build tool: $tool" >&2; exit 1; }
done
if [[ ! -f "$tarball" ]]; then
    curl -fL --retry 2 "https://archive.mesa3d.org/mesa-$version.tar.xz" -o "$tarball.part"
    mv -- "$tarball.part" "$tarball"
fi
printf '%s  %s\n' "$sha" "$tarball" | sha256sum -c -
if [[ ! -d "$src" ]]; then
    mkdir "$src"
    tar -xf "$tarball" --strip-components=1 -C "$src"
fi
# Do not let git apply resolve paths against the enclosing Boxon repository.
[[ -d "$src/.git" ]] || git init -q "$src"
if [[ "$arm" == patched ]]; then
    if ! (cd "$src"; git apply --reverse --check "$patch_file") 2>/dev/null; then
        (cd "$src"; git apply --check "$patch_file"; git apply "$patch_file")
    fi
    printf '%s-boxon-nir-image-mm\n' "$version" > "$src/VERSION"
else
    # Never silently relabel a patched source tree as stock.
    grep -qx "$version" "$src/VERSION"
    (cd "$src"; git apply --check "$patch_file")
fi
if [[ ! -f "$build/build.ninja" ]]; then
    meson setup "$build" "$src" --prefix="$prefix" --libdir=lib --buildtype=release \
        -Dvulkan-drivers=amd -Dgallium-drivers= -Dplatforms=x11 -Dllvm=disabled \
        -Dopengl=false -Dgles1=disabled -Dgles2=disabled -Degl=disabled -Dglx=disabled \
        -Dgbm=disabled -Dvalgrind=disabled -Dbuild-tests=false -Dvideo-codecs= \
        -Dvulkan-layers= -Dtools= -Dhtml-docs=disabled -Dxlib-lease=disabled \
        -Dlibunwind=disabled -Dlmsensors=disabled
fi
meson compile -C "$build" -j "${BOXON_MESA_JOBS:-4}"
meson install -C "$build" --no-rebuild
icd="$prefix/share/vulkan/icd.d/radeon_icd.x86_64.json"
[[ -f "$icd" ]]
! ldd "$prefix/lib/libvulkan_radeon.so" | grep 'not found'
printf '%s\n' "$icd" > "$out/icd-path"
sha256sum "$tarball" "$patch_file" "$prefix/lib/libvulkan_radeon.so" "$icd" > "$out/inputs-and-driver.sha256"
meson introspect "$build" --buildoptions > "$out/build-options.json"
printf 'arm=%s\nmesa=%s\n' "$arm" "$(cat "$src/VERSION")" > "$out/completed.txt"
printf 'Driver ready (not activated): VK_DRIVER_FILES=%q\n' "$icd"
