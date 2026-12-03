default: lint test install

install:
    cargo install --locked --path .

test:
    cargo test

lint:
    cargo clippy --all-targets -- -D warnings
