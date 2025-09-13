use bytes::{Buf, BufMut, BytesMut};
use std::result::Result as StdResult;
use tokio_util::codec::{Decoder, Encoder};

use crate::{
    peer::peerid::{PEER_ID_LEN, PeerID},
    torrent::infohash::{INFO_HASH_LEN, InfoHash},
    util::as_arr,
};

use super::{BITTORRENT_PROTOCOL_LEN, Extensions, Handshake, NUM_EXTENSION_BYTES, Protocol};

/// Maximum allowed handshake length.
pub const MAX_HANDSHAKE_LEN: usize =
    1 + u8::MAX as usize + NUM_EXTENSION_BYTES + INFO_HASH_LEN + PEER_ID_LEN;

/// Codec to encode/decode BitTorrent handshake messages.
pub struct HandshakeCodec {
    max: usize,
    decode_filter: fn(&Handshake) -> bool,
}

impl HandshakeCodec {
    /// Create a new handshake codec.
    pub fn new(max: usize) -> Self {
        Self {
            max,
            ..Default::default()
        }
    }

    /// Create a new handshake codec with decode filter.
    pub fn with_decode_filter(max: usize, decode_filter: fn(&Handshake) -> bool) -> Self {
        Self { max, decode_filter }
    }
}

impl Default for HandshakeCodec {
    fn default() -> Self {
        Self {
            max: MAX_HANDSHAKE_LEN,
            decode_filter: |_| true,
        }
    }
}

impl Decoder for HandshakeCodec {
    type Item = Handshake;
    type Error = std::io::Error;

    /// Decode bytes into a Handshake struct if possible.
    fn decode(&mut self, src: &mut BytesMut) -> StdResult<Option<Self::Item>, Self::Error> {
        if src.len() < 1 {
            return Ok(None);
        }

        let protocol_len = src[0] as usize;

        let write_len = 1 + protocol_len + NUM_EXTENSION_BYTES + INFO_HASH_LEN + PEER_ID_LEN;

        if write_len > self.max {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("frame of length {} is too large.", write_len),
            ));
        }

        if src.len() < write_len {
            src.reserve(write_len - src.len());
            return Ok(None);
        }

        let mut cur = 1;

        let protocol = if protocol_len == BITTORRENT_PROTOCOL_LEN {
            Protocol::BitTorrent
        } else {
            Protocol::Custom((&src[cur..cur + protocol_len]).to_vec())
        };
        cur += protocol_len;

        let extensions = Extensions::from(*as_arr(&src[cur..cur + NUM_EXTENSION_BYTES]));
        cur += NUM_EXTENSION_BYTES;

        let info_hash = InfoHash::from(*as_arr::<INFO_HASH_LEN>(&src[cur..cur + INFO_HASH_LEN]));
        cur += INFO_HASH_LEN;

        let peer_id = PeerID::from(*as_arr(&src[cur..cur + PEER_ID_LEN]));

        let handshake = Handshake {
            protocol,
            extensions,
            info_hash,
            peer_id,
        };

        if !(self.decode_filter)(&handshake) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "handshake did not pass the decoding filter.",
            ));
        }

        src.advance(write_len);

        Ok(Some(handshake))
    }
}

impl Encoder<&Handshake> for HandshakeCodec {
    type Error = std::io::Error;

    /// Encode a Handshake struct into bytes.
    fn encode(&mut self, item: &Handshake, dst: &mut BytesMut) -> StdResult<(), Self::Error> {
        let write_len = item.write_len();

        if write_len > self.max {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("frame of length {} is too large.", write_len),
            ));
        }

        dst.reserve(write_len);

        dst.put_slice(item.protocol.as_ref());
        dst.put_slice(item.extensions.as_ref());
        dst.put_slice(item.info_hash.as_truncated());
        dst.put_slice(item.peer_id.as_ref());

        Ok(())
    }
}
