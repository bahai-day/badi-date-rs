set shell := ["bash", "-euo", "pipefail", "-c"]

# List all recipes (default)
@list:
    just --list

check:
    cargo clippy

fix:
    cargo clippy --fix --allow-dirty
