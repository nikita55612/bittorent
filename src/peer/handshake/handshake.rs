use std::io::Write;

use crate::{
    error::Result,
    peer::peerid::{PEER_ID_LEN, PeerID},
    torrent::infohash::{INFO_HASH_LEN, InfoHash},
};

use super::{Extensions, NUM_EXTENSION_BYTES, Protocol};

/// Represents a BitTorrent handshake message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handshake {
    /// Protocol identifier.
    pub protocol: Protocol,

    /// Extension bytes.
    pub extensions: Extensions,

    /// Torrent info hash.
    pub info_hash: InfoHash,

    /// Peer ID of the client.
    pub peer_id: PeerID,
}

impl Handshake {
    /// Write handshake bytes into the given writer.
    pub fn write_bytes<W: Write>(&self, mut writer: W) -> Result<()> {
        writer.write_all(&[self.protocol.write_len() as u8])?;
        self.protocol.write_bytes(&mut writer)?;
        self.extensions.write_bytes(&mut writer)?;
        self.info_hash.write_truncated_bytes(&mut writer)?;
        self.peer_id.write_bytes(&mut writer)?;

        Ok(())
    }

    /// Get total length of handshake message in bytes.
    pub fn write_len(&self) -> usize {
        1 + self.protocol.write_len() + NUM_EXTENSION_BYTES + INFO_HASH_LEN + PEER_ID_LEN
    }
}
