set shell := ["bash", "-euo", "pipefail", "-c"]

# List all recipes (default)
@list:
    just --list

check:
    cargo clippy

fix:
    cargo clippy --fix --allow-dirty

# Test coverage: summary here, details in target/llvm-cov/html (needs cargo-llvm-cov)
coverage:
    cargo llvm-cov --html
    cargo llvm-cov report --summary-only
