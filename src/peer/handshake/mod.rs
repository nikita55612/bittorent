//! # BitTorrent Handshake Implementation
//!
//! This module provides a full implementation of the BitTorrent handshake,
//! including protocol definition, reserved extension bits, and codec for
//! encoding/decoding handshake messages.
//!
//! ## Overview
//!
//! A BitTorrent handshake is the first message sent between peers.
//! It identifies the protocol, supported extensions, the torrent's info hash,
//! and the peer's ID.
//!
//! ## Example: Creating a Handshake
//!
//! ```rust
//! // Example info_hash and peer_id (normally you get these from the torrent metadata and your client ID).
//! let info_hash = InfoHash::from(*b"0123456789ABCDEFGHIJ");
//! let peer_id = PeerID::from(*b"-EX1000-123456789012");
//!
//! // Create extensions and enable DHT + Extension Protocol.
//! let mut extensions = Extensions::default();
//! extensions.set(Extension::DHT);
//! extensions.set(Extension::ExtensionProtocol);
//!
//! // Create the handshake.
//! let handshake = Handshake {
//!     protocol: Protocol::BitTorrent,
//!     extensions,
//!     info_hash,
//!     peer_id,
//! };
//!
//! println!("Handshake length: {}", handshake.write_len());
//! ```
//!
//! ## References
//!
//! - [BitTorrentSpecification: Handshake](https://wiki.theory.org/BitTorrentSpecification#Handshake)
//! - [BEP 3: The BitTorrent Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)
//! - [BEP 5: DHT Protocol](https://www.bittorrent.org/beps/bep_0005.html)
//! - [BEP 6: Fast Extension](https://www.bittorrent.org/beps/bep_0006.html)
//! - [BEP 10: Extension Protocol](https://www.bittorrent.org/beps/bep_0010.html)
//! - [BEP 29: μTP](https://www.bittorrent.org/beps/bep_0029.html)
//!
//! ## Notes
//! - The reserved 8 bytes in the handshake are used as a bitmask for extension support.
//! - The handshake must be exactly 68 bytes long for the standard BitTorrent protocol (when using default protocol string).
//!

mod codec;
mod extensions;
mod handshake;
mod protocol;

pub use codec::*;
pub use extensions::*;
pub use handshake::*;
pub use protocol::*;
