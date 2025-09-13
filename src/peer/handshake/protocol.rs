use std::io::Write;

use crate::error::Result;

/// Standard BitTorrent protocol identifier string.
pub const BITTORRENT_PROTOCOL: &[u8; 19] = b"BitTorrent protocol";

/// Length of the standard BitTorrent protocol string.
pub const BITTORRENT_PROTOCOL_LEN: usize = 19;

/// Protocol enum defines either standard BitTorrent or a custom protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Protocol {
    BitTorrent,
    Custom(Vec<u8>),
}

impl Protocol {
    /// Write protocol bytes into the given writer.
    pub fn write_bytes<W: Write>(&self, mut writer: W) -> Result<()> {
        Ok(writer.write_all(self.as_ref())?)
    }

    /// Get length of the protocol bytes.
    pub fn write_len(&self) -> usize {
        match self {
            Self::BitTorrent => BITTORRENT_PROTOCOL_LEN,
            Self::Custom(buf) => buf.len(),
        }
    }
}

impl AsRef<[u8]> for Protocol {
    /// Get protocol bytes as a slice.
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::BitTorrent => BITTORRENT_PROTOCOL,
            Self::Custom(buf) => &buf,
        }
    }
}
