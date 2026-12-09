#!/usr/bin/env bash
# Fast dev loop:
#   - axum server on :3000, restarted by watchexec when server/ changes
#   - trunk on :8080: rebuilds the wasm on save and reloads the browser;
#     /api/* is proxied to the server
# Open http://127.0.0.1:8080
# Needs: cargo install --locked trunk watchexec-cli
set -euo pipefail
cd "$(dirname "$0")"
trap 'kill 0' EXIT
watchexec --restart --watch server --exts rs,toml -- cargo run -p server &
(cd frontend && trunk serve) &
wait
