//! # Peer Module
//! The `peer` module implements peer-related functionality in the BitTorrent protocol:
//! - `handshake`: managing the initial peer handshake and protocol negotiation.
//! - `peerid`: generating and parsing peer IDs.
pub mod handshake;
pub mod peerid;
