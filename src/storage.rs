//! S3-compatible object storage (RustFS locally). Server-only.

use aws_config::BehaviorVersion;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::Client;

#[derive(Clone, Debug)]
pub struct Storage {
    client: Client,
    bucket: String,
}

#[derive(Clone, Debug)]
pub struct ObjectHead {
    pub len: u64,
    pub content_type: String,
}

impl Storage {
    pub async fn connect() -> Self {
        let access = env_or("S3_ACCESS_KEY", "rustfsadmin");
        let secret = env_or("S3_SECRET_KEY", "rustfsadmin");

        let config = aws_config::defaults(BehaviorVersion::latest())
            .endpoint_url(env_or("S3_ENDPOINT", "http://localhost:9000"))
            .region(Region::new("us-east-1"))
            .credentials_provider(Credentials::new(access, secret, None, None, "env"))
            .load()
            .await;

        let s3 = aws_sdk_s3::config::Builder::from(&config)
            .force_path_style(true)
            .build();

        Self {
            client: Client::from_conf(s3),
            bucket: env_or("S3_BUCKET", "audio"),
        }
    }

    /// Idempotent: creating a bucket that exists is success here.
    pub async fn ensure_bucket(&self) -> Result<(), String> {
        match self
            .client
            .create_bucket()
            .bucket(&self.bucket)
            .send()
            .await
        {
            Ok(_) => Ok(()),
            Err(e) if e.to_string().contains("BucketAlready") => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }

    pub async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), String> {
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .content_type(content_type)
            .body(ByteStream::from(bytes))
            .send()
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub async fn head(&self, key: &str) -> Result<ObjectHead, String> {
        let out = self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        Ok(ObjectHead {
            len: out.content_length().unwrap_or(0).max(0) as u64,
            content_type: out.content_type().unwrap_or("audio/mpeg").to_string(),
        })
    }

    /// `range` is a raw `Range` header value (`bytes=start-end`).
    pub async fn body(
        &self,
        key: &str,
        range: Option<String>,
    ) -> Result<(ByteStream, u64), String> {
        let mut request = self.client.get_object().bucket(&self.bucket).key(key);
        if let Some(range) = range {
            request = request.range(range);
        }

        let out = request.send().await.map_err(|e| e.to_string())?;
        let len = out.content_length().unwrap_or(0).max(0) as u64;
        Ok((out.body, len))
    }
}

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

/// `shortcut: generated audio instead of licensed media`, so every seeded track
/// plays for its announced duration. Swap for real uploads before this is
/// anything but a local demo.
pub fn track_wav(duration_ms: i32, seed: u64) -> Vec<u8> {
    const RATE: u32 = 8_000;
    /// A minor-pentatonic walk, so tracks differ but stay calm.
    const STEPS: [i32; 8] = [0, 3, 5, 7, 10, 7, 5, 3];

    let samples = (RATE as u64 * duration_ms.max(1) as u64 / 1000) as u32;
    let mut out = Vec::with_capacity(44 + samples as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + samples).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes()); // byte rate (8-bit mono)
    out.extend_from_slice(&1u16.to_le_bytes()); // block align
    out.extend_from_slice(&8u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&samples.to_le_bytes());

    let root = 110.0 * 2f64.powf((seed % 12) as f64 / 12.0);
    let beat = 0.4;
    let total = samples as f64 / RATE as f64;
    // Silence the last half second, so seeking near the end does not click.
    let fade_from = (total - 0.5).max(0.0);

    for n in 0..samples {
        let t = n as f64 / RATE as f64;
        let step = (t / beat) as usize % STEPS.len();
        let note_t = t % beat / beat;
        let env = (note_t * 8.0).min(1.0) * (-3.0 * note_t).exp();
        let note = root * 4.0 * 2f64.powf(STEPS[step] as f64 / 12.0);
        let melody = 0.22 * env * (note * t * std::f64::consts::TAU).sin();
        let bass = 0.16
            * (0.5 + 0.5 * (0.25 * t * std::f64::consts::TAU).sin())
            * ((root / 2.0) * t * std::f64::consts::TAU).sin();
        let pad = 0.08 * ((root * 1.5) * t * std::f64::consts::TAU).sin();
        let fade = if t > fade_from {
            ((total - t) / 0.5).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let value = 128.0 + 127.0 * (melody + bass + pad) * fade;
        out.push(value.clamp(0.0, 255.0) as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::track_wav;

    #[test]
    fn wav_header_is_consistent() {
        let wav = track_wav(1_000, 42);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + 8_000);
        let riff_len = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_len as usize + 8, wav.len());
    }

    #[test]
    fn length_follows_duration_and_audio_is_not_silent() {
        // 3:54 is the sort of duration the seeded catalog claims.
        let wav = track_wav(234_000, 7);
        assert_eq!(wav.len(), 44 + 8_000 * 234);

        let body = &wav[44..];
        let loud = body.iter().filter(|s| **s > 140 || **s < 116).count();
        assert!(loud > body.len() / 10, "synth should be audible");

        // Ramp down over the last half second: the final samples sit at silence.
        let tail = &body[body.len() - 8..];
        assert!(
            tail.iter().all(|s| s.abs_diff(128) < 3),
            "the end is faded out"
        );
        let mean_dev = |slice: &[u8]| {
            slice.iter().map(|s| s.abs_diff(128) as u64).sum::<u64>() / slice.len() as u64
        };
        let before_fade = mean_dev(&body[body.len() - 8_000..body.len() - 4_000]);
        let at_end = mean_dev(&body[body.len() - 400..]);
        assert!(at_end * 4 < before_fade, "fade should be audible");

        // Different seeds give different audio, so tracks do not sound identical.
        assert_ne!(track_wav(1_000, 1)[44..], track_wav(1_000, 2)[44..]);
    }
}
