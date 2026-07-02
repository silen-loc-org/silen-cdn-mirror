export PORT := "8080"
export CDN_HOST := "localhost"


run:
    cargo run


fmt:
    cargo fmt
    cargo fix --allow-dirty --allow-staged
    cargo clippy --fix --allow-dirty --allow-staged

verify:
    cargo fmt -- --check
    cargo check
    cargo clippy
    cargo test


