//! # Metainfo
//!
//! This module handles reading and representing the **metainfo** data
//! from `.torrent` files, following the BitTorrent protocol specs.
//!
//! A `.torrent` file is a bencoded dictionary that usually contains:
//! - **info** — Describes files, piece length, hashes, and other core data.
//! - **announce / announce-list** — Tracker URLs.
//! - **nodes** — DHT bootstrap nodes (BEP 5).
//! - **piece layers** — Merkle tree leaves for v2 torrents (BEP 52).
//! - **comment, created by, creation date** — Optional metadata.
//! - **url-list** — Web seeds (BEP 19).
//!
//! Main types:
//! - [`MetaInfo`] — Full `.torrent` metadata.
//! - [`Info`] — Torrent file list, piece size, and hashing info.
//! - [`Pieces`] — SHA-1 piece hashes for v1 torrents.
//! - [`Files`], [`FileTree`] — File layout for v1 and v2 torrents.
//! - [`AnnounceList`] — Tracker tiers (BEP 12).
//! - [`Nodes`] — DHT bootstrap node list (BEP 5).
//! - [`PieceLayers`] — Piece layers for v2 torrents (BEP 52).
//!
//! ### Supported BEPs:
//! - [BEP 3: The BitTorrent Protocol Specification](https://www.bittorrent.org/beps/bep_0003.html)
//! - [BEP 5: DHT Protocol](https://www.bittorrent.org/beps/bep_0005.html)
//! - [BEP 12: Multitracker Metadata Extension](https://www.bittorrent.org/beps/bep_0012.html)
//! - [BEP 19: WebSeed - HTTP/FTP Seeding (GetRight style)](https://bittorrent.org/beps/bep_0019.html)
//! - [BEP 52: BitTorrent v2](https://www.bittorrent.org/beps/bep_0052.html)
//!
//! ...
//!
//! ## Example
//! ```rust
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let data = std::fs::read("resources/Books.torrent")?;
//!
//!     // Parse torrent metadata
//!     let metainfo = MetaInfo::from_bytes(&data)?;
//!
//!     if let Some(ref pieces) = metainfo.info.pieces {
//!         println!("Piece hashes:");
//!         for (i, hash) in pieces.iter().enumerate() {
//!             println!("{i}. {}", hash.hex());
//!         }
//!     }
//!
//!     if let Some(ref files) = metainfo.info.files {
//!         println!("\nFiles:");
//!         for file in files.iter() {
//!             println!("Path: {:?}, Length: {}", file.path, file.length);
//!         }
//!     }
//!
//!     if let Some(ref file_tree) = metainfo.info.file_tree {
//!         println!("\nFile tree:");
//!         for entry in file_tree.iter() {
//!             println!(
//!                 "Path: {:?}, Length: {}, Hash: {:?}",
//!                 entry.path,
//!                 entry.length,
//!                 entry.pieces_root.hex()
//!             );
//!         }
//!     }
//!
//!     println!("\nInfo hash: {:?}", metainfo.info_hash.hex());
//!     println!("Root directory: {:?}", metainfo.info.name);
//!     println!("Number of pieces: {}", metainfo.info.num_pieces());
//!
//!     if let Some(ref announce) = metainfo.announce {
//!         println!("Announce URL: {announce:?}");
//!     }
//!     if let Some(ref announce_list) = metainfo.announce_list {
//!         println!("Announce list: {announce_list:?}");
//!     }
//!
//!     println!("Meta version: {}", metainfo.info.meta_version());
//!     println!("Creation date: {:?}", metainfo.creation_date);
//!
//!     Ok(())
//! }
//! ```
mod files;
mod filetree;
mod info;
mod metainfo;
mod pieces;

pub use files::*;
pub use filetree::*;
pub use info::*;
pub use metainfo::*;
pub use pieces::*;
