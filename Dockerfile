# Two stages: build the SSR binary plus the WASM bundle, then run them from a
# slim image with no toolchain. Build takes a few minutes (wasm + LTO), which is
# why plain `docker compose up -d` still leaves the app to `cargo leptos watch`.
FROM rust:1-bookworm AS build
WORKDIR /app

RUN rustup target add wasm32-unknown-unknown \
    && cargo install cargo-leptos --locked

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY style ./style
COPY public ./public
COPY migrations ./migrations

RUN cargo leptos build --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=build /app/target/release/spotify_rust ./spotify_rust
# cargo-leptos copies the hashed wasm/js bundle into `site/pkg`.
COPY --from=build /app/target/site ./site

ENV LEPTOS_SITE_ROOT=/app/site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:3000

EXPOSE 3000
CMD ["./spotify_rust"]
