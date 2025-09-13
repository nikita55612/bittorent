/// https://wiki.theory.org/BitTorrentSpecification#Metainfo_File_Structure
use super::info::Info;
use crate::{
    error::{Error, Result},
    torrent::infohash::InfoHash,
    util::{SHA256_HASH_LEN, Sha1Hash, Sha256Hash, as_arr},
};
use bendy::decoding::{Error as BendyError, FromBencode, Object, ResultExt};
use std::collections::BTreeMap;
use std::result::Result as StdResult;

/// List of tracker tiers (BEP 12).
pub type AnnounceList = Vec<Vec<String>>;

/// DHT bootstrap nodes (BEP 5).
pub type Nodes = Vec<(String, u16)>;

/// Piece layers for v2 torrents (BEP 52).
pub type PieceLayers = BTreeMap<Sha256Hash, Vec<Sha256Hash>>;

/// Represents the top-level metainfo dictionary in a .torrent file.
///
/// Contains the `info` dictionary (BEP 3/BEP 52), tracker lists, DHT nodes,
/// optional metadata like comments and creation date, and version-specific fields.
///
/// Sources:
/// * [BitTorrentSpecification (Info_Dictionary)](https://wiki.theory.org/BitTorrentSpecification#Info_Dictionary)
/// * [BEP 3: The BitTorrent Protocol Specification](https://bittorrent.org/beps/bep_0003.html)
/// * [BEP 5: DHT Protocol (torrent-file-extensions)](https://bittorrent.org/beps/bep_0005.html#torrent-file-extensions)
/// * [BEP 52: The BitTorrent Protocol Specification v2](https://bittorrent.org/beps/bep_0052.html)
/// * [BEP 12: Multitracker Metadata Extension](https://bittorrent.org/beps/bep_0012.html)
#[derive(Debug, Clone)]
pub struct MetaInfo {
    /// Computed info hash: SHA1 for v1, SHA256 for v2.
    pub info_hash: InfoHash,

    /// The decoded `info` dictionary.
    pub info: Info,

    // Tracker URL (BEP 3).
    pub announce: Option<String>,

    // Tracker URLs (BEP 12).
    pub announce_list: Option<AnnounceList>,

    /// v2 piece layers mapping file root hash → piece hashes.
    pub piece_layers: Option<PieceLayers>,

    /// DHT bootstrap nodes.
    pub nodes: Option<Nodes>,

    /// List of web seeds (BEP 19).
    pub url_list: Option<Vec<String>>,

    pub comment: Option<String>,

    pub created_by: Option<String>,

    pub creation_date: Option<i64>,
}

impl MetaInfo {
    /// Parses metainfo from raw bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(Self::from_bencode(bytes)?)
    }
}

impl FromBencode for MetaInfo {
    const EXPECTED_RECURSION_DEPTH: usize = 4096;

    fn decode_bencode_object(object: Object) -> StdResult<Self, BendyError> {
        let mut dict = object.try_into_dictionary()?;

        let mut info = None;
        let mut raw_info = None;
        let mut announce = None;
        let mut announce_list = None;
        let mut piece_layers = None;
        let mut nodes = None;
        let mut url_list = None;
        let mut comment = None;
        let mut created_by = None;
        let mut creation_date = None;

        while let Some((key, value)) = dict.next_pair()? {
            match key {
                b"info" => {
                    raw_info = Some(
                        value
                            .try_into_dictionary()?
                            .into_raw()
                            .context("info_hash")?,
                    );
                    info = Some(Info::from_bencode(raw_info.as_ref().unwrap()).context("info")?);
                }
                b"announce" => {
                    announce = Some(String::decode_bencode_object(value).context("announce")?);
                }
                b"announce-list" => {
                    announce_list =
                        Some(AnnounceList::decode_bencode_object(value).context("announce_list")?);
                }
                b"piece layers" => {
                    piece_layers =
                        Some(decode_piece_layers_bencode_object(value).context("piece_layers")?);
                }
                b"nodes" => {
                    nodes = Some(decode_nodes_bencode_object(value).context("nodes")?);
                }
                b"url-list" => {
                    url_list =
                        Some(Vec::<String>::decode_bencode_object(value).context("url_list")?);
                }
                b"comment" => {
                    comment = Some(String::decode_bencode_object(value).context("comment")?);
                }
                b"created by" => {
                    created_by = Some(String::decode_bencode_object(value).context("created_by")?);
                }
                b"creation date" => {
                    creation_date =
                        Some(i64::decode_bencode_object(value).context("creation_date")?);
                }
                _ => {}
            }
        }

        let raw_info = raw_info.ok_or_else(|| BendyError::missing_field("info"))?;
        let info = info.unwrap();
        let info_hash = match info.meta_version() {
            2 => InfoHash::V2(Sha256Hash::from_bytes(raw_info)),
            _ => InfoHash::V1(Sha1Hash::from_bytes(raw_info)),
        };

        Ok(Self {
            info_hash,
            info,
            announce,
            announce_list,
            piece_layers,
            nodes,
            url_list,
            comment,
            created_by,
            creation_date,
        })
    }
}

