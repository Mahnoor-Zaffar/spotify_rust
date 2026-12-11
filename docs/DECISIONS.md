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

## D-005 — Object storage: S3 API (local MinIO)
superseded by D-012 · 2026-12-06
Audio and artwork stored via S3 SDK against a local S3-compatible server.
Why: same code path as any S3 in prod; no local-files-vs-cloud fork.
Rejected: plain disk (couples storage to the host), localstack (heavier).
Note: the S3-API rationale stands; D-012 replaces only the local server choice.

## D-012 — Local object store: RustFS
accepted · 2026-12-06
Use `rustfs/rustfs` in docker-compose for local audio and artwork.
Why: MinIO's public images (`minio/minio`, `quay.io/minio/minio`) no longer allow anonymous pulls; RustFS is S3-compatible, Apache-2.0, and built in Rust, so the `aws-sdk-s3` code path is unchanged.
Rejected: third-party MinIO mirrors (supply-chain risk), LocalStack (heavy), Garage (manual cluster config).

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

## D-011 — M1 ships as the workspace-root package
accepted · 2026-12-06
`Cargo.toml` is both the workspace root and the app package (axum server + Leptos lib); `[workspace]` is left empty so `crates/*` can be added at M2.
Why: cargo-leptos is simplest when one package owns both the server and the WASM library; empty domain/db crates would be dead code.
Rejected: separate `web/` + `crates/api` now — workspace friction and wiring before anything exists.

## D-013 — sqlx runtime-checked queries
accepted · 2026-12-06
Queries use `sqlx::query_as` with an explicit row tuple, not the `query!` macros.
Why: `query!` needs a live database (or committed `.sqlx` offline data) at compile time; CI and a fresh clone stay database-free, and the mapping is type-checked anyway.
Rejected: `query!` + `cargo sqlx prepare` (extra tooling and a CLI to keep in sync for one developer).
Revisit: if column/row drift becomes a real bug source, switch to offline mode.

## D-014 — Session: one HS256 JWT in an HttpOnly cookie
accepted · 2026-12-06
Signup/login issue a 7-day JWT (`sub` = user id) as `session=…; HttpOnly; SameSite=Lax`, verified per request; logout clears it.
Why: the M2 need is "who is calling"; a refresh-token pair buys nothing without token expiry churn or device management.
Rejected: access + refresh pair with rotation (more moving parts, later milestone), server-side session table (extra query + cleanup job).
Revisit: when expiry/forced logout or multiple devices must be handled.

## D-015 — Stay single-crate through M2
supersedes the split timing in D-011 · 2026-12-06
Server code lives in `src/{auth,queries,state}.rs` gated on `ssr`; `src/{api,app,models}.rs` compile for both targets.
Why: `crates/*` would add four manifests and cross-crate `cfg` plumbing with no consumer yet; the `ssr` gate already keeps sqlx/argon2 out of the WASM build.
Rejected: splitting now (churn now, same work later).

## D-016 — Player state lives on the client, server only streams bytes
accepted · 2026-12-06
`src/player.rs` holds queue, index, transport, shuffle/repeat, volume and the
resume playhead in Leptos signals; the server exposes only `GET /api/stream/:id`.
Resume position, volume and shuffle/repeat persist in `localStorage`.
Why: playback is a UI concern; a server-side queue would need a session store and
reconciliation for zero benefit until multi-device sync (M6+).
Rejected: server-owned playback session (extra table, extra round trips, breaks
offline reload), websocket sync between tabs.
Revisit: when playback must continue across devices or tabs.

## D-017 — Stream by proxy with a seeded placeholder tone
accepted · 2026-12-06
`/api/stream/:id` looks up `tracks.audio_key`, asks RustFS for the object and
replays the `Range` header, answering `206` + `Content-Range` (see `src/stream.rs`).
Startup uploads a 20 s WAV tone (`src/storage.rs::tone_wav`) for any seeded track
with no object, so a fresh `docker compose up -d` is immediately playable.
Why: proxying keeps the object store private and makes the app the place where
listening rights are decided (not enforced yet: the M3 catalog is public).
Rejected: presigned/S3 URLs directly from `<audio>` (no authz hook, CORS setup), shipping
real audio in git.
`shortcut:` placeholder audio is a tone at a fraction of the listed duration —
replace with real uploads (or HLS) when licensed audio exists.

