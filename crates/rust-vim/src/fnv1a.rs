//! 64-bit FNV-1a, the checksum of the edit journal and of save backup records.
//! Changing it changes both on-disk formats.

pub(crate) const OFFSET_BASIS: u64 = 0xcbf29ce484222325;

/// Continue the hash `hash` over `bytes`.
pub(crate) fn extend(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    hash
}
