# Rust web server + Wasm frontend

- `server/` – [axum](https://github.com/tokio-rs/axum) server. Serves the page, the wasm bundle, and `GET /api/square/{n}` (JSON).
- `frontend/` – Rust compiled to WebAssembly with `wasm-bindgen`. Exports `change(n)`, which the button calls.

## Setup (once)

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

## Build and run

```sh
cd rust
wasm-pack build frontend --target web --release   # -> frontend/pkg/
cargo run -p server                               # -> http://127.0.0.1:3000
```

Set `ADDR=0.0.0.0:8080` to listen elsewhere. After changing the frontend, rerun `wasm-pack build` and reload the page; no server restart needed.
