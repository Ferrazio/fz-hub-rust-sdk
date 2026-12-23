#!/usr/bin/env bash
# Roda o cargo num contêiner limitado a 4 núcleos e 6 GB.
# Uso: bash scripts/cargo.sh test --features pay
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
image=localhost/fz-hub-rust-sdk-dev
podman image exists "$image" || podman build --cpu-quota 400000 --memory 6g -t "$image" - <<'EOF'
FROM docker.io/library/rust:1.97.1-slim-trixie
RUN apt-get update && apt-get install -y --no-install-recommends libssl-dev pkg-config && rm -rf /var/lib/apt/lists/*
RUN rustup component add rustfmt clippy
EOF
mkdir -p "$root/.cache/cargo"
exec podman run --rm --cpus 4 --memory 6g --memory-swap 6g --cpu-shares 256 \
  -e CARGO_HOME=/cargo -e CARGO_TERM_COLOR=never -e CARGO_BUILD_JOBS="${JOBS:-4}" ${RUSTDOCFLAGS:+-e RUSTDOCFLAGS} \
  -v "$root/.cache/cargo:/cargo" -v "$root:/sdk" -w /sdk "$image" cargo "$@"
