#!/usr/bin/env bash
# No disk device, installation or network policy is changed by this script.
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/.." && pwd -P)
if [[ $# != 1 ]]; then
  printf 'Usage: %s /new/path/for/archiso-source\n' "$0" >&2
  exit 2
fi
command -v cargo >/dev/null
command -v realpath >/dev/null
[[ "$(uname -m)" == x86_64 ]] || { echo 'Keryx live image currently targets x86_64.' >&2; exit 1; }
dest=$(realpath -m -- "$1")
[[ ! -e $dest && ! -L $dest ]] || { echo 'Destination must not exist.' >&2; exit 1; }
case "$dest" in /dev/*|/sys/*|/proc/*|/run/*|"$root"/desktop/*|"$root"/crates/*) exit 2;; esac
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$root/target"}
for crate in metrics notify shell; do
  cargo test --locked --manifest-path "$root/crates/$crate/Cargo.toml"
  cargo build --release --locked --manifest-path "$root/crates/$crate/Cargo.toml"
done
mkdir -p -- "$(dirname -- "$dest")"
cp -a -- "$root/desktop/archiso" "$dest"
for crate in metrics notify shell; do
  install -m 755 -- "$CARGO_TARGET_DIR/release/keryx-$crate" "$dest/overlay/usr/local/bin/keryx-$crate"
done
"$dest/build.sh" --check
printf 'Staged source: %s\nNo ISO was built and no disk was written.\n' "$dest"
