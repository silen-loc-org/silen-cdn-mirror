export PORT := "8080"
export CDN_HOST := "localhost"


watch:
    watchexec -v --clear -e rs --restart "clear && cargo run"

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
