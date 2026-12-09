# Build: compile the wasm frontend with trunk and the server with cargo.
FROM rust:1-bookworm AS build
RUN rustup target add wasm32-unknown-unknown \
 && cargo install --locked trunk wasm-bindgen-cli@0.2.130
WORKDIR /app
COPY . .
RUN cd frontend && trunk build --release \
 && cargo build --release -p server

# Run: just the server binary and the static frontend.
FROM debian:bookworm-slim
RUN useradd --system app
COPY --from=build /app/target/release/server /usr/local/bin/server
COPY --from=build /app/frontend/dist /srv/dist
ENV STATIC_DIR=/srv/dist PORT=8080
USER app
EXPOSE 8080
CMD ["server"]
