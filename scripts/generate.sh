#!/usr/bin/env bash
# Gera o código a partir da especificação e formata.
set -euo pipefail
cd "$(dirname "$0")/.."
bun scripts/generate.ts
bash scripts/cargo.sh fmt
