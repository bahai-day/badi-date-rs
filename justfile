set shell := ["bash", "-euo", "pipefail", "-c"]

# List all recipes (default)
@list:
    just --list

# Install the tools the other recipes use
tools:
    cargo binstall -y cargo-rdme cargo-llvm-cov
    cargo rdme install-rust-toolchain-for-intralinks

# Copy the crate's front-page docs (src/lib.rs) into README.md.
# cargo-rdme links each type to the private module it is written in
# (badi_date/badi_date/struct.X.html); docs.rs shows it at the top level
# (badi_date/struct.X.html), so the sed fixes those links.
readme:
    cargo rdme
    sed -i '' -E 's#(https://docs\.rs/badi-date/latest/badi_date/)([a-z_]+/)+((struct|enum|trait|fn|type|constant)\.)#\1\3#g' README.md

check:
    cargo clippy

# Fix lints and format the crate and the clock-regions tool (its own package)
fix:
    cargo clippy --fix --allow-dirty
    cargo fmt
    cargo clippy --fix --allow-dirty --manifest-path tools/clock-regions/Cargo.toml
    cargo fmt --manifest-path tools/clock-regions/Cargo.toml

test:
    cargo test --all-features

# Test coverage: summary here, details in target/llvm-cov/html (needs cargo-llvm-cov)
coverage:
    cargo llvm-cov --all-features --html
    cargo llvm-cov report --summary-only
