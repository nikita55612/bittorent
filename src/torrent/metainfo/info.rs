/// https://wiki.theory.org/BitTorrentSpecification#Metainfo_File_Structure
use super::{files::Files, filetree::FileTree, pieces::Pieces};
use bendy::decoding::{Error as BendyError, FromBencode, Object, ResultExt};
use std::result::Result as StdResult;

/// Represents the `info` dictionary of a .torrent file.
///
/// This structure combines fields from both BEP 3 (BitTorrent v1) and BEP 52
/// (BitTorrent v2). Depending on the torrent's version, either `length` and
/// `files` (v1) or `file_tree` (v2) will be populated.
///
/// Sources:
/// * [BitTorrentSpecification (Info_Dictionary)](https://wiki.theory.org/BitTorrentSpecification#Info_Dictionary)
/// * [BEP 3: The BitTorrent Protocol Specification](https://bittorrent.org/beps/bep_0003.html)
/// * [BEP 52: The BitTorrent Protocol Specification v2](https://bittorrent.org/beps/bep_0052.html)
#[derive(Debug, Clone)]
pub struct Info {
    /// Name of the torrent (directory name for multi-file, file name for single-file).
    pub name: String,

    /// Size of each piece in bytes.
    pub piece_length: u64,

    /// Piece hashes (v1) or omitted in v2 unless both are present for hybrid torrents.
    pub pieces: Option<Pieces>,

    /// Total length (v1 single-file torrents).
    pub length: Option<u64>,

    /// List of files (v1 multi-file torrents).
    pub files: Option<Files>,

    /// File tree structure (v2 torrents).
    pub file_tree: Option<FileTree>,

    // Whether this torrent is marked as private (tracker-only, no DHT/PEX).
    private: Option<bool>,

    // Metadata version (1 for v1, 2 for v2).
    meta_version: Option<i32>,
}

impl Info {
    /// Returns the total size of the torrent in bytes.
    ///
    /// Uses `length` for single-file v1 torrents, sums `files` for multi-file v1,
    /// or sums `file_tree` for v2.
    pub fn total_length(&self) -> u64 {
        if let Some(length) = self.length {
            return length;
        }
        if let Some(ref files) = self.files {
            return files.total_length();
        }
        self.file_tree.as_ref().map_or(0, FileTree::total_length)
    }

    /// Returns the total number of pieces in the torrent.
    pub fn num_pieces(&self) -> usize {
        ((self.total_length() + self.piece_length - 1) / self.piece_length) as usize
    }

    /// Returns the metadata version, defaulting to 1 if unspecified.
    pub fn meta_version(&self) -> i32 {
        self.meta_version.unwrap_or(1)
    }

    /// Returns true if the torrent is marked as private.
    pub fn is_private(&self) -> bool {
        self.private.unwrap_or_default()
    }
}

impl FromBencode for Info {
    const EXPECTED_RECURSION_DEPTH: usize = 4096;

    fn decode_bencode_object(object: Object) -> StdResult<Self, BendyError> {
        let mut dict = object.try_into_dictionary()?;

        let mut name = None;
        let mut piece_length = None;
        let mut pieces = None;
        let mut length = None;
        let mut files = None;
        let mut file_tree = None;
        let mut private = None;
        let mut meta_version = None;

        while let Some((key, value)) = dict.next_pair()? {
            match key {
                b"name" => {
                    name = Some(String::decode_bencode_object(value).context("name")?);
                }
                b"piece length" => {
                    piece_length = Some(u64::decode_bencode_object(value).context("piece_length")?);
                }
                b"pieces" => {
                    pieces = Some(Pieces::decode_bencode_object(value).context("pieces")?);
                }
                b"length" => {
                    length = Some(u64::decode_bencode_object(value).context("length")?);
                }
                b"files" => {
                    files = Some(Files::decode_bencode_object(value).context("files")?);
                }
                b"file tree" => {
                    file_tree = Some(FileTree::decode_bencode_object(value).context("file_tree")?);
                }
                b"private" => {
                    private = Some(i64::decode_bencode_object(value).context("private")? != 0);
                }
                b"meta version" => {
                    meta_version = Some(i32::decode_bencode_object(value).context("meta_version")?);
                }
                _ => {}
            }
        }

        let name = name.ok_or_else(|| BendyError::missing_field("name"))?;
        let piece_length = piece_length.ok_or_else(|| BendyError::missing_field("piece length"))?;

        Ok(Self {
            name,
            piece_length,
            pieces,
            length,
            files,
            file_tree,
            private,
            meta_version,
        })
    }
}