## D-018 — Collections live in Postgres, owned by `user_id`; order is a list
accepted · 2026-12-08
Four tables (D-0003 migration `0003_collections.sql`): `playlists`,
`playlist_tracks (playlist_id, track_id, position)`, `liked_tracks`,
`saved_albums`. Every query carries `user_id` in its `where`, so a foreign id
behaves like a missing one; counts are computed with `count(*)`, never stored.
Reordering takes the full ordered id list from the client and rewrites `position`
inside a transaction (one statement per track).
Why: SQLite-style ordered rows keep drag results exact without gap bookkeeping;
ownership in the query removes a separate authorization step from each handler.
Rejected: sparse integer gaps between rows (needs renumbering eventually), a
linked-list `next`/`prev` (painful to read), server-side order merge (client
already knows the final order).
Also: `reorder_playlist` opts into JSON input (`#[server(input = Json)]`) because
url-encoding cannot carry `Vec<Uuid>`; every other function stays url-encoded.
Duplicate tracks in one playlist are ignored (`primary key (playlist_id, track_id)`).

## D-019 — Offset paging for browse, entity search returns three capped lists
accepted · 2026-12-08
Browse fetches `tracks_page(offset, limit)` with `limit = 30` and a fixed
`order by ar.name, al.released_year, al.title, t.track_no`, so page boundaries
never repeat or skip rows while the catalog is static. The page keeps page 0 in
its resource and appended pages in a signal; a sentinel `<div>` is watched by
`IntersectionObserver` (hydrate only) and asks for the next offset while the
scroll approaches it. SSR always renders the first page, so the page has content
before WASM loads.
Why: offset is the smallest thing that works on a 52-row catalog and needs no
cursor encoding; the four-key order is what makes it safe.
Rejected: keyset/cursor paging (more code, no benefit yet), a "Load more" button
(works, but was explicitly not what "infinite scroll" means here).
Search is one server fn returning `SearchResults { artists, albums, tracks }`
with each list capped in SQL (artists/albums 10, tracks 50). Artist and album
pages reuse the existing track/album row components rather than new markup.
Known limits: `shortcut:` the observer is never disconnected (one per document
load); offset paging drifts if rows are written between pages — acceptable for a
read-only catalog, revisit when uploads land (M6+).

## D-020 — Follows are edges, the feed is derived, Discover Weekly is recomputed
accepted · 2026-12-08
Two edge tables: `artist_follows (user_id, artist_id)` and `user_follows
(follower_id, followee_id)` (self-follow rejected by a check constraint and by
the API). `playlists.is_public` gates a read-only `/playlists/:id`; editing stays
on `/library/playlists/:id`, and a private id reads exactly like a missing one.
The activity feed is a `union all` over liked tracks, saved albums and public
playlists of the people you follow, ordered by their timestamps and capped at 50
(`src/queries.rs::feed`). No events table: the collections already are the events,
so there is nothing to keep in sync or backfill.
Why: the feed is correct by construction, and following becomes one insert.
Rejected: an `activity` table written on every like/save/publish (duplicate state,
needs a migration for history), per-type feed endpoints (three round trips),
allowing edits through the public route (a shared link must not mutate).
Discover Weekly (`refresh_discover`) is a full recompute for every user: songs by
artists the user liked or follows, excluding songs already liked and songs in
their own playlists, ranked by likes-for-that-artist + 3 for a follow, 20 tracks.
`src/worker.rs` runs it at startup and then every 7 days; the page only reads
`discover_weekly`. Startup-once also means a demo machine has a mix immediately.
Rejected: on-request computation (a page load would pay for the SQL), incremental
maintenance (nothing here is hot enough), a queue/cron dependency (D-009).
Known limits: `shortcut:` the worker recomputes for every user on one connection
with no backoff; fine for a local demo, revisit with real signup volume.

## D-021 — Generated lyrics, a seed that fills a fresh clone, and a hand-built OpenAPI doc
accepted · 2026-12-08
Lyrics are a nullable `tracks.lyrics` column filled at startup for any track that
has none (`placeholder_lyrics`), the same move as the placeholder audio: the
catalog is synthetic, so the demo needs text, not licensing. The stanza is
deterministic from the title and artist, which also makes it testable.
The demo seed (`seed_demo`) creates `demo@example.com` and `rita@example.com`
(password `hunter2hunter2`), gives the first a playlist, three likes, a saved
album and a followed artist, gives the second a public playlist and a like, and
follows her from the demo account — so `/library`, `/feed` and `/discover` are
populated on a fresh clone. It no-ops once the demo account owns a playlist.
Why: empty pages make the project look unfinished; seeding through the same
`queries` functions the API uses keeps one code path and no duplicate SQL.
Rejected: SQL-only seed (duplicates the query layer), seeding from the UI (a demo
machine must not need clicks), a separate `--seed` binary (another entry point).
Keyboard shortcuts live in one `keydown` listener on `window` (`src/player.rs`),
created once per page load and never removed; it ignores modifier combos and
events whose target is an input, textarea, select or contenteditable. `shortcut:`
a single listener is fine because there is exactly one player bar.
`/docs` and `/api/openapi.json` are one table in `src/openapi.rs`, so the readable
page and the machine document cannot drift; the Leptos server functions are
listed by name because their URLs carry a per-build hash. Rejected: a derive-based
OpenAPI crate (it cannot see `#[server]` functions, so it would document the wrong
surface and add dependencies for three routes).
Known limits: lyrics are a single stanza, not timed; the service worker is
network-first and caches only same-origin GETs (never `/api/`), so nothing is
precached beyond `/` and the manifest.

