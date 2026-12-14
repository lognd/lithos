//! The ELF image writer (LK6; 29.5.7 Image form, decision N14-Q238).
//!
//! ELF32, little-endian, `ET_EXEC`, `EM_ARM`. One `PT_LOAD` per maximal run of contiguous placed
//! bytes with the same flags; the execute flag exactly on `code`; the segment of the `vectors`
//! section first, the others in ascending address. A `data` load image is a segment at its load
//! address. No section headers. `e_entry` is word 1 of the `vectors` section where there is one.

/// Bytes placed at an address.
pub(crate) struct Chunk {
    /// The address of the first byte.
    pub addr: u64,
    /// The bytes, relocated.
    pub bytes: Vec<u8>,
    /// Bytes of a `code` section.
    pub exec: bool,
    /// The `vectors` section.
    pub vectors: bool,
}

/// Everything with file bytes.
pub(crate) struct Placed {
    /// In any order; the writer sorts them.
    pub chunks: Vec<Chunk>,
}

const EHSIZE: u32 = 52;
const PHENTSIZE: u32 = 32;
const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const PF_R: u32 = 4;
const EM_ARM: u16 = 40;
const ET_EXEC: u16 = 2;
/// `EF_ARM_EABI_VER5`.
const EF_ARM: u32 = 0x0500_0000;
const SEG_ALIGN: u32 = 4;

struct Segment {
    addr: u32,
    bytes: Vec<u8>,
    exec: bool,
    vectors: bool,
}

fn u32_of(x: u64) -> u32 {
    u32::try_from(x).expect("a 32-bit address (regions of a 32-bit space)")
}

fn segments(mut chunks: Vec<Chunk>) -> Vec<Segment> {
    chunks.sort_by_key(|c| c.addr);
    let mut segs: Vec<Segment> = Vec::new();
    for c in chunks {
        if c.bytes.is_empty() && !c.vectors {
            continue;
        }
        let addr = u32_of(c.addr);
        if let Some(last) = segs.last_mut() {
            let end = u64::from(last.addr) + last.bytes.len() as u64;
            if end == c.addr && last.exec == c.exec {
                last.bytes.extend_from_slice(&c.bytes);
                last.vectors |= c.vectors;
                continue;
            }
        }
        segs.push(Segment {
            addr,
            bytes: c.bytes,
            exec: c.exec,
            vectors: c.vectors,
        });
    }
    // The `vectors` segment first, the rest in ascending address (stable).
    segs.sort_by_key(|s| !s.vectors);
    segs
}

fn put16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// The ELF image of the placed chunks.
pub(crate) fn write_elf(placed: Placed) -> Vec<u8> {
    let segs = segments(placed.chunks);
    let entry = segs
        .iter()
        .find(|s| s.vectors)
        .and_then(|s| s.bytes.get(4..8))
        .map_or(0, |w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]));
    let phnum = u16::try_from(segs.len()).expect("fewer than 65536 segments");

    // File offsets: each segment's offset is congruent to its address modulo SEG_ALIGN.
    let mut off = EHSIZE + PHENTSIZE * u32::from(phnum);
    let mut offsets = Vec::with_capacity(segs.len());
    for s in &segs {
        let a = SEG_ALIGN;
        let want = s.addr % a;
        off += (want + a - off % a) % a;
        offsets.push(off);
        off += u32::try_from(s.bytes.len()).expect("a segment under 4 GiB");
    }

    let mut out = Vec::with_capacity(off as usize);
    // e_ident: magic, ELFCLASS32, ELFDATA2LSB, EV_CURRENT, ELFOSABI_NONE, pad.
    out.extend_from_slice(&[0x7f, b'E', b'L', b'F', 1, 1, 1, 0]);
    out.extend_from_slice(&[0; 8]);
    put16(&mut out, ET_EXEC);
    put16(&mut out, EM_ARM);
    put32(&mut out, 1); // e_version
    put32(&mut out, entry);
    put32(&mut out, if phnum == 0 { 0 } else { EHSIZE }); // e_phoff
    put32(&mut out, 0); // e_shoff
    put32(&mut out, EF_ARM);
    put16(&mut out, u16::try_from(EHSIZE).expect("52"));
    put16(&mut out, u16::try_from(PHENTSIZE).expect("32"));
    put16(&mut out, phnum);
    put16(&mut out, 40); // e_shentsize
    put16(&mut out, 0); // e_shnum
    put16(&mut out, 0); // e_shstrndx
    for (s, &o) in segs.iter().zip(&offsets) {
        let n = u32::try_from(s.bytes.len()).expect("a segment under 4 GiB");
        put32(&mut out, PT_LOAD);
        put32(&mut out, o);
        put32(&mut out, s.addr); // p_vaddr
        put32(&mut out, s.addr); // p_paddr
        put32(&mut out, n); // p_filesz
        put32(&mut out, n); // p_memsz
        put32(&mut out, if s.exec { PF_R | PF_X } else { PF_R });
        put32(&mut out, SEG_ALIGN);
    }
    for (s, &o) in segs.iter().zip(&offsets) {
        out.resize(o as usize, 0);
        out.extend_from_slice(&s.bytes);
    }
    out
}
