-- Catalog: users, artists, albums, tracks.
-- ids are UUIDs so the API can hand them straight to the client; created_at
-- stays server-side. Audio objects live in RustFS keyed by audio_key (M3).

create table users (
    id uuid primary key default gen_random_uuid(),
    email text not null unique,
    password_hash text not null,
    display_name text not null,
    created_at timestamptz not null default now()
);

create table artists (
    id uuid primary key default gen_random_uuid(),
    name text not null unique
);

create table albums (
    id uuid primary key default gen_random_uuid(),
    artist_id uuid not null references artists (id) on delete cascade,
    title text not null,
    released_year int not null
);

create table tracks (
    id uuid primary key default gen_random_uuid(),
    album_id uuid not null references albums (id) on delete cascade,
    artist_id uuid not null references artists (id) on delete cascade,
    title text not null,
    duration_ms int not null check (duration_ms > 0),
    track_no int not null,
    audio_key text not null,
    play_count bigint not null default 0
);

create index albums_artist_idx on albums (artist_id);
create index tracks_album_idx on tracks (album_id);
create index tracks_artist_idx on tracks (artist_id);
create index tracks_title_idx on tracks (lower(title));
