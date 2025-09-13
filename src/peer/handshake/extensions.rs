use std::{
    io::Write,
    ops::{Deref, DerefMut},
};

use crate::error::Result;

/// Number of extension bytes in handshake.
pub const NUM_EXTENSION_BYTES: usize = 8;

/// BitTorrent handshake extension bits.
///
/// The 8 reserved bytes in the handshake contain feature flags.
/// Each bit represents support for a specific protocol extension.
///
/// | Bit index | Extension Name       | BEP   | Description                          |
/// |-----------|----------------------|-------|--------------------------------------|
/// | 20        | DHT                  | BEP 5 | Distributed Hash Table support       |
/// | 43        | FAST                 | BEP 6 | Fast extension for peers             |
/// | 44        | EXTENSION_PROTOCOL   | BEP 10| Extended messaging after handshake   |
/// | 48        | UTP                  | BEP 29| µTP protocol over UDP                |
/// | 63        | HOLEPUNCH            |  -    | NAT traversal / holepunching         |
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extension {
    DHT = 20,
    Fast = 43,
    ExtensionProtocol = 44,
    Utp = 48,
    Holepunch = 63,
}

impl Extension {
    /// Returns an iterator over all known extensions in this enum.
    pub fn iter_all() -> impl Iterator<Item = Extension> {
        [
            Extension::DHT,
            Extension::Fast,
            Extension::ExtensionProtocol,
            Extension::Utp,
            Extension::Holepunch,
        ]
        .into_iter()
    }
}

/// Represents the extension bytes field in handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extensions([u8; NUM_EXTENSION_BYTES]);

impl Extensions {
    /// Write extension bytes into the given writer.
    pub fn write_bytes<W: Write>(&self, mut writer: W) -> Result<()> {
        Ok(writer.write_all(self.as_ref())?)
    }

    /// Checks if the given extension bit is set.
    pub fn has(&self, ext: Extension) -> bool {
        let bit = ext as u8;
        let byte_index = (bit / 8) as usize;
        let bit_index = bit % 8;
        (self.0[byte_index] & (1 << bit_index)) != 0
    }

    /// Sets (enables) the given extension bit.
    pub fn set(&mut self, ext: Extension) {
        let bit = ext as u8;
        let byte_index = (bit / 8) as usize;
        let bit_index = bit % 8;
        self.0[byte_index] |= 1 << bit_index;
    }

    /// Clears (disables) the given extension bit.
    pub fn clear(&mut self, ext: Extension) {
        let bit = ext as u8;
        let byte_index = (bit / 8) as usize;
        let bit_index = bit % 8;
        self.0[byte_index] &= !(1 << bit_index);
    }

    /// Resets all extension bits to zero.
    pub fn clear_all(&mut self) {
        self.0 = [0u8; NUM_EXTENSION_BYTES];
    }

    /// Returns an iterator over all enabled extensions (from the known set).
    pub fn enabled_extensions(&self) -> impl Iterator<Item = Extension> + '_ {
        Extension::iter_all().filter(move |&ext| self.has(ext))
    }
}

impl Deref for Extensions {
    type Target = [u8; NUM_EXTENSION_BYTES];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Extensions {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl AsRef<[u8]> for Extensions {
    /// Get extension bytes as a slice.
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl From<[u8; NUM_EXTENSION_BYTES]> for Extensions {
    fn from(value: [u8; NUM_EXTENSION_BYTES]) -> Self {
        Self(value)
    }
}

impl Default for Extensions {
    /// Default extension bytes are all zeros.
    fn default() -> Self {
        Self([0u8; NUM_EXTENSION_BYTES])
    }
}
