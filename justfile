default:
    @just --list

dev:
    just --parallel frontend-dev backend-dev

frontend-dev:
    npm --prefix client run dev

backend-dev:
    cargo run -p api

build:
    npm --prefix client run build
    cargo build --workspace

test:
    cargo test --workspace

check:
    cargo check --workspace
    npm --prefix client run build

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

clean:
    cargo clean
    rm -rf client/dist

install:
    npm --prefix client install

# Install VS Code extensions from .vscode/extensions.json
install-extensions:
    jq -r '.recommendations[]' .vscode/extensions.json | xargs -L 1 code --install-extension
