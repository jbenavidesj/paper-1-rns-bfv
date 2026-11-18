#!/usr/bin/env bash
set -euo pipefail
cargo fmt --all
cargo test --release --lib
cargo clippy --all-targets --all-features
cargo bench --bench bfv_n8192 --bench asymred
