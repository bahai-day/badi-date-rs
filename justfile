set shell := ["bash", "-euo", "pipefail", "-c"]

# List all recipes (default)
@list:
    just --list

# Install the tools the other recipes use
tools: (binstall 'cargo-rdme') (binstall 'cargo-llvm-cov') (binstall 'rumdl')
    cargo rdme install-rust-toolchain-for-intralinks

# Install a cargo tool only if its binary is missing.
[private]
[script]
binstall crate bin=crate:
    if ! command -v cargo-binstall >/dev/null; then
        curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
    fi
    which {{bin}} 1>/dev/null || cargo binstall -y {{crate}}

# Copy the crate's front-page docs (src/lib.rs) into README.md.
# cargo-rdme links each type to the private module it is written in
# (badi_date/badi_date/struct.X.html); docs.rs shows it at the top level
# (badi_date/struct.X.html), so the sed fixes those links.
readme:
    cargo rdme
    sed -i '' -E 's#(https://docs\.rs/badi-date/latest/badi_date/)([a-z_]+/)+((struct|enum|trait|fn|type|constant)\.)#\1\3#g' README.md

# Lint the code, the Markdown files, and the links in the crate docs
check:
    cargo clippy
    rumdl check .
    RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc --all-features --no-deps

# Fix lints and format the crate, the clock-regions tool (its own package)
# and the Markdown files
fix:
    cargo clippy --fix --allow-dirty
    cargo fmt
    cargo clippy --fix --allow-dirty --manifest-path tools/clock-regions/Cargo.toml
    cargo fmt --manifest-path tools/clock-regions/Cargo.toml
    rumdl fmt .

test:
    cargo test --all-features

# Test coverage: summary here, details in target/llvm-cov/html (needs cargo-llvm-cov)
coverage:
    cargo llvm-cov --all-features --html
    cargo llvm-cov report --summary-only
