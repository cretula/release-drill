// SPDX-License-Identifier: AGPL-3.0-only
//! Throwaway package for drills of cretula's release process. It holds no
//! cretula code: one function, so that there is something to package,
//! test and sign.

/// 32-bit FNV-1a hash of `data`.
pub fn fnv1a32(data: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &b in data {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::fnv1a32;

    #[test]
    fn empty_input_is_the_offset_basis() {
        assert_eq!(fnv1a32(b""), 0x811c_9dc5);
    }
}
