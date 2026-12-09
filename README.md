# rust-web-app

A small full-stack web app written entirely in Rust:

- **`server/`**: an [axum](https://github.com/tokio-rs/axum) web server. It serves the built frontend and a JSON API.
- **`frontend/`**: Rust compiled to WebAssembly with [`wasm-bindgen`](https://github.com/rustwasm/wasm-bindgen) and `web-sys`, built by [Trunk](https://trunkrs.dev). It runs in the browser and calls the API.

Click the button and the heading alternates between a value the server computed (`GET /api/square/15` → `225`) and text produced by the wasm code.

## Setup (once)

```sh
cargo install --locked trunk watchexec-cli
```

`rust-toolchain.toml` installs the `wasm32-unknown-unknown` target, `rustfmt` and `clippy` automatically.

## Develop: `./dev.sh`

Open **http://127.0.0.1:8080**. Then:

| You edit | What happens | Time (measured, small app) |
|---|---|---|
| `frontend/index.html` | Trunk rebuilds, browser reloads | ~0.4 s |
| `frontend/src/*.rs` | Trunk recompiles the wasm, browser reloads | ~1.6 s |
| `server/src/*.rs` | watchexec restarts the server; `/api` answers with the new code | ~0.7 s |

How it works: `trunk serve` (port 8080) watches `frontend/`, rebuilds incrementally and pushes a reload to the browser over a websocket. It proxies `/api/*` to the axum server on port 3000, which `watchexec` restarts when `server/` changes.

## Production build

```sh
(cd frontend && trunk build --release)   # -> frontend/dist/
cargo run --release -p server            # serves frontend/dist on http://127.0.0.1:3000
```

Server environment variables:

| Variable | Default | Meaning |
|---|---|---|
| `PORT` | – | If set, listen on `0.0.0.0:$PORT` (hosting platforms set this) |
| `ADDR` | `127.0.0.1:3000` | Listen address when `PORT` is not set |
| `STATIC_DIR` | `frontend/dist` | Built frontend to serve |

## Deploy (free): Render

The `Dockerfile` builds frontend and server into one small image; `render.yaml` describes a free Render web service.

1. Sign in at [render.com](https://render.com) with GitHub (free web services normally need no card; check Render's pricing page).
2. **New → Blueprint**, pick this repository, **Apply**.
3. The first build takes ~10 min (compiling Trunk and the app); later pushes to the default branch redeploy automatically.

Free instances sleep after 15 minutes without traffic; the next request wakes them in about a minute. `/health` returns `ok` for the health check.

Any other Docker host works too: `docker build -t rust-web-app . && docker run -p 8080:8080 rust-web-app`.

## Layout

```
Cargo.toml              workspace (+ faster dev-build profile)
server/src/main.rs      axum: /api/*, /health, static files from STATIC_DIR
frontend/index.html     page; Trunk builds the wasm from it
frontend/src/main.rs    wasm code: wires the button, calls the API
frontend/Trunk.toml     dev server port, /api proxy, wasm-bindgen version
dev.sh                  dev loop (trunk serve + watchexec)
Dockerfile, render.yaml deployment
```

## API

| Method | Path               | Response                         |
|--------|--------------------|----------------------------------|
| GET    | `/api/square/{n}`  | `{"input": n, "result": n * n}`  |
| GET    | `/health`          | `ok`                             |

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p frontend --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
(cd frontend && trunk build --release)
```

See [`CLAUDE.md`](CLAUDE.md) for conventions, chosen libraries, and how the app is meant to grow.
