use crate::{
    error::Error,
    util::{SHA256_HASH_LEN, Sha256Hash},
};
use bendy::decoding::{Error as BendyError, FromBencode, Object};
use std::{collections::BTreeMap, convert::TryInto, path::PathBuf, result::Result as StdResult};

/// File/directory structure as in BEP 52.
/// - `Dir` maps UTF-8 path components to subtrees.
/// - `File` stores byte length and SHA2-256 merkle root (`pieces_root`).
///
/// Source:
/// * [BEP 52: The BitTorrent Protocol Specification v2 (info-dictionary)](https://bittorrent.org/beps/bep_0052.html#info-dictionary)
#[derive(Debug, Clone)]
pub enum FileTree {
    Dir(BTreeMap<String, FileTree>),
    File {
        length: u64,
        pieces_root: Sha256Hash,
    },
}

impl FileTree {
    /// Sum of all file sizes in the tree.
    pub fn total_length(&self) -> u64 {
        match self {
            FileTree::File { length, .. } => *length,
            FileTree::Dir(entries) => entries.values().map(Self::total_length).sum(),
        }
    }

    /// Iterator over all files with paths.
    pub fn iter(&self) -> FileTreeIter<'_> {
        match self {
            FileTree::Dir(entries) => FileTreeIter {
                stack: vec![(PathBuf::new(), entries.iter())],
            },
            FileTree::File { .. } => FileTreeIter::empty(),
        }
    }
}

/// A single file entry returned by `FileTreeIter`.
#[derive(Debug, Clone)]
pub struct FileTreeIterItem {
    pub path: PathBuf,
    pub length: u64,
    pub pieces_root: Sha256Hash,
}

pub struct FileTreeIter<'a> {
    stack: Vec<(
        PathBuf,
        std::collections::btree_map::Iter<'a, String, FileTree>,
    )>,
}

impl<'a> FileTreeIter<'a> {
    fn empty() -> Self {
        Self { stack: Vec::new() }
    }
}

impl<'a> Iterator for FileTreeIter<'a> {
    type Item = FileTreeIterItem;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((current_path, mut dir_iter)) = self.stack.pop() {
            if let Some((entry_name, entry)) = dir_iter.next() {
                self.stack.push((current_path.clone(), dir_iter));
                let entry_path = current_path.join(entry_name);
                match entry {
                    FileTree::File {
                        length,
                        pieces_root,
                    } => {
                        return Some(FileTreeIterItem {
                            path: entry_path,
                            length: *length,
                            pieces_root: pieces_root.clone(),
                        });
                    }
                    FileTree::Dir(sub) => {
                        self.stack.push((entry_path, sub.iter()));
                    }
                }
            }
        }

        None
    }
}

impl FromBencode for FileTree {
    const EXPECTED_RECURSION_DEPTH: usize = 2048;

    fn decode_bencode_object(object: Object) -> StdResult<Self, BendyError> {
        let mut dict = object.try_into_dictionary()?;

        let mut file_meta = None;
        let mut directory_entries = None;

        while let Some((key, value)) = dict.next_pair()? {
            if key.is_empty() {
                file_meta = Some(decode_file_meta_bencode_object(value)?);
            } else {
                let key_str = String::from_utf8(key.to_vec())
                    .map_err(|e| BendyError::malformed_content(e))?;
                let child_tree = FileTree::decode_bencode_object(value)?;

                directory_entries
                    .get_or_insert_with(BTreeMap::new)
                    .insert(key_str, child_tree);
            }
        }

        if let Some((length, pieces_root)) = file_meta {
            return Ok(FileTree::File {
                length,
                pieces_root,
            });
        }
        if let Some(dir) = directory_entries {
            return Ok(FileTree::Dir(dir));
        }

        Err(BendyError::missing_field("filetree"))
    }
}

#[inline]
fn decode_file_meta_bencode_object(object: Object) -> StdResult<(u64, Sha256Hash), BendyError> {
    let mut dict = object.try_into_dictionary()?;

    let mut length = None;
    let mut pieces_root = None;

    while let Some((key, value)) = dict.next_pair()? {
        match key {
            b"length" => length = Some(u64::decode_bencode_object(value)?),
            b"pieces root" => {
                pieces_root = Some(
                    value
                        .try_into_bytes()
                        .and_then(|v| {
                            TryInto::<[u8; SHA256_HASH_LEN]>::try_into(v).map_err(|_| {
                                BendyError::malformed_content(Error::Bencode(
                                    "expected sha256".into(),
                                ))
                            })
                        })
                        .map(Sha256Hash::from)?,
                )
            }
            _ => {}
        }
    }

    let length = length.ok_or_else(|| BendyError::missing_field("file_tree.length"))?;
    let pieces_root =
        pieces_root.ok_or_else(|| BendyError::missing_field("file_tree.pieces_root"))?;

    Ok((length, pieces_root))
}
