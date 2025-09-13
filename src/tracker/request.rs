use crate::{error::Result, peer::peerid::PeerID, torrent::infohash::InfoHash};
use std::io::Write as IoWrite;

// pub type Bep15TransactionID = i32;

// static GLOBAL_TID_COUNTER: AtomicI32 = AtomicI32::new(42);

// pub fn fetch_add_bep15_transaction_id() -> Bep15TransactionID {
//     GLOBAL_TID_COUNTER.fetch_add(1, Ordering::SeqCst)
// }

const END_OF_OPTIONS_OPTION_TYPE: u8 = 0x00;
const NOP_OPTION_TYPE: u8 = 0x01;
const URL_DATA_OPTION_TYPE: u8 = 0x02;

pub fn write_bep41_url_data<W: IoWrite>(mut writer: W, path_query: &[u8]) -> Result<()> {
    if path_query.is_empty() {
        writer.write_all(&[URL_DATA_OPTION_TYPE, 0])?;
        writer.write_all(&[END_OF_OPTIONS_OPTION_TYPE])?;
        return Ok(());
    }

    let mut total_written = 0;
    for chunk in path_query.chunks(255) {
        let chunk_len = chunk.len();

        writer.write_all(&[URL_DATA_OPTION_TYPE, chunk_len as u8])?;
        writer.write_all(chunk)?;
        total_written += 2 + chunk_len;
    }

    let pad_needed = (4 - (total_written % 4)) % 4;
    for _ in 0..pad_needed {
        writer.write_all(&[NOP_OPTION_TYPE])?;
    }

    writer.write_all(&[END_OF_OPTIONS_OPTION_TYPE])?;
    Ok(())
}
