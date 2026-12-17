//! The loadable bytes of a firmware image and their SHA-256 (lithos 11.11 differential cases).
//!
//! The runner compares "the bytes a programmer writes to the part": the file bytes of every
//! `PT_LOAD` segment of the ELF32 image, in program-header order. Debug information and section
//! headers are not loadable and are not compared (CANON K80 clause 17).

use std::fmt::Write;

/// SHA-256 of `data`, lower-case hex (FIPS 180-4).
#[allow(clippy::too_many_lines, clippy::chunks_exact_to_as_chunks)] // FIPS 180-4 round tables, one pass
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_be_bytes());
    for block in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (slot, add) in h.iter_mut().zip(v) {
            *slot = slot.wrapping_add(add);
        }
    }
    h.iter().fold(String::with_capacity(64), |mut out, x| {
        write!(out, "{x:08x}").ok();
        out
    })
}

/// A little-endian field of `bytes` at `at`, or an error naming the field.
fn field(bytes: &[u8], at: usize, len: usize, what: &str) -> Result<u64, String> {
    let end = at
        .checked_add(len)
        .filter(|e| *e <= bytes.len())
        .ok_or_else(|| format!("ELF image truncated at {what}"))?;
    Ok(bytes[at..end]
        .iter()
        .rev()
        .fold(0u64, |acc, b| (acc << 8) | u64::from(*b)))
}

/// The concatenated file bytes of the `PT_LOAD` segments of an ELF32 little-endian image.
///
/// # Errors
/// Not an ELF32 little-endian file, a truncated header or segment, or no loadable segment (an
/// image with nothing loadable is refused, never treated as equal to another empty image).
pub fn loadable_bytes(elf: &[u8]) -> Result<Vec<u8>, String> {
    if elf.get(..4) != Some(b"\x7fELF") {
        return Err("not an ELF file".to_owned());
    }
    if elf.get(4) != Some(&1) || elf.get(5) != Some(&1) {
        return Err("not an ELF32 little-endian image".to_owned());
    }
    let phoff = field(elf, 0x1c, 4, "e_phoff")?;
    let phentsize = field(elf, 0x2a, 2, "e_phentsize")?;
    let phnum = field(elf, 0x2c, 2, "e_phnum")?;
    let mut out = Vec::new();
    let mut loads = 0usize;
    for i in 0..phnum {
        let ph = usize::try_from(phoff + i * phentsize).map_err(|e| e.to_string())?;
        if field(elf, ph, 4, "p_type")? != 1 {
            continue;
        }
        let off = usize::try_from(field(elf, ph + 4, 4, "p_offset")?).map_err(|e| e.to_string())?;
        let size =
            usize::try_from(field(elf, ph + 16, 4, "p_filesz")?).map_err(|e| e.to_string())?;
        let end = off
            .checked_add(size)
            .filter(|e| *e <= elf.len())
            .ok_or_else(|| "ELF segment runs past the end of the file".to_owned())?;
        out.extend_from_slice(&elf[off..end]);
        loads += 1;
    }
    if loads == 0 {
        return Err("ELF image has no PT_LOAD segment".to_owned());
    }
    Ok(out)
}

/// The golden form of an image: `sha256:<hex>` of its loadable bytes.
///
/// # Errors
/// As [`loadable_bytes`].
pub fn image_hash(elf: &[u8]) -> Result<String, String> {
    Ok(format!("sha256:{}", sha256_hex(&loadable_bytes(elf)?)))
}
