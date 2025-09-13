//! # Magnet Link Parser
//!
//! This module can read and build BitTorrent Magnet links.
//! It supports both v1 (`btih`) and v2 (`btmh`) info hashes.
//!
//! ## What you can parse
//! - **xt** — Info hash (required)
//!   - `urn:btih:<hash>` — v1 (20-byte SHA1) hash, Base32 or hex
//!   - `urn:btmh:<hash>` — v2 (32-byte SHA256) hash, hex
//! - **dn** — Display name (optional)
//! - **tr** — Tracker URLs (optional, can be many)
//! - **x.pe** — Peer addresses in `IP:port` format (optional, can be many)
//!
//! ## Example
//! ```rust
//! let uri = "magnet:?xt=urn:btih:0123456789ABCDEF0123456789ABCDEF01234567&dn=Example&tr=http://tracker.example.com/announce";
//! let link = MagnetLink::from_str(uri).unwrap();
//! println!("Info hash: {:?}", link.info_hash);
//! println!("Display name: {:?}", link.display_name);
//! println!("Trackers: {:?}", link.trackers);
//! ```
//!
//! ## Reference
//! - [BEP 9: Magnet URI scheme](https://bittorrent.org/beps/bep_0009.html#magnet-uri-format)
use hex::FromHexError;
use percent_encoding::{AsciiSet, CONTROLS, percent_encode};
use reqwest::Url;
use std::{net::SocketAddr, result::Result as StdResult, str::FromStr};
use thiserror::Error as ThisError;

use super::infohash::{INFO_HASH_BASE32_LEN, INFO_HASH_HEX_LEN, INFO_HASH_V2_HEX_LEN, InfoHash};
use crate::{
    error::Error,
    util::{Sha1Hash, Sha256Hash, as_arr},
};

// Query parameter keys
const PARAM_XT: &str = "xt";
const PARAM_DN: &str = "dn";
const PARAM_TR: &str = "tr";
const PARAM_PE: &str = "x.pe";

// Prefixes for `xt` values
const URN_BTIH: &str = "urn:btih:";
const URN_BTMH: &str = "urn:btmh:";

// RFC 3986 unreserved characters: ALPHA / DIGIT / "-" / "." / "_" / "~"
const UNRESERVED: &AsciiSet = &CONTROLS
    .add(b' ')
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

// Encoding rules for `dn` (display name)
const DN_ENCODE_SET: &AsciiSet = &UNRESERVED.add(b'#').add(b'%').add(b'?').add(b'&').add(b'+');

// Encoding rules for `tr` (trackers)
const TR_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'<')
    .add(b'>')
    .add(b'`')
    .add(b'{')
    .add(b'}')
    .add(b'|')
    .add(b'\\')
    .add(b'^')
    .add(b'[')
    .add(b']');

/// A parsed BitTorrent Magnet link.
#[derive(Debug, Clone)]
pub struct MagnetLink {
    /// Torrent info hash (`xt` param).
    pub info_hash: InfoHash,

    /// Optional display name (`dn` param).
    pub display_name: Option<String>,

    /// Tracker URLs (`tr` params).
    pub trackers: Vec<String>,

    /// Peer addresses (`x.pe` params, IP:port).
    pub peers: Vec<SocketAddr>,
}

impl MagnetLink {
    pub fn new(info_hash: InfoHash) -> Self {
        Self {
            info_hash,
            display_name: None,
            trackers: Vec::default(),
            peers: Vec::default(),
        }
    }
}

impl std::fmt::Display for MagnetLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let prefix = match &self.info_hash {
            InfoHash::V1(_) => URN_BTIH,
            InfoHash::V2(_) => URN_BTMH,
        };
        write!(f, "magnet:?{PARAM_XT}={}{}", prefix, self.info_hash.hex())?;

        if let Some(dn) = &self.display_name {
            write!(
                f,
                "&{PARAM_DN}={}",
                percent_encode(dn.as_bytes(), DN_ENCODE_SET)
            )?;
        }
        for tr in &self.trackers {
            write!(
                f,
                "&{PARAM_TR}={}",
                percent_encode(tr.as_bytes(), TR_ENCODE_SET)
            )?;
        }
        for peer in &self.peers {
            write!(f, "&{PARAM_PE}={}", peer)?;
        }

        Ok(())
    }
}

/// Errors when parsing a magnet link.
#[derive(ThisError, Debug)]
pub enum ParseError {
    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("scheme is not 'magnet'")]
    InvalidScheme,

    #[error("missing 'xt' (info hash)")]
    MissingXt,

    #[error("invalid info hash length: {0}")]
    InvalidLength(usize),

    #[error("invalid hex in info hash")]
    InvalidHex(#[from] FromHexError),

    #[error("invalid base32 in info hash")]
    InvalidBase32,

    #[error("invalid peer address: {0}")]
    InvalidPeerAddr(String),
}

impl FromStr for MagnetLink {
    type Err = ParseError;

    fn from_str(s: &str) -> StdResult<Self, Self::Err> {
        let url = Url::parse(s).map_err(|e| ParseError::InvalidUrl(e.to_string()))?;
        if url.scheme() != "magnet" {
            return Err(ParseError::InvalidScheme);
        }

        let mut info_hash = None;
        let mut display_name = None;
        let mut trackers = Vec::new();
        let mut peers = Vec::<SocketAddr>::new();

        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                PARAM_XT if value.starts_with(URN_BTIH) => {
                    info_hash = Some(parse_infohash(&value[URN_BTIH.len()..], true)?);
                }
                PARAM_XT if value.starts_with(URN_BTMH) => {
                    info_hash = Some(parse_infohash(&value[URN_BTMH.len()..], false)?);
                }
                PARAM_DN if display_name.is_none() => {
                    display_name = Some(value.to_string());
                }
                PARAM_TR => trackers.push(value.to_string()),
                PARAM_PE => match value.parse() {
                    Ok(addr) => peers.push(addr),
                    Err(_) => return Err(ParseError::InvalidPeerAddr(value.to_string())),
                },
                _ => {}
            }
        }
        let info_hash = info_hash.ok_or(ParseError::MissingXt)?;

        Ok(Self {
            info_hash,
            display_name,
            trackers,
            peers,
        })
    }
}

impl TryFrom<&[u8]> for MagnetLink {
    type Error = Error;

    fn try_from(value: &[u8]) -> StdResult<Self, Self::Error> {
        Ok(std::str::from_utf8(value)?.parse()?)
    }
}

fn parse_infohash(data: &str, is_v1: bool) -> Result<InfoHash, ParseError> {
    let bytes = data.as_bytes();
    if is_v1 {
        match bytes.len() {
            INFO_HASH_BASE32_LEN => {
                Ok(InfoHash::from_base32(as_arr(bytes)).map_err(|_| ParseError::InvalidBase32)?)
            }
            INFO_HASH_HEX_LEN => {
                let data = as_arr::<INFO_HASH_HEX_LEN>(bytes);
                Ok(InfoHash::V1(Sha1Hash::from_hex(data)?))
            }
            other => Err(ParseError::InvalidLength(other)),
        }
    } else {
        match bytes.len() {
            INFO_HASH_V2_HEX_LEN => {
                let data = as_arr::<INFO_HASH_V2_HEX_LEN>(bytes);
                Ok(InfoHash::V2(Sha256Hash::from_hex(data)?))
            }
            other => Err(ParseError::InvalidLength(other)),
        }
    }
}
