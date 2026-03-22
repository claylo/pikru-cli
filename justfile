check:
    cargo check

build:
    cargo build

release:
    cargo build --release

test:
    cargo test

install: release
    mkdir -p ~/.local/bin
    cp target/release/pikru-cli ~/.local/bin/pikru
    @echo "installed pikru to ~/.local/bin/pikru"

run *ARGS:
    cargo run -- {{ARGS}}
