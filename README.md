# spotify_rust

A Spotify-style music streaming app — backend and UI in Rust. One axum binary serves the catalog API, audio streaming, server-rendered pages, and the WASM client.

This is a portfolio project: it aims at a complete, working core loop (browse → play → collect → discover), not a feature-parity checklist.

> **Status: M1 complete.** The app builds and runs locally: Leptos SSR + hydration, `/health`, and Postgres + RustFS via docker-compose. Next is M2 (catalog + auth) — see [docs/PROGRESS.md](docs/PROGRESS.md).

## Stack

- **API** — axum + tokio + tower
- **Database** — Postgres + sqlx
- **Frontend** — Leptos, SSR + WASM via cargo-leptos
- **Storage** — RustFS locally (S3 API)
- **Auth** — argon2 + JWT
- **Audio** — HTTP Range streaming; HLS later

Rationale and rejected alternatives for each choice live in [docs/DECISIONS.md](docs/DECISIONS.md).

## Roadmap

Seven milestones, each independently shippable: runs → catalog → play → collect → pages → social & recommendations → polish. Exit criteria and current status are tracked in [docs/PROGRESS.md](docs/PROGRESS.md).

## Documentation

- [docs/PROGRESS.md](docs/PROGRESS.md) — what is done, what is next, dated log.
- [docs/DECISIONS.md](docs/DECISIONS.md) — architecture decisions and why.
- [AGENTS.md](AGENTS.md) — how AI agents work in this repo (and the doc protocol that keeps the above current).

## Getting started

```sh
docker compose up -d      # Postgres + RustFS (S3 API)
cargo leptos watch        # dev server at http://127.0.0.1:3000, /health
```

Requires rustup (stable + `wasm32-unknown-unknown`) and `cargo-leptos`. On this machine `~/.cargo/bin` is added to `~/.zshrc`; non-interactive shells should `export PATH="$HOME/.cargo/bin:$PATH"` first.

## License

MIT — see [LICENSE](LICENSE).
