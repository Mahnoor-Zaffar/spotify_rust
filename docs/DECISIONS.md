# Decisions

Append-only. Highest number wins; never delete — mark `Superseded by D-0xx`.

Entry format: title, `status · date`, one line of context, decision, why, rejected alternatives.

## D-001 — Backend: Rust + axum
accepted · 2026-12-06
Single axum binary serves REST, streaming, SSR HTML, and WASM assets.
Why: whole-stack Rust goal; axum + tower ecosystem is the least friction.
Rejected: Actix (no gain here), Node/Go (breaks the premise).

## D-002 — Database: Postgres + sqlx
accepted · 2026-12-06
Relational schema for catalog, playlists, social, plays.
Why: catalog and social graphs are relational; sqlx checks queries at compile time.
Rejected: ORM (Diesel/SeaORM) — hides SQL we want to show; SQLite (weaker concurrency).

## D-003 — Frontend: Leptos SSR + WASM
accepted · 2026-12-06
Leptos app built with cargo-leptos, hydrated on the client.
Why: keeps the "all in Rust" claim true and is the differentiator for a portfolio project.
Rejected: React/TS (faster but backend-only Rust), Dioxus (weaker SSR story today), Tauri-only (no shareable link).

## D-004 — Audio: HTTP Range streaming
accepted · 2026-12-06
Serve stored audio files with Range requests; `<audio>` seeks natively.
Why: smallest correct solution; no transcode pipeline to babysit in v1.
Rejected: HLS/ffmpeg from day one — revisit if multi-bitrate or DRM-like behavior is needed.

## D-005 — Object storage: MinIO (S3 API)
accepted · 2026-12-06
Audio and artwork stored via S3 SDK against MinIO locally.
Why: same code path as any S3 in prod; no local-files-vs-cloud fork.
Rejected: plain disk (couples storage to the host), localstack (heavier).

## D-006 — One service layer behind REST and server functions
accepted · 2026-12-06
Leptos `#[server]` functions and `/api/*` routes both call `crates/domain` services in-process.
Why: no HTTP self-calls, no duplicated logic, REST still available for Swagger and streaming.
Rejected: UI talks to its own REST API (loopback latency, double serialization).

## D-007 — Scope: shipped core loop
accepted · 2026-12-06
Build catalog → auth → play → collect → pages → social/recs → polish, each shippable.
Why: "all Spotify features" is a multi-month checklist; a complete core loop demos better.
Rejected: feature-parity checklist (half-built screens), backend-only (weaker demo).

## D-008 — Seed catalog: royalty-free audio
accepted · 2026-12-06
~50 tracks from Free Music Archive / Pixabay / Jamendo with metadata, loaded by `crates/seed`.
Why: real licensing is impossible; CC audio keeps the demo legal and reproducible.
Rejected: scraping Spotify (against ToS, no audio), user-uploaded only (empty on first run).

## D-009 — Defer Redis, Meilisearch, Stripe, email
accepted · 2026-12-06
Not wired in until a milestone needs them: Redis at M6 (rate limit, rec cache), search stays Postgres `tsvector`, payments skipped, auth emails print to server log.
Why: every extra service is setup cost before it earns its place.
Rejected: wiring the full stack up front "for later" — dead config.

## D-010 — Docs system: AGENTS.md + two append-only files
accepted · 2026-12-06
`AGENTS.md` holds the protocol and stack; `docs/PROGRESS.md` tracks status + dated log; this file records decisions.
Why: markdown that an agent auto-loads needs no tooling and cannot rot; two files cover "what" and "why".
Rejected: ADR-per-decision folder (heavy for one person), wiki/external notes (not in the repo).