## D-022 — The app ships as a container, behind a compose profile
accepted · 2026-12-08
`Dockerfile` is two stages: `rust:1-bookworm` installs `wasm32-unknown-unknown`
and `cargo-leptos`, runs `cargo leptos build --release`; `debian:bookworm-slim`
keeps only the binary and `target/site` (cargo-leptos copies the hashed wasm/js
into `site/pkg`). Runtime config is env only — `LEPTOS_SITE_ROOT`,
`LEPTOS_SITE_PKG_DIR`, `LEPTOS_SITE_ADDR` — because `get_configuration(None)`
reads those and has no Cargo metadata to fall back on outside the source tree.
In compose the app reaches `postgres:5432` and `rustfs:9000` by service name, so
the `localhost:5433` default in `AppState::init` is overridden, not changed.
The service sits behind `profiles: ["full"]`: `docker compose up -d` stays
infra-only in a couple of seconds and local dev keeps 3000 for
`cargo leptos watch`. `docker compose --profile full up -d --build` runs the
whole thing.
Why: "runs locally via docker-compose" should be true without a toolchain, and
the profile keeps the fast path fast.
Rejected: building the app in the default profile (every `up` would fight the dev
server for 3000 and pay the wasm build), `cargo leptos serve` inside the runtime
image (keeps the toolchain and the source tree in the image), serving `site/` with
a separate nginx (a second process to configure for no gain).
Known limits: the image is ~deb-based and the first build is minutes (wasm + LTO);
`JWT_SECRET` in compose is the dev value, which is fine locally and must be
replaced before any real deployment.

## D-023 — Android ships as a Tauri shell, not a native port
accepted · 2026-12-10
The app is server-rendered: pages need axum, data needs Postgres and RustFS. An
APK therefore cannot contain it. `android/` is a Tauri 2 WebView whose bundled
frontend is one launcher page (`android/dist/index.html`): it stores the server
URL in `localStorage`, validates it, and navigates the same WebView there. No IPC,
no plugins, one capability granting `core:default` to the window. The shell crate
is its own workspace (`android/src-tauri/Cargo.toml` has an empty `[workspace]`),
so the root Leptos package stays the only member of the main workspace.
Debug APKs allow cleartext HTTP (`usesCleartextTraffic` is a Tauri template
placeholder, true for debug, false for release), which is what makes a laptop on
the same Wi-Fi usable as the backend; release builds require HTTPS.
Why: it keeps the Rust-only identity (Tauri, not Kotlin), produces a real
sideloadable `.apk`, and needs no rewrite of any server function.
Rejected: a Kotlin WebView wrapper (breaks the all-Rust claim for ~40 lines),
porting the backend to SQLite on device (every `#[server]` fn would need a second
implementation), a PWA-only answer (Android requires HTTPS for the install prompt,
so it could not point at a LAN server).
Known limits: the APK is a shell for a server — offline it shows the launcher, not
a catalog; the URL is entered once (changeable via the button); debug builds are
debug-signed and ~128 MB, so this is a demo installer, not a store build.

## D-024 — Generated audio per track, HLS stays deferred
accepted · 2026-12-11
Every seeded track used to stream the same 20-second 8 kHz tone while its catalog
entry claimed 2:38–5:31, so the progress bar, the duration label and the resume
position were all lying. `storage::track_wav(duration_ms, seed)` now synthesises
an 8-bit mono WAV that lasts exactly the track's `duration_ms`: a minor-pentatonic
walk over a slow root, half a second of fade at the end, pitch derived from a hash
of the object key so a track always sounds the same. `state::seed_audio` uploads it
when the object is missing or its size does not match the expected length, which
also replaces the old 20-second objects in an existing bucket.
Why: the visible bug was duration, not codec. The existing `/api/stream/:id`
Range proxy already seeks and resumes correctly, so one generated file per track
fixes playback end to end with no new runtime dependency.
Rejected: ffmpeg + HLS now — Chrome and the Android WebView have no native HLS,
so it needs hls.js vendored into the WASM client plus a transcode step for no
visible gain on a single-bitrate LAN server. ffmpeg would also become a runtime
dependency of the seeding path (and of the container) just to encode tones.
Also rejected: shortening the catalog durations to 20 seconds — that hides the
mismatch instead of fixing it.
Known limits: the audio is still synthetic and 8 bit, so it sounds like a demo;
the object keys end in `.mp3` while the bodies are WAV (the `Content-Type` the
stream proxy returns is what browsers use). When licensed media arrives, upload
real files under the same keys, then add HLS with hls.js if adaptive streaming
is ever wanted.

