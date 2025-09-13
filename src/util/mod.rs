mod hash;

pub use hash::*;

#[inline(always)]
pub fn as_arr<const N: usize>(s: &[u8]) -> &[u8; N] {
    unsafe { &*(s.as_ptr() as *const [u8; N]) }
}
