//! `UUIDv5` (RFC 9562) in the URL namespace: the link of a footprint to its part (cuprite 7.20).

/// SHA-1 (RFC 3174) of `data`.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut state: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend(((data.len() as u64) * 8).to_be_bytes());
    for block in 0..msg.len() / 64 {
        let mut sched = [0_u32; 80];
        for (i, wi) in sched.iter_mut().enumerate().take(16) {
            let at = block * 64 + i * 4;
            *wi = u32::from_be_bytes([msg[at], msg[at + 1], msg[at + 2], msg[at + 3]]);
        }
        for i in 16..80 {
            sched[i] = (sched[i - 3] ^ sched[i - 8] ^ sched[i - 14] ^ sched[i - 16]).rotate_left(1);
        }
        let mut v = state;
        for (i, wi) in sched.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((v[1] & v[2]) | (!v[1] & v[3]), 0x5A82_7999),
                20..=39 => (v[1] ^ v[2] ^ v[3], 0x6ED9_EBA1),
                40..=59 => ((v[1] & v[2]) | (v[1] & v[3]) | (v[2] & v[3]), 0x8F1B_BCDC),
                _ => (v[1] ^ v[2] ^ v[3], 0xCA62_C1D6),
            };
            let t = v[0]
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(v[4])
                .wrapping_add(k)
                .wrapping_add(*wi);
            v = [t, v[0], v[1].rotate_left(30), v[2], v[3]];
        }
        for (x, y) in state.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    let mut out = [0_u8; 20];
    for (i, x) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

/// Lowercase hex of `bytes`.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut s = String::new();
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// `6ba7b811-9dad-11d1-80b4-00c04fd430c8`, the URL namespace.
const NAMESPACE_URL: [u8; 16] = [
    0x6b, 0xa7, 0xb8, 0x11, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8,
];

/// The `UUIDv5` of `name` in the URL namespace, lowercase, hyphenated.
pub(crate) fn v5_url(name: &str) -> String {
    let mut input = NAMESPACE_URL.to_vec();
    input.extend(name.as_bytes());
    let mut b = [0_u8; 16];
    b.copy_from_slice(&sha1(&input)[..16]);
    b[6] = (b[6] & 0x0f) | 0x50;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex = hex(&b);
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_matches_the_rfc_vectors() {
        let hex = |d: &[u8]| hex(&sha1(d));
        assert_eq!(hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(hex(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(
            hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
    }

    #[test]
    fn a_link_uuid_is_the_v5_of_the_board_and_path() {
        assert_eq!(
            v5_url("cuprite:blink/d1"),
            "c0d4a69d-2fc3-5b21-9bad-f85905ffae91"
        );
    }
}
