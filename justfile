check:
    cargo check

build:
    cargo build

release:
    cargo build --release

test:
    cargo test

run *ARGS:
    cargo run -- {{ARGS}}
