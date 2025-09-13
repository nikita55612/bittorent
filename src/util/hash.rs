use crate::util::as_arr;
use hex::FromHexError;
use percent_encoding::{NON_ALPHANUMERIC, percent_encode};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::ops::{Deref, DerefMut};

/// SHA-1 hash length in bytes.
pub const SHA1_HASH_LEN: usize = 20;

/// SHA-256 hash length in bytes.
pub const SHA256_HASH_LEN: usize = 32;

/// Hash type for BitTorrent v1 (SHA-1).
pub type Sha1Hash = ShaHash<SHA1_HASH_LEN>;

/// Hash type for BitTorrent v2 (SHA-256).
pub type Sha256Hash = ShaHash<SHA256_HASH_LEN>;

/// A fixed-size hash value.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub struct ShaHash<const N: usize>([u8; N]);

impl<const N: usize> Deref for ShaHash<N> {
    type Target = [u8; N];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const N: usize> DerefMut for ShaHash<N> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<const N: usize> AsRef<[u8]> for ShaHash<N> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl From<[u8; SHA1_HASH_LEN]> for Sha1Hash {
    fn from(value: [u8; SHA1_HASH_LEN]) -> Self {
        Self(value)
    }
}

impl From<[u8; SHA256_HASH_LEN]> for Sha256Hash {
    fn from(value: [u8; SHA256_HASH_LEN]) -> Self {
        Self(value)
    }
}

impl Sha1Hash {
    /// Create a SHA-1 hash from arbitrary data.
    pub fn from_bytes(data: &[u8]) -> Self {
        Self(*as_arr(&Sha1::digest(data)))
    }

    /// Decode a SHA-1 hash from a hex-encoded byte array.
    pub fn from_hex(data: &[u8; SHA1_HASH_LEN * 2]) -> Result<Self, FromHexError> {
        let mut buf = [0u8; SHA1_HASH_LEN];
        hex::decode_to_slice(data, &mut buf)?;
        Ok(Self(buf))
    }
}

impl Sha256Hash {
    /// Create a SHA-256 hash from arbitrary data.
    pub fn from_bytes(data: &[u8]) -> Self {
        Self(*as_arr(&Sha256::digest(data)))
    }

    /// Decode a SHA-256 hash from a hex-encoded byte array.
    pub fn from_hex(data: &[u8; SHA256_HASH_LEN * 2]) -> Result<Self, FromHexError> {
        let mut buf = [0u8; SHA256_HASH_LEN];
        hex::decode_to_slice(data, &mut buf)?;
        Ok(Self(buf))
    }
}

impl<const N: usize> ShaHash<N> {
    /// Encode the hash as a lowercase hex string.
    #[inline]
    pub fn hex(&self) -> String {
        hex::encode(self)
    }

    /// Percent-encode the hash (useful for tracker URLs).
    #[inline]
    pub fn percent_encode(&self) -> String {
        percent_encode(self.as_ref(), NON_ALPHANUMERIC).to_string()
    }
}
