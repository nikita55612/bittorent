use crate::torrent::magnet::ParseError as ParseMagnetError;
use bendy::{decoding::Error as BendyDecodingError, encoding::Error as BendyEncodingError};
use std::fmt::Error as StdFmtError;
use std::io::Error as StdIoError;
use std::result::Result as StdResult;
use std::str::Utf8Error;
use thiserror::Error as ThisError;

pub type Result<T> = StdResult<T, Error>;

#[derive(ThisError, Debug)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] StdIoError),

    #[error(transparent)]
    Fmt(#[from] StdFmtError),

    #[error(transparent)]
    Utf8(#[from] Utf8Error),

    #[error("base32 decoding failed: {0}")]
    Base32Decoding(&'static str),

    #[error(transparent)]
    ParseMagnet(#[from] ParseMagnetError),

    #[error("{0}")]
    Bencode(String),
}

impl From<BendyDecodingError> for Error {
    fn from(err: bendy::decoding::Error) -> Self {
        Error::Bencode(format!("bencode decoding failed: {}", err.to_string()))
    }
}

impl From<BendyEncodingError> for Error {
    fn from(err: bendy::encoding::Error) -> Self {
        Error::Bencode(format!("bencode encoding failed: {}", err.to_string()))
    }
}
