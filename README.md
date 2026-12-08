# Fullstack blueprint
A sqlx, axum and vuejs template

## Setup
```sh
rustup update
cargo install just
cargo install just-lsp
cargo install sqlx-cli --no-default-features --features postgres
sudo apt install jq
just install-extensions # Only for vscode users

```
Run `source <(just --completions bash)` to have autocompletions for current shell or add it to `~/.bashrc`.

## Test Auth api
Register:
```sh
curl -i -X POST http://localhost:3000/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "username": "foo",
    "email": "foo@example.com",
    "password": "my-secure-password"
  }'

```

Login:
```sh
curl -i -c cookies.txt \
  -X POST http://localhost:3000/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"foo@example.com","password":"my-secure-password"}'
```

Check your identity:
```sh
curl -i -b cookies.txt \
  http://localhost:3000/auth/me
```

Logout:
```sh
curl -i -b cookies.txt \
  -X POST http://localhost:3000/auth/logout
```