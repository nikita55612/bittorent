use bendy::decoding::{Error as BendyError, FromBencode, Object};
use std::{ops::Deref, path::PathBuf, result::Result as StdResult};

/// Represents a list of files from a torrent's `info` dictionary.
/// Each file has a length in bytes and a path (sequence of path components).
///
/// Source:
/// * [BitTorrentSpecification (Metainfo_File_Structure)](https://wiki.theory.org/BitTorrentSpecification#Metainfo_File_Structure)
#[derive(Debug, Clone)]
pub struct Files(Vec<FileInfo>);

impl Deref for Files {
    type Target = Vec<FileInfo>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Files {
    /// Returns the sum of lengths of all files.
    pub fn total_length(&self) -> u64 {
        self.iter().map(|f| f.length).sum()
    }
}

impl FromBencode for Files {
    const EXPECTED_RECURSION_DEPTH: usize = 1;

    fn decode_bencode_object(object: Object) -> StdResult<Self, BendyError> {
        Vec::<FileInfo>::decode_bencode_object(object).map(Self)
    }
}

/// Information about a single file in a torrent.
#[derive(Debug, Clone)]
pub struct FileInfo {
    /// file size in bytes.
    pub length: u64,

    /// relative path inside the torrent, built from a list of strings.
    pub path: PathBuf,
}

impl FromBencode for FileInfo {
    const EXPECTED_RECURSION_DEPTH: usize = 1;

    fn decode_bencode_object(object: Object) -> StdResult<Self, BendyError> {
        let mut dict = object.try_into_dictionary()?;

        let mut length = None;
        let mut path = None;

        while let Some((key, value)) = dict.next_pair()? {
            match key {
                b"length" => {
                    length = Some(u64::decode_bencode_object(value)?);
                }
                b"path" => {
                    path =
                        Some(Vec::<String>::decode_bencode_object(value).map(PathBuf::from_iter)?);
                }
                _ => {}
            }
        }

        let length = length.ok_or_else(|| BendyError::missing_field("file.length"))?;
        let path = path.ok_or_else(|| BendyError::missing_field("file.path"))?;

        Ok(Self { length, path })
    }
}

// type ExtendedFileAttrs struct {
// 	Attr        string   `bencode:"attr,omitempty"`
// 	SymlinkPath []string `bencode:"symlink path,omitempty"`
// 	Sha1        string   `bencode:"sha1,omitempty"`
// }
