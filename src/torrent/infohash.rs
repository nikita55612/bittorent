//! # InfoHash abstraction for BitTorrent v1 and v2
//!
//! `InfoHash` represents the hash of the `info` dictionary in a `.torrent` file.
//! - **V1** uses SHA-1 (20 bytes)
//! - **V2** uses SHA-256 (32 bytes)
//!
//! This module supports:
//! - Hex and percent encoding
//! - Truncated v2 hashes for compatibility with v1
//! - Conversion between versions
//!
//! ## Example
//! ```rust
//! let sha1 = Sha1Hash::from_bytes(b"test data");
//! let info_hash = InfoHash::V1(sha1);
//! println!("InfoHash (hex): {}", info_hash.hex());
//! ```

use crate::error::{Error, Result};
use crate::util::{Sha1Hash, Sha256Hash, as_arr};
use percent_encoding::{NON_ALPHANUMERIC, percent_encode};
use std::io::Write;

pub const INFO_HASH_LEN: usize = 20;
pub const INFO_HASH_HEX_LEN: usize = 40;
pub const INFO_HASH_BASE32_LEN: usize = 32;
pub const INFO_HASH_V2_LEN: usize = 32;
pub const INFO_HASH_V2_HEX_LEN: usize = 64;

/// Represents a BitTorrent info-hash for v1 (SHA-1) or v2 (SHA-256).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InfoHash {
    V1(Sha1Hash),
    V2(Sha256Hash),
}

impl AsRef<[u8]> for InfoHash {
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::V1(h) => h.as_ref(),
            Self::V2(h) => h.as_ref(),
        }
    }
}

impl AsMut<[u8]> for InfoHash {
    fn as_mut(&mut self) -> &mut [u8] {
        match self {
            Self::V1(h) => h.as_mut(),
            Self::V2(h) => h.as_mut(),
        }
    }
}

impl From<[u8; INFO_HASH_LEN]> for InfoHash {
    fn from(value: [u8; INFO_HASH_LEN]) -> Self {
        Self::V1(value.into())
    }
}

impl From<[u8; INFO_HASH_V2_LEN]> for InfoHash {
    fn from(value: [u8; INFO_HASH_V2_LEN]) -> Self {
        Self::V2(value.into())
    }
}

impl InfoHash {
    /// Write truncated hash (first 20 bytes) to a writer.
    pub fn write_truncated_bytes<W: Write>(&self, mut writer: W) -> Result<()> {
        Ok(writer.write_all(self.as_truncated())?)
    }

    /// Write full hash bytes to a writer.
    pub fn write_bytes<W: Write>(&self, mut writer: W) -> Result<()> {
        Ok(writer.write_all(self.as_ref())?)
    }

    /// Get the truncated form of the hash (20 bytes).
    #[inline]
    pub fn as_truncated(&self) -> &[u8; INFO_HASH_LEN] {
        match self {
            Self::V1(h) => h,
            Self::V2(h) => as_arr(&h[..INFO_HASH_LEN]),
        }
    }

    /// Get the full hash as a hex string.
    pub fn hex(&self) -> String {
        match self {
            Self::V1(h) => h.hex(),
            Self::V2(h) => h.hex(),
        }
    }

    /// Percent-encode the full hash.
    pub fn percent_encode(&self) -> String {
        match self {
            Self::V1(h) => h.percent_encode(),
            Self::V2(h) => h.percent_encode(),
        }
    }

    /// Get the truncated hash as a hex string.
    pub fn truncated_hex(&self) -> String {
        hex::encode(self.as_truncated())
    }

    /// Percent-encode the truncated hash.
    pub fn truncated_percent_encode(&self) -> String {
        percent_encode(self.as_truncated(), NON_ALPHANUMERIC).to_string()
    }

    /// Convert to v1 form (SHA-1), truncating if necessary.
    pub fn to_v1(&self) -> Sha1Hash {
        match self {
            Self::V1(h) => *h,
            Self::V2(h) => Sha1Hash::from(*as_arr(&h[..INFO_HASH_LEN])),
        }
    }

    /// Create v1 InfoHash from base32 data (used in magnet URIs).
    pub fn from_base32(data: &[u8; INFO_HASH_BASE32_LEN]) -> Result<Self> {
        let data = str::from_utf8(data)?.to_uppercase();
        let hash = base32::decode(base32::Alphabet::Rfc4648 { padding: false }, &data)
            .ok_or(Error::Base32Decoding("rfc4648"))?;

        Ok(Self::V1(Sha1Hash::from(*as_arr(&hash))))
    }
}
