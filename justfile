default:
    just ci

ci:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    cargo test --workspace --locked
    cargo test -p dcc-renderer-cli --no-default-features --locked
    cargo build --workspace --release --locked
