#!/usr/bin/env bash
set -euo pipefail
day=$(printf "%02d" "$1")
file="src/bin/$day.rs"
[[ -e $file ]] && { echo "$file already exists"; exit 1; }
sed "s/const DAY: u8 = 0;/const DAY: u8 = $1;/" template.rs > "$file"
touch "inputs/$day.txt"
echo "Created $file and inputs/$day.txt"