#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
status=docs/STATUS.md
status_tmp="$(mktemp "${status}.tmp.XXXXXX")"
trap 'rm -f "$status_tmp"' EXIT
{
  printf '# Status StatForge\n\n'
  printf '> Dibuat otomatis oleh `scripts/status.sh` pada %s UTC. Nilai yang tak tersedia ditandai eksplisit.\n\n' "$(date -u +%F)"
  printf '| Area | Bukti progres |\n|---|---|\n'
  for agent in core app platform; do
    file="docs/progress/${agent}.md"
    if [[ -f "$file" ]]; then
      printf '| %s | [`%s`](progress/%s.md) |\n' "${agent^^}" "$file" "$agent"
    else
      printf '| %s | Belum ada `docs/progress/%s.md` |\n' "${agent^^}" "$agent"
    fi
  done
  printf '\n## Ringkasan per area\n\n'
  for agent in core app platform; do
    file="docs/progress/${agent}.md"
    printf '### %s\n\n' "${agent^^}"
    if [[ -f "$file" ]]; then cat "$file"; else printf 'Belum ada progres terdokumentasi untuk area ini.\n'; fi
    printf '\n'
  done
  printf '## Katalog metode\n\n'
  if [[ -n "${STATFORGE_CATALOG_JSON:-}" ]]; then
    python3 scripts/count_methods.py "$STATFORGE_CATALOG_JSON"
  elif [[ -f rust-core/stat-ffi/Cargo.toml ]]; then
    printf 'Crate mesin ditemukan, tetapi belum ada katalog JSON `list_methods()` yang diberikan melalui `STATFORGE_CATALOG_JSON`; hitungan implemented/planned belum tersedia.\n'
  else
    printf 'Belum tersedia: mesin dan katalog metode belum ada.\n'
  fi
  printf '\n## Oracle\n\n'
  if [[ -f qa/oracle-harness/report.md ]]; then cat qa/oracle-harness/report.md; else printf 'Belum ada laporan oracle.\n'; fi
  printf '\n## Isu terbuka per label\n\n'
  if command -v gh >/dev/null 2>&1 && gh auth status >/dev/null 2>&1; then
    for label in for:core for:app for:platform; do
      count="$(gh issue list --state open --label "$label" --json number --jq 'length' 2>/dev/null || true)"
      if [[ "$count" =~ ^[0-9]+$ ]]; then printf -- '- `%s`: %s\n' "$label" "$count"; else printf -- '- `%s`: tidak dapat dihitung (label/repo tidak tersedia)\n' "$label"; fi
    done
  else
    printf 'Tidak dihitung: GitHub CLI tidak terautentikasi.\n'
  fi
} > "$status_tmp"
mv "$status_tmp" "$status"
trap - EXIT
printf 'Updated %s\n' "$status"
