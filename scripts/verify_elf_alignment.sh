#!/usr/bin/env bash
# Verify every ELF shared object in supplied .so files or APKs uses LOAD alignment >= 16 KiB.
set -euo pipefail
if [[ $# -eq 0 ]]; then
  echo "Usage: $0 <library.so|application.apk> [...]" >&2
  exit 2
fi
readelf_bin="${READELF:-}"
if [[ -z "$readelf_bin" ]]; then
  readelf_bin="$(command -v llvm-readelf || command -v readelf || true)"
fi
if [[ -z "$readelf_bin" ]]; then
  echo "ERROR: readelf or llvm-readelf is required" >&2
  exit 2
fi
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
found=0
failed=0
verify_so() {
  local so="$1" output align_hex align failed_before="$failed"
  output="$("$readelf_bin" -lW "$so" 2>&1)" || { echo "ERROR: cannot read ELF: $so"; echo "$output"; failed=1; return; }
  local loads
  loads="$(awk '$1 == "LOAD" {print $NF}' <<< "$output")"
  if [[ -z "$loads" ]]; then echo "ERROR: no LOAD segments in $so"; failed=1; return; fi
  while IFS= read -r align_hex; do
    [[ -n "$align_hex" ]] || continue
    align=$((align_hex))
    if (( align < 16384 )); then
      printf 'FAIL: %s has LOAD alignment %s (< 0x4000)\n' "$so" "$align_hex"
      failed=1
    fi
  done <<< "$loads"
  if [[ "$failed" -eq "$failed_before" ]]; then printf 'PASS: %s LOAD segments are 16 KiB aligned\n' "$so"; fi
}
for input in "$@"; do
  if [[ "$input" == *.apk ]]; then
    command -v unzip >/dev/null || { echo "ERROR: unzip is required for APK inputs" >&2; exit 2; }
    while IFS= read -r member; do
      [[ "$member" == *.so ]] || continue
      found=$((found+1))
      out="$tmp/${found}.so"
      unzip -p "$input" "$member" > "$out"
      verify_so "$out"
    done < <(unzip -Z1 "$input")
  elif [[ -f "$input" && "$input" == *.so ]]; then
    found=$((found+1)); verify_so "$input"
  else
    echo "ERROR: not an existing .so or .apk: $input" >&2
    failed=1
  fi
done
if (( found == 0 )); then echo "ERROR: no shared libraries found in inputs" >&2; exit 1; fi
exit "$failed"
