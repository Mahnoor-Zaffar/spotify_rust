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

/// `shortcut: 20s 8kHz mono placeholder tone per seeded track`, swap for real
/// uploads (or HLS) before this is anything but a local demo.
pub fn tone_wav(seconds: u32, hz: f64) -> Vec<u8> {
    const RATE: u32 = 8_000;
    let samples = RATE * seconds;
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

    for n in 0..samples {
        let phase = (n as f64 / RATE as f64) * hz * std::f64::consts::TAU;
        out.push((128.0 + 40.0 * phase.sin()) as u8);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::tone_wav;

    #[test]
    fn wav_header_is_consistent() {
        let wav = tone_wav(1, 440.0);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + 8_000);
        let riff_len = u32::from_le_bytes(wav[4..8].try_into().unwrap());
        assert_eq!(riff_len as usize + 8, wav.len());
    }
}
