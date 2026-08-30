#!/bin/sh
set -eu

repository_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
target_name=${1:-$(rustc -vV | sed -n 's/^host: //p')}
output_dir="$repository_root/build/release/$target_name"

mkdir -p "$output_dir"
cargo build --manifest-path "$repository_root/compiler/Cargo.toml" --release --locked
cp "$repository_root/compiler/target/release/ketline" "$output_dir/ketline"
"$output_dir/ketline" version --json > "$output_dir/version.json"
shasum -a 256 "$output_dir/ketline" > "$output_dir/SHA256SUMS"
tar -C "$output_dir" -czf "$repository_root/build/ketline-1.1.0-$target_name.tar.gz" \
  ketline version.json SHA256SUMS
