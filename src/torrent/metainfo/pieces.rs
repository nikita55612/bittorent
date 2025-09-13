use crate::util::{SHA1_HASH_LEN, Sha1Hash, as_arr};
use bendy::decoding::{Error as BendyError, FromBencode, Object};
use std::{ops::Deref, result::Result as StdResult};

/// A list of SHA‑1 hashes for each piece in a torrent.
///
/// In v1 torrents (BEP 3), the `pieces` field in the `.torrent` file is a concatenation
/// of 20‑byte SHA‑1 hashes for each piece of the torrent data, in order.
///
/// This struct parses that field into a vector of [`Sha1Hash`], allowing convenient access
/// to individual piece hashes.
///
/// ```text
/// pieces: <20B hash 1><20B hash 2><20B hash 3>...
/// ```
#[derive(Debug, Clone)]
pub struct Pieces(Vec<Sha1Hash>);

impl Deref for Pieces {
    type Target = Vec<Sha1Hash>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromBencode for Pieces {
    const EXPECTED_RECURSION_DEPTH: usize = 1;

    fn decode_bencode_object(object: Object) -> StdResult<Self, BendyError> {
        object.try_into_bytes().map(|v| {
            Self(
                v.chunks_exact(SHA1_HASH_LEN)
                    .map(|h| Sha1Hash::from(*as_arr(h)))
                    .collect(),
            )
        })
    }
}
