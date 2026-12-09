# CLAUDE.md

Full-stack Rust web app: an axum server plus a Rust→WebAssembly frontend. No JavaScript toolchain (no npm, no bundler). Keep it that way unless the user asks otherwise.

## Commands

```sh
wasm-pack build frontend --target web --release   # frontend -> frontend/pkg/
cargo run -p server                               # http://127.0.0.1:3000 (ADDR env to change)
cargo test --workspace
```

**Before saying a change is done, all of these must pass:**

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p frontend --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace
wasm-pack build frontend --target web --release
```

For UI changes, also run the server and check the page in a real browser (Playwright/Chromium if available): click through the changed flow and confirm there are no console errors.

## Layout

| Path | What |
|------|------|
| `server/` | axum binary. Routes: `/api/*` JSON, `/pkg/*` wasm bundle, fallback serves `frontend/static/`. |
| `frontend/` | `cdylib` built by `wasm-pack`. `#[wasm_bindgen]` exports are called from `static/index.html`. |
| `frontend/pkg/`, `target/` | Generated. Never edit, never commit. |

## Libraries: use these, don't add alternatives

| Need | Crate |
|------|-------|
| HTTP server, routing, extractors | `axum` 0.8 (path params are `/{param}`, not `/:param`) |
| Async runtime | `tokio` |
| Middleware: static files, CORS, compression, tracing | `tower-http` |
| Serialization | `serde`, `serde_json` |
| Errors | `thiserror` for library/domain error enums; `anyhow` only in `main` and tests |
| Logging | `tracing` + `tracing-subscriber` (not `println!` once the server grows beyond the demo) |
| Database | `sqlx` (Postgres or SQLite) with compile-time-checked `query!` macros and migrations in `migrations/` |
| Config | environment variables read once at startup into a typed struct |
| Browser APIs from wasm | `wasm-bindgen`, `web-sys` (enable only the features you use), `wasm-bindgen-futures` |
| HTTP client in wasm | `web_sys::window().fetch_with_str`, or `gloo-net` if requests become non-trivial |
| Server tests | `tower::ServiceExt::oneshot` against the `Router`, no real socket |
| Wasm tests | `wasm-bindgen-test` |

Ask before adding a dependency not on this list.

### When the UI outgrows hand-written `web-sys`

If the frontend needs components, routing, forms or lots of reactive state, propose migrating to **Leptos** (the standard full-stack Rust choice: axum integration, SSR + hydration, `#[server]` functions that share types between client and server, built with `cargo-leptos`). Don't start it without the user's OK; it changes the build. Notes:
- Leptos APIs changed between releases; follow the docs for the version in `Cargo.lock`, not old tutorials (e.g. `create_signal` → `signal`).
- Its maintainer declared it feature-complete and lightly maintained in May 2026; check current release activity before committing to it.
- Alternatives: Dioxus (also targets desktop/mobile), Yew (older, client-side only).

## Conventions

- **Shared types**: when server and frontend exchange a JSON type, define it once. Once there is more than one, move them to a `shared/` crate used by both (plain `serde` structs, no server-only deps) instead of duplicating, as `Square` currently is.
- **Handlers stay thin**: parse input → call a plain function → return `Json`/status. Business logic in plain functions that are unit-tested without HTTP.
- **Errors**: handlers return `Result<_, AppError>` where `AppError: IntoResponse` maps to a status + JSON body. No `unwrap()`/`expect()` on request paths; they're fine at startup with a message.
- **State**: shared state (DB pool, config) goes in a `#[derive(Clone)] struct AppState` passed with `.with_state()`, not globals.
- **API paths** live under `/api/`. Anything not matched falls through to static files.
- **Wasm**: keep exported functions few and coarse. Return `Result<_, JsValue>` so errors surface in the browser console. Keep the bundle small: no heavy crates in `frontend/` without asking.
- **No `unsafe`.** Don't silence a clippy lint without an `#[allow(...)]` comment saying why.
- **Edition 2021**, stable toolchain pinned in `rust-toolchain.toml`.

## Gotchas

- `wasm-opt` is disabled in `frontend/Cargo.toml` because some environments can't download binaryen. Re-enable it for production builds where possible; it shrinks the bundle a lot.
- `i64` arguments from JavaScript are `BigInt` (`change(15n)` in `index.html`). Use `i32`/`f64` in exports if the JS caller passes plain numbers.
- The server finds the static files via `CARGO_MANIFEST_DIR`. That's fine for development; a deployed binary needs a configurable path (or embedded assets) instead.
- Pico CSS loads from a CDN; the page renders unstyled offline.
