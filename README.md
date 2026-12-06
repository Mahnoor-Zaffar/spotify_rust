# spotify_rust

A Spotify-style music streaming app — backend and UI in Rust. One axum binary serves the catalog API, audio streaming, server-rendered pages, and the WASM client.

This is a portfolio project: it aims at a complete, working core loop (browse → play → collect → discover), not a feature-parity checklist.

> **Status: pre-M1.** The repo currently holds the plan, stack decisions, and docs. Scaffolding starts at M1 — see [docs/PROGRESS.md](docs/PROGRESS.md).

## Stack

- **API** — axum + tokio + tower
- **Database** — Postgres + sqlx
- **Frontend** — Leptos, SSR + WASM via cargo-leptos
- **Storage** — MinIO locally (S3 API)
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

Nothing runs yet. Once M1 lands, the expected flow is:

```sh
docker compose up -d   # Postgres, MinIO
sqlx migrate run
cargo leptos watch
```

## License

MIT — see [LICENSE](LICENSE).
