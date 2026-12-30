#!/usr/bin/env bash
# Build one exact revision in a dedicated local checkout. Never reset an existing checkout.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# != 1 || ! "$1" =~ ^[a-z][a-z0-9_]*$ || ! -f "scripts/$1.rev" ]]; then
    echo 'Usage: bash scripts/build-rom.sh core|gen3|crystal|pc16' >&2
    exit 2
fi
profile=$1
rev=$(tr -d '\r\n' < "scripts/$profile.rev")
[[ $rev =~ ^[0-9a-f]{40}$ ]] || { echo "Invalid revision for $profile" >&2; exit 1; }
export PATH="$PWD/.local/rgbds:$PATH"
game=".local/$profile"
mkdir -p .local
source=https://github.com/fellowship-of-the-roms/CrystalShireEngine.git
if [[ $profile == crystal ]]; then
    source=https://github.com/pret/pokecrystal.git
elif [[ $profile == pc16 ]]; then
    source=https://github.com/fellowship-of-the-roms/pokecrystal16.git
fi
if [[ ! -e $game ]]; then
    git init -q "$game"
    git -C "$game" remote add origin "$source"
    git -C "$game" fetch --depth=1 origin "$rev"
    git -C "$game" checkout -q --detach FETCH_HEAD
fi
if [[ ! -d $game/.git || $(git -C "$game" rev-parse HEAD) != "$rev" ]]; then
    echo "Expected $rev in $game. Move the existing checkout aside and retry." >&2
    exit 1
fi
git -C "$game" diff --quiet HEAD -- || { echo "Tracked changes in $game" >&2; exit 1; }
version=$(tr -d '\r\n' < "$game/.rgbds-version")
# PC16's rgbdscheck.asm accepts 1.0.0 or later. Use the CSE toolchain
# for both sides of the comparison.
if [[ $profile == pc16 && $version == 1.0.0 ]]; then
    version=1.0.4
fi
for tool in rgbasm rgbfix rgblink rgbgfx; do
    [[ $("$tool" -V) == "$tool v$version" ]] || { echo "Need $tool v$version" >&2; exit 1; }
done
echo "Building $profile at $rev with RGBDS $version"
make -C "$game" -j"${JOBS:-4}" pokecrystal.gbc
test -s "$game/pokecrystal.gbc"
test -s "$game/pokecrystal.sym"
printf '%s\n' "$rev" > ".local/$profile.rev"
