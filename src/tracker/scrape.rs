use crate::{error::Result, torrent::infohash::InfoHash};
use std::{fmt::Write as FmtWrite, io::Write as IoWrite};

const BEP15_SCRAPE_ID: u32 = 2;

#[derive(Debug, Clone)]
pub struct ScrapeParams<'a> {
    pub info_hashes: Vec<&'a InfoHash>,
}

impl<'a> ScrapeParams<'a> {
    /// Offset   Size    Name
    /// 0        64-bit  connection_id
    /// 8        32-bit  action (2)
    /// 12       32-bit  transaction_id
    /// 16       20*N    info_hash[]
    pub fn write_bep15_bytes<W: IoWrite>(
        &self,
        mut writer: W,
        connection_id: u64,
        transaction_id: u32,
    ) -> Result<()> {
        writer.write_all(&connection_id.to_be_bytes())?;
        writer.write_all(&BEP15_SCRAPE_ID.to_be_bytes())?;
        writer.write_all(&transaction_id.to_be_bytes())?;

        for ih in self.info_hashes.iter() {
            ih.write_truncated_bytes(&mut writer)?;
        }

        Ok(())
    }

    pub fn write_url_query_params<W: FmtWrite>(&self, mut writer: W) -> Result<()> {
        let mut iterator = self.info_hashes.iter();
        if let Some(info_hash) = iterator.next() {
            write!(writer, "info_hash={}", info_hash.truncated_percent_encode())?;
        }
        for info_hash in iterator {
            write!(
                writer,
                "&info_hash={}",
                info_hash.truncated_percent_encode()
            )?;
        }

        Ok(())
    }
}
