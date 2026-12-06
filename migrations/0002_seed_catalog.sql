-- Seed catalog: 12 artists, 14 albums, 52 tracks (invented, royalty-free in spirit).
-- Audio objects themselves are uploaded in M3; audio_key is the future RustFS key.

insert into artists (name) values
('Nova Kestrel'),
('The Ember Letters'),
('Ivo Marsh Trio'),
('Halcyon Drift'),
('Mira Solace'),
('Copper Vale'),
('Ocean Bed Choir'),
('Junipar'),
('Sable & the Quiet'),
('Atlas in Reverse'),
('Lumen Park'),
('Perpetual Wednesday');

insert into albums (artist_id, title, released_year)
select ar.id, v.title, v.year
from (values
  ('Nova Kestrel', 'Harbour Lights', 2021),
  ('Nova Kestrel', 'Night Ferries', 2023),
  ('The Ember Letters', 'Slow Cartography', 2020),
  ('Ivo Marsh Trio', 'Room Tone', 2019),
  ('Halcyon Drift', 'Neon Meridian', 2022),
  ('Halcyon Drift', 'Reverie Protocol', 2024),
  ('Mira Solace', 'Tender Machines', 2023),
  ('Copper Vale', 'Field Notes', 2018),
  ('Ocean Bed Choir', 'Tidal Hymns', 2022),
  ('Junipar', 'Little Satellites', 2021),
  ('Sable & the Quiet', 'After the Storm Door', 2024),
  ('Atlas in Reverse', 'Counterweight', 2020),
  ('Lumen Park', 'Soft Focus', 2023),
  ('Perpetual Wednesday', 'Small Hours Economics', 2019)
) as v (artist, title, year)
join artists ar on ar.name = v.artist;

insert into tracks (artist_id, album_id, title, duration_ms, track_no, audio_key)
select al.artist_id, al.id, v.title, v.duration_ms, v.track_no,
       'albums/' || al.id || '/' || v.track_no || '.mp3'
from (values
  ('Harbour Lights', 'Anchor', 214 * 1000, 1),
  ('Harbour Lights', 'Salt & Static', 198 * 1000, 2),
  ('Harbour Lights', 'Low Tide Radio', 231 * 1000, 3),
  ('Harbour Lights', 'Paper Boats', 187 * 1000, 4),
  ('Harbour Lights', 'Blue Hour', 253 * 1000, 5),
  ('Night Ferries', 'Night Ferries', 226 * 1000, 1),
  ('Night Ferries', 'Signal Fire', 204 * 1000, 2),
  ('Night Ferries', 'Harbour Wall', 242 * 1000, 3),
  ('Slow Cartography', 'Slow Cartography', 268 * 1000, 1),
  ('Slow Cartography', 'Kerosene', 195 * 1000, 2),
  ('Slow Cartography', 'Maps of Nothing', 233 * 1000, 3),
  ('Slow Cartography', 'Quiet Riot', 176 * 1000, 4),
  ('Room Tone', 'Room Tone', 302 * 1000, 1),
  ('Room Tone', 'Blue in Thirds', 287 * 1000, 2),
  ('Room Tone', 'Late Set', 331 * 1000, 3),
  ('Room Tone', 'Coda for a Rainy Tuesday', 264 * 1000, 4),
  ('Neon Meridian', 'Neon Meridian', 209 * 1000, 1),
  ('Neon Meridian', 'Glass Corridor', 194 * 1000, 2),
  ('Neon Meridian', 'Afterimage', 221 * 1000, 3),
  ('Neon Meridian', 'Static Bloom', 203 * 1000, 4),
  ('Reverie Protocol', 'Reverie Protocol', 216 * 1000, 1),
  ('Reverie Protocol', 'Phantom Voltage', 189 * 1000, 2),
  ('Reverie Protocol', 'Soft Crash', 238 * 1000, 3),
  ('Tender Machines', 'Tender Machines', 241 * 1000, 1),
  ('Tender Machines', 'Golden Algorithms', 198 * 1000, 2),
  ('Tender Machines', 'Half a Thought', 175 * 1000, 3),
  ('Tender Machines', 'Dust and Daybreak', 226 * 1000, 4),
  ('Field Notes', 'Field Notes', 254 * 1000, 1),
  ('Field Notes', 'Riverbend', 219 * 1000, 2),
  ('Field Notes', 'Hollow Pine', 205 * 1000, 3),
  ('Field Notes', 'Long Way Home', 262 * 1000, 4),
  ('Tidal Hymns', 'Tidal Hymns', 288 * 1000, 1),
  ('Tidal Hymns', 'Undertow', 245 * 1000, 2),
  ('Tidal Hymns', 'Brine', 233 * 1000, 3),
  ('Little Satellites', 'Little Satellites', 182 * 1000, 1),
  ('Little Satellites', 'Paper Moon Motel', 199 * 1000, 2),
  ('Little Satellites', 'Rooftop Static', 176 * 1000, 3),
  ('Little Satellites', 'Ordinary Orbit', 208 * 1000, 4),
  ('After the Storm Door', 'After the Storm Door', 234 * 1000, 1),
  ('After the Storm Door', 'Threadbare', 191 * 1000, 2),
  ('After the Storm Door', 'Come Morning', 247 * 1000, 3),
  ('Counterweight', 'Counterweight', 276 * 1000, 1),
  ('Counterweight', 'Fault Lines', 231 * 1000, 2),
  ('Counterweight', 'North by Nothing', 258 * 1000, 3),
  ('Counterweight', 'Dead Reckoning', 214 * 1000, 4),
  ('Soft Focus', 'Soft Focus', 196 * 1000, 1),
  ('Soft Focus', 'Chrome Garden', 203 * 1000, 2),
  ('Soft Focus', 'Polaroid Weather', 187 * 1000, 3),
  ('Small Hours Economics', 'Small Hours Economics', 172 * 1000, 1),
  ('Small Hours Economics', 'Bad Coffee, Good Intentions', 165 * 1000, 2),
  ('Small Hours Economics', 'Overtime Lullaby', 213 * 1000, 3),
  ('Small Hours Economics', 'Mondays Are a Verb', 158 * 1000, 4)
) as v (album, title, duration_ms, track_no)
join albums al on al.title = v.album;
