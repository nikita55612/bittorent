//! Peer ID and Client Info utilities for the BitTorrent protocol.
//!
//! ## Overview
//! In BitTorrent, each peer is identified by a **20-byte `peer_id`**.
//! This ID usually contains client identification and version information,
//! followed by random bytes for uniqueness.
//!
//! The common format is the **Azureus-style** peer ID:
//!
//! ```text
//! -XXYYYY-<random-bytes>
//! ```
//! - `XX` — 2-character client code (e.g. `"UT"` for μTorrent, `"TR"` for Transmission)
//! - `YYYY` — 4-character version number (e.g. `"3100"` for version 3.1.0.0)
//! - The first and last characters are `'-'`
//! - The rest are random bytes to ensure uniqueness.
//!
//! ## Example
//! ```rust
//! let client_info = ClientInfo { id: b"UT", version: b"3100" };
//! let peer_id = PeerID::gen_new(&client_info);
//!
//! println!("Generated peer_id: {:?}", peer_id);
//! println!("Client info from peer_id: {:?}", peer_id.client_info());
//! ```
//! ## References
//! - [BitTorrentSpecification: peer_id](https://wiki.theory.org/BitTorrentSpecification#peer_id)
//!
use crate::util::as_arr;
use percent_encoding::{NON_ALPHANUMERIC, percent_encode};
use rand::random;
use std::{
    io::Write,
    ops::{Deref, DerefMut},
};

/// Length of a BitTorrent peer ID (always 20 bytes)
pub const PEER_ID_LEN: usize = 20;

/// Represents a BitTorrent `peer_id`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerID([u8; PEER_ID_LEN]);

impl PeerID {
    /// Generates a new peer ID using the given [`ClientInfo`] and random trailing bytes.
    pub fn gen_new(client_info: &ClientInfo) -> Self {
        let mut buf = [0u8; PEER_ID_LEN];
        buf[..CLIENT_INFO_LEN].copy_from_slice(&client_info.as_azureus_style());
        buf[CLIENT_INFO_LEN..].copy_from_slice(&random::<[u8; PEER_ID_LEN - CLIENT_INFO_LEN]>());

        PeerID(buf)
    }

    /// Writes the raw peer ID bytes to the given writer.
    pub fn write_bytes<W: Write>(&self, mut writer: W) -> Result<(), std::io::Error> {
        writer.write_all(self.as_ref())
    }

    /// Percent-encode the PeerID bytes.
    pub fn percent_encode(&self) -> String {
        percent_encode(self.as_ref(), NON_ALPHANUMERIC).to_string()
    }

    /// Extracts the [`ClientInfo`] from the peer ID (if valid Azureus-style format).
    pub fn client_info(&self) -> ClientInfo {
        ClientInfo::from(as_arr(&self[..CLIENT_INFO_LEN]))
    }
}

impl Deref for PeerID {
    type Target = [u8; PEER_ID_LEN];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for PeerID {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl AsRef<[u8]> for PeerID {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl From<[u8; PEER_ID_LEN]> for PeerID {
    fn from(value: [u8; PEER_ID_LEN]) -> Self {
        Self(value)
    }
}

/// Length of client information portion in an Azureus-style peer ID.
pub const CLIENT_INFO_LEN: usize = 8;

/// Represents client identification info in an Azureus-style `peer_id`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientInfo<'a> {
    /// 2-character client ID (e.g., `"UT"`, `"TR"`)
    pub id: &'a [u8; 2],
    /// 4-character version number (e.g., `"3100"`)
    pub version: &'a [u8; 4],
}

impl<'a> ClientInfo<'a> {
    /// Converts the client info into an Azureus-style 8-byte prefix.
    pub fn as_azureus_style(&self) -> [u8; CLIENT_INFO_LEN] {
        let mut buf = [0u8; CLIENT_INFO_LEN];
        buf[0] = b'-';
        buf[1..3].copy_from_slice(self.id);
        buf[3..7].copy_from_slice(self.version);
        buf[7] = b'-';
        buf
    }
}

impl<'a> From<&'a [u8; CLIENT_INFO_LEN]> for ClientInfo<'a> {
    /// Parses Azureus-style client info from the first 8 bytes of a peer ID.
    /// Returns default `"XX0000"` if format is invalid.
    fn from(value: &'a [u8; CLIENT_INFO_LEN]) -> Self {
        if value[0] == b'-' && value[7] == b'-' {
            return Self {
                id: as_arr(&value[1..3]),
                version: as_arr(&value[3..7]),
            };
        }
        Self::default()
    }
}

impl Default for ClientInfo<'_> {
    /// Returns a default, invalid client info (`"XX0000"`)
    fn default() -> Self {
        Self {
            id: b"XX",
            version: b"0000",
        }
    }
}