## D-025 — Generated SVG cover art, keyed by id
accepted · 2026-12-11
Every page was text only: the catalog had no artwork column and no image assets,
so browse, album, artist, library and the player bar had nothing to show. The
seeded catalog cannot ship licensed covers, so `GET /api/cover/{id}` returns an
SVG drawn from a hash of the id (hue pair, three translucent circles on a
gradient). `src/cover.rs` validates the id, sets `image/svg+xml` and a one-year
immutable cache; the client points an `<img class="cover">` at an album id (track
rows, album header, saved albums), an artist id (artist header, followed artists)
or the track's album id (player bar).

Consequence: `models::Track` gained `album_id` so the player bar can show the
album's art instead of the track's own, which would have produced a different
picture on the album page and in the bar. All seven track queries select `al.id`.

Why not files on disk or a CSS gradient: the SVG route needs no storage, no build
assets and no new dependency, and one id keeps art stable across reloads. Why not
a real image crate: the pictures are abstract placeholders; 500 bytes of SVG
beats encoding a PNG at startup.

Known limits: the art is abstract and identical for the same id forever; album
rows on browse/search, plus the album and artist headers, library rows and the
player bar show it, while individual track rows stay text (the album header
already carries the art). When licensed art arrives, add an `artwork_url` column
and prefer it in the same `<img>` sources.

## D-026 — Router tests against a lazy pool, content type fixed
accepted · 2026-12-11
The test suite covered pure functions (WAV bytes, JWT, password hashing, playlist
move) but nothing exercised the axum router: a broken route table, a handler that
panicked before touching the database, or a wrong response header would only show
up in a browser. `src/server.rs` now owns router assembly (`router(state)`), so
`main` and the tests build the same router. Five `#[tokio::test]` cases drive it
with `tower::ServiceExt::oneshot`: health, the OpenAPI document, the `/docs` page,
the cover route (including a rejected id and a repeat request), and
`/api/stream/nope` returning 400 from the UUID extractor.

Why a lazy pool: `AppState::for_tests` uses `PgPoolOptions::connect_lazy`, which
never dials, and `Storage::connect`, which only builds a client. The tested routes
therefore need no Postgres and no RustFS, so CI stays dependency-free. Rejected:
starting a database in CI for five routes — the SQL-backed routes (login cookie,
Range streaming) still need a live stack and are not covered.

The OpenAPI handler returned `String`, which axum serves as `text/plain`; the
test caught it and `spec()` now returns `application/json`. That is a real fix,
not a test-only tweak.

Known limit: server functions, SQL and auth cookies are still untested. When that
matters, add a CI Postgres service and drive `login` -> cookie -> `session_user`
through the same router.

## D-027 — CI runs Postgres and RustFS for the router tests
accepted · 2026-12-12
D-026 left server functions, auth cookies and Range streaming untested. Those
need real SQL and real object storage, so the CI job now starts a
`postgres:17-alpine` service (host 5433, same as compose) and a `rustfs/rustfs`
container on 9000 with the compose credentials, and exports `DATABASE_URL` plus
the `S3_*` variables. `AppState::for_integration` connects, runs migrations and
returns `None` when `DATABASE_URL` is unset, so `cargo test` on a laptop without
the stack skips those two tests instead of failing; CI cannot skip because the
job sets the variable and the RustFS step waits on `/health/ready`.

The tests call server functions the way the browser does: `crate::api::Login::PATH`
(`ServerFn::PATH`, which includes the per-build hash) with a url-encoded body.
`login` returns `Set-Cookie: session=…`; passing that cookie to
`SessionUser::PATH` returns the same account, and no cookie returns `null`.
Streaming inserts one track row pointing at an uploaded 1 s WAV, then checks
`206` + `Content-Range: bytes 100-199/<len>`, the exact 100 body bytes, the full
`200` body, and `404` for an unknown id. Both tests delete their rows afterwards.

Rejected: asserting `502`/`404` for streaming without storage — it would have
tested the failure path and missed the Range logic, which is the part that can
silently corrupt seeking. Rejected: seeding the full catalog in CI — `AppState::init`
would upload 52 WAVs (~95 MB) for a test that needs one object.

Known limits: the tests share one database and assume the seeded catalog exists
(migration 0002), so they are not isolated from each other beyond unique ids; the
uploaded objects are left behind in the bucket (ephemeral in CI, ~8 KB locally).
