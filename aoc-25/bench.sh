#!/usr/bin/env bash
set -euo pipefail

# Loop 1..12, format as two digits, replace occurrences of "01" in the command
for i in $(seq 1 12); do
  idx=$(printf "%02d" "$i")
  cmd="cargo bench -p aoc-25-$idx --bench day$idx > aoc-25/aoc-25-$idx/benches/benchmark_results.txt"
  echo "Running: $cmd"
  eval "$cmd"
done

