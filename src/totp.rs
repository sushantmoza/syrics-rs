use hmac::{Hmac, Mac};
use sha1::Sha1;

use crate::error::{Result, SyricsError};

const SECRET_CIPHER_DICT_URL: &str =
    "https://github.com/xyloflake/spot-secrets-go/blob/main/secrets/secretDict.json?raw=true";

type HmacSha1 = Hmac<Sha1>;

pub struct Totp {
    secret: Vec<u8>,
    pub version: String,
    period: u64,
    digits: u32,
}

impl Totp {
    pub async fn new() -> Result<Self> {
        let (secret, version) = Self::fetch_secret_version().await?;
        Ok(Self {
            secret,
            version,
            period: 30,
            digits: 6,
        })
    }

    pub fn generate(&self, timestamp_ms: i64) -> String {
        let counter = (timestamp_ms / 1000) / self.period as i64;
        let counter_bytes = counter.to_be_bytes();

        let mut mac = HmacSha1::new_from_slice(&self.secret).expect("HMAC can take key of any size");
        mac.update(&counter_bytes);
        let hmac_result = mac.finalize().into_bytes();

        let offset = (hmac_result[hmac_result.len() - 1] & 0x0F) as usize;
        let binary = ((hmac_result[offset] & 0x7F) as u32) << 24
            | ((hmac_result[offset + 1] & 0xFF) as u32) << 16
            | ((hmac_result[offset + 2] & 0xFF) as u32) << 8
            | ((hmac_result[offset + 3] & 0xFF) as u32);

        let otp = binary % 10u32.pow(self.digits);
        format!("{:0>width$}", otp, width = self.digits as usize)
    }

    async fn fetch_secret_version() -> Result<(Vec<u8>, String)> {
        let client = reqwest::Client::new();
        let resp = client
            .get(SECRET_CIPHER_DICT_URL)
            .send()
            .await
            .map_err(|e| SyricsError::TotpGeneration(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(SyricsError::TotpGeneration(
                "Failed to fetch TOTP secret and version".to_string(),
            ));
        }

        let data: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| SyricsError::TotpGeneration(e.to_string()))?;

        let obj = data.as_object().ok_or_else(|| {
            SyricsError::TotpGeneration("Invalid secret data format".to_string())
        })?;

        // Get the last key (latest version)
        let (secret_version, ascii_codes) = obj.iter().last().ok_or_else(|| {
            SyricsError::TotpGeneration("No secret version found".to_string())
        })?;

        let codes = ascii_codes.as_array().ok_or_else(|| {
            SyricsError::TotpGeneration("Invalid ASCII codes format".to_string())
        })?;

        // XOR transformation to decode secret
        let transformed: Vec<u8> = codes
            .iter()
            .enumerate()
            .map(|(i, val)| {
                let num = val.as_i64().unwrap_or(0) as u8;
                num ^ ((i % 33) + 9) as u8
            })
            .collect();

        // Convert to string then to bytes
        let secret_key: String = transformed.iter().map(|&n| n.to_string()).collect();
        
        Ok((secret_key.into_bytes(), secret_version.clone()))
    }
}
