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

[working-directory: 'api']
get-migrations-infos:
    sqlx migrate info

[working-directory: 'api']
add-migration name:
    sqlx migrate add -r {{name}}

[working-directory: 'api']
migrate :
    sqlx migrate run

[working-directory: 'api']
revert-last-migration :
    sqlx migrate revert