#[inline]
fn decode_piece_layers_bencode_object(object: Object) -> StdResult<PieceLayers, BendyError> {
    let mut dict = object.try_into_dictionary()?;

    let mut piece_layers = PieceLayers::new();

    while let Some((key, value)) = dict.next_pair()? {
        let pieces_root = TryInto::<[u8; SHA256_HASH_LEN]>::try_into(key)
            .map_err(|_| BendyError::malformed_content(Error::Bencode("expected sha256".into())))
            .map(Sha256Hash::from)?;
        let pieces = value.try_into_bytes().map(|v| {
            v.chunks_exact(SHA256_HASH_LEN)
                .map(|h| Sha256Hash::from(*as_arr(h)))
                .collect()
        })?;

        piece_layers.insert(pieces_root, pieces);
    }

    Ok(piece_layers)
}

#[inline]
fn decode_nodes_bencode_object(object: Object) -> StdResult<Nodes, BendyError> {
    let mut list = object.try_into_list()?;

    let mut nodes = Nodes::new();

    while let Some(item) = list.next_object()? {
        let mut inner = item.try_into_list()?;

        let addr = inner
            .next_object()?
            .and_then(|v| String::decode_bencode_object(v).ok())
            .ok_or(BendyError::missing_field("node.addr"))?;
        let ip = inner
            .next_object()?
            .and_then(|v| u16::decode_bencode_object(v).ok())
            .ok_or(BendyError::missing_field("node.port"))?;

        nodes.push((addr, ip));
    }

    Ok(nodes)
}

// По традиции большинство трекеров поддерживают другую форму запроса, которая запрашивает состояние конкретного торрента (или всех торрентов), управляемых трекером. Этот запрос называется «страницей парсинга», поскольку он автоматизирует утомительный процесс «сбора экрана» со страницы статистики трекера.

// URL-адрес для сбора данных также представляет собой метод HTTP GET, аналогичный описанному выше. Однако базовый URL-адрес отличается. Чтобы получить URL-адрес для сбора данных, выполните следующие действия: начните с URL-адреса анонса. Найдите в нём последний символ «/». Если текст, следующий сразу за этим символом «/», не является словом «announce», это будет воспринято как признак того, что данный трекер не поддерживает соглашение о сборе данных. Если поддерживает, замените «announce» на «scrape», чтобы найти страницу сбора данных.

// Примеры: (объявить URL -> извлечь URL)

//   ~http://example.com/announce -> ~http://example.com/scrape
//   ~http://example.com/x/announce -> ~http://example.com/x/scrape
//   ~http://example.com/announce.php -> ~http://example.com/scrape.php
//   ~http://example.com/a -> (сбор данных не поддерживается)
//   ~http://example.com/announce?x2%0644 -> ~http://example.com/scrape?x2%0644
//   ~http://example.com/announce?x=2/4 -> (сбор данных не поддерживается)
//   ~http://example.com/x%064announce -> (сбор данных не поддерживается)
