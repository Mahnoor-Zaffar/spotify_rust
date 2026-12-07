-- Lyrics (M7). Placeholder text is filled at startup for every track that has
-- none, mirroring the placeholder audio: the catalog is synthetic.
alter table tracks add column lyrics text;
