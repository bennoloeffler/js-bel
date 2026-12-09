# rust-web-app

A small full-stack web app written entirely in Rust:

- **`server/`**: an [axum](https://github.com/tokio-rs/axum) web server. It serves the page, the WebAssembly bundle, and a JSON API.
- **`frontend/`**: Rust compiled to WebAssembly with [`wasm-bindgen`](https://github.com/rustwasm/wasm-bindgen) and `web-sys`. It runs in the browser and calls the API.

Click the button and the heading alternates between a value the server computed (`GET /api/square/15` → `225`) and text produced by the wasm code.

## Requirements

- Rust (stable). `rust-toolchain.toml` installs the `wasm32-unknown-unknown` target, `rustfmt` and `clippy` automatically.
- [`wasm-pack`](https://github.com/drager/wasm-pack): `cargo install wasm-pack`

## Run

```sh
wasm-pack build frontend --target web --release   # builds frontend/pkg/
cargo run -p server                               # http://127.0.0.1:3000
```

Set `ADDR=0.0.0.0:8080` to listen on another address. After a frontend change, rerun `wasm-pack build` and reload the page; the server doesn't need a restart.

## Layout

```
Cargo.toml              workspace
server/src/main.rs      axum routes: /api/*, /pkg/* (wasm), static files
frontend/src/lib.rs     wasm code, exports change(n)
frontend/static/        index.html, favicon.png
frontend/pkg/           wasm-pack output (generated, not committed)
```

## API

| Method | Path               | Response                         |
|--------|--------------------|----------------------------------|
| GET    | `/api/square/{n}`  | `{"input": n, "result": n * n}`  |

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p frontend --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
```

See [`CLAUDE.md`](CLAUDE.md) for conventions, chosen libraries, and how the app is meant to grow.
