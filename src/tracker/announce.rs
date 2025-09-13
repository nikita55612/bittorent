use crate::{error::Result, peer::peerid::PeerID, torrent::infohash::InfoHash};
use std::{fmt::Write as FmtWrite, io::Write as IoWrite};

pub const BEP15_ANNOUNCE_REQUEST_LEN: usize = 98;

const BEP15_ANNOUNCE_ID: u32 = 1;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Event {
    Completed,
    Started,
    Stopped,

    #[default]
    None,
}

impl Event {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "",
            Self::Completed => "completed",
            Self::Started => "started",
            Self::Stopped => "stopped",
        }
    }

    pub fn as_int(&self) -> i32 {
        match self {
            Self::None => 0,
            Self::Completed => 1,
            Self::Started => 2,
            Self::Stopped => 3,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AnnounceParams<'a> {
    pub info_hash: &'a InfoHash,
    pub peer_id: &'a PeerID,
    pub port: u16,
    pub uploaded: u64,
    pub downloaded: u64,
    pub left: u64,
    pub compact: Option<bool>,
    pub no_peer_id: Option<bool>,
    pub event: Option<Event>,
    pub ip: Option<String>,
    pub numwant: Option<u32>,
    pub key: Option<u32>,
    pub tracker_id: Option<String>,
}

impl<'a> AnnounceParams<'a> {
    pub fn new(
        info_hash: &'a InfoHash,
        peer_id: &'a PeerID,
        port: u16,
        uploaded: u64,
        downloaded: u64,
        left: u64,
    ) -> Self {
        Self {
            info_hash,
            peer_id,
            port,
            uploaded,
            downloaded,
            left,
            compact: None,
            no_peer_id: None,
            event: None,
            ip: None,
            numwant: None,
            key: None,
            tracker_id: None,
        }
    }

    // Offset  Size    Name    Value
    // 0       64-bit integer  connection_id
    // 8       32-bit integer  action          1 // announce
    // 12      32-bit integer  transaction_id
    // 16      20-byte string  info_hash
    // 36      20-byte string  peer_id
    // 56      64-bit integer  downloaded
    // 64      64-bit integer  left
    // 72      64-bit integer  uploaded
    // 80      32-bit integer  event           0 // 0: none; 1: completed; 2: started; 3: stopped
    // 84      32-bit integer  IP address      0 // default
    // 88      32-bit integer  key
    // 92      32-bit integer  num_want        -1 // default
    // 96      16-bit integer  port
    // 98
    pub fn write_bep15_bytes<W: IoWrite>(
        &self,
        mut writer: W,
        connection_id: u64,
        transaction_id: u32,
    ) -> Result<()> {
        writer.write_all(&connection_id.to_be_bytes())?;

        writer.write_all(&BEP15_ANNOUNCE_ID.to_be_bytes())?;

        writer.write_all(&transaction_id.to_be_bytes())?;

        self.info_hash.write_truncated_bytes(&mut writer)?;
        self.peer_id.write_bytes(&mut writer)?;

        writer.write_all(&self.downloaded.to_be_bytes())?;
        writer.write_all(&self.left.to_be_bytes())?;
        writer.write_all(&self.uploaded.to_be_bytes())?;

        let event_i32 = self.event.as_ref().map_or(0, |e| e.as_int());
        writer.write_all(&event_i32.to_be_bytes())?;

        let ip = self
            .ip
            .as_ref()
            .and_then(|s| s.parse::<std::net::Ipv4Addr>().ok())
            .map(|ip| ip.to_bits())
            .unwrap_or(0);
        writer.write_all(&ip.to_be_bytes())?;

        writer.write_all(&self.key.unwrap_or(0).to_be_bytes())?;

        let numwant = self.numwant.unwrap_or(u32::MAX);
        writer.write_all(&numwant.to_be_bytes())?;

        writer.write_all(&self.port.to_be_bytes())?;

        Ok(())
    }

    pub fn write_url_query_params<W: FmtWrite>(&self, mut writer: W) -> Result<()> {
        write!(
            writer,
            "info_hash={}&peer_id={}&port={}&uploaded={}&downloaded={}&left={}",
            self.info_hash.truncated_percent_encode(),
            self.peer_id.percent_encode(),
            self.port,
            self.uploaded,
            self.downloaded,
            self.left
        )?;

        if let Some(compact) = self.compact {
            write!(writer, "&compact={}", compact as u8)?;
        }
        if let Some(no_peer_id) = self.no_peer_id {
            write!(writer, "&no_peer_id={}", no_peer_id as u8)?;
        }
        if let Some(ref event) = self.event {
            write!(writer, "&event={}", event.as_str())?;
        }
        if let Some(ref ip) = self.ip {
            write!(writer, "&ip={}", ip)?;
        }
        if let Some(numwant) = self.numwant {
            write!(writer, "&numwant={}", numwant)?;
        }
        if let Some(ref key) = self.key {
            write!(writer, "&key={}", key)?;
        }
        if let Some(ref tracker_id) = self.tracker_id {
            write!(writer, "&trackerid={}", tracker_id)?;
        }

        Ok(())
    }
}
