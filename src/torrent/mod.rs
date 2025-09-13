//! # Torrent Module
//! The `torrent` module handles all torrent metadata and magnet link parsing. It includes:
//! - `metainfo`: parsing `.torrent` files into structured data (BEP 3 / BEP 52).
//! - `infohash`: computing torrent identifiers.
//! - `magnet`: parsing magnet URIs.
pub mod infohash;
pub mod magnet;
pub mod metainfo;
