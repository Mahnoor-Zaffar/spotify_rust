//! `GET /api/cover/:id` — deterministic SVG artwork, so the catalog shows images
//! without shipping licensed media. Server-only.

use axum::extract::Path;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};

pub async fn cover(Path(id): Path<String>) -> Response {
    // Ids are UUIDs; anything else is a hand-made request.
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return StatusCode::BAD_REQUEST.into_response();
    }

    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            // Ids never change, so the art behind one never changes either.
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        artwork(&id),
    )
        .into_response()
}

/// FNV-1a over the id: the same id always draws the same picture, and different
/// ids draw different pictures.
fn hash(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ byte as u64).wrapping_mul(0x100_0000_01b3)
    })
}

pub fn artwork(id: &str) -> String {
    let seed = hash(id);
    let hue = (seed % 360) as u32;
    let pair = (hue + 40 + (seed >> 8) as u32 % 140) % 360;
    let third = (hue + 200) % 360;
    let shape = |shift: u32| {
        let h = seed >> shift;
        (
            60 + (h % 180) as u32,
            60 + ((h >> 8) % 180) as u32,
            40 + ((h >> 16) % 110) as u32,
            18 + ((h >> 24) % 22) as u32,
        )
    };
    let (cx1, cy1, r1, o1) = shape(12);
    let (cx2, cy2, r2, o2) = shape(28);
    let (cx3, cy3, r3, o3) = shape(40);

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 300" width="300" height="300">
<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
<stop offset="0" stop-color="hsl({hue} 62% 46%)"/>
<stop offset="1" stop-color="hsl({pair} 68% 18%)"/>
</linearGradient></defs>
<rect width="300" height="300" fill="url(#g)"/>
<circle cx="{cx1}" cy="{cy1}" r="{r1}" fill="hsl({pair} 85% 62%)" opacity="0.{o1}"/>
<circle cx="{cx2}" cy="{cy2}" r="{r2}" fill="hsl({third} 80% 55%)" opacity="0.{o2}"/>
<circle cx="{cx3}" cy="{cy3}" r="{r3}" fill="hsl({hue} 90% 70%)" opacity="0.{o3}"/>
</svg>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::artwork;

    #[test]
    fn artwork_is_deterministic_and_varies_by_id() {
        let a = artwork("62203d59-4a07-460a-8a16-6d028b14a1db");
        assert_eq!(a, artwork("62203d59-4a07-460a-8a16-6d028b14a1db"));
        assert_ne!(a, artwork("530c9e43-aa79-4836-b535-cda5e3fb15d6"));

        assert!(a.starts_with("<svg xmlns="));
        assert!(a.trim_end().ends_with("</svg>"));
        assert_eq!(a.matches("<circle").count(), 3);
        assert!(!a.contains("NaN"));
    }
}
