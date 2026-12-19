//! `regolith-rng` (layer L2): Philox4x32-10 keyed `(seed, run, stream_id)`.
//!
//! Specified by lithos 4.9 (Stream and Variates, `lithos.rng.v1`) and 4.10 (interface contract
//! IC-RNG, task T34a). A stream depends only on `(seed, run, name)`: there is no global state and
//! no time seed. The generator is the Random123 `philox4x32-10` function of Salmon, Moraes, Dror
//! and Shaw, "Parallel random numbers: as easy as 1, 2, 3", SC11.

use regolith_hash::{Exact, len_prefixed, sha256};

/// Domain tag of the stream derivation.
const DOMAIN: &[u8] = b"lithos.rng.v1";
/// Philox4x32 round multipliers.
const M0: u32 = 0xD251_1F53;
const M1: u32 = 0xCD9E_8D57;
/// Weyl key-schedule constants.
const W0: u32 = 0x9E37_79B9;
const W1: u32 = 0xBB67_AE85;
const ROUNDS: u32 = 10;

/// One named random stream: its key, counter prefix and the index of the next draw.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub struct Philox4x32_10 {
    key: [u32; 2],
    ctr_hi: [u32; 2],
    next: u128,
}

/// The stream of `name` (its K1 path) in run `run` of the test seeded `seed`.
pub fn stream(seed: u64, run: u32, name: &str) -> Philox4x32_10 {
    let stream_id = sha256(name.as_bytes());
    let d = sha256(&len_prefixed(&[
        DOMAIN,
        &seed.to_le_bytes(),
        &run.to_le_bytes(),
        &stream_id.0,
    ]))
    .0;
    let d = |j: usize| u32::from_le_bytes([d[4 * j], d[4 * j + 1], d[4 * j + 2], d[4 * j + 3]]);
    Philox4x32_10 {
        key: [d(0), d(1)],
        ctr_hi: [d(2), d(3)],
        next: 0,
    }
}

/// The next draw, `(w + 1/2) / 2^32`: an exact rational strictly inside `0..1`.
///
/// # Panics
/// After the `2^66` draws of a stream; running past them is a defect of the caller (lithos 4.9).
pub fn draw_u(s: &mut Philox4x32_10) -> Exact {
    let w = s.next_word();
    Exact::ratio(2 * i64::from(w) + 1, 1 << 33).expect("the denominator is 2^33, not zero")
}

impl Philox4x32_10 {
    /// Draw `i` is word `i mod 4` of the block with counter `(i div 4, ctr_hi)`.
    fn next_word(&mut self) -> u32 {
        let n = u64::try_from(self.next / 4).expect("a stream has 2^66 draws");
        #[allow(clippy::cast_possible_truncation)] // the two halves of `n`
        let ctr = [n as u32, (n >> 32) as u32, self.ctr_hi[0], self.ctr_hi[1]];
        let w = block(ctr, self.key)[(self.next % 4) as usize];
        self.next += 1;
        w
    }
}

/// The Philox4x32-10 bijection: four counter words and two key words to four output words.
fn block(mut ctr: [u32; 4], mut key: [u32; 2]) -> [u32; 4] {
    for round in 0..ROUNDS {
        if round > 0 {
            key[0] = key[0].wrapping_add(W0);
            key[1] = key[1].wrapping_add(W1);
        }
        let p0 = u64::from(M0) * u64::from(ctr[0]);
        let p1 = u64::from(M1) * u64::from(ctr[2]);
        #[allow(clippy::cast_possible_truncation)] // the low halves of the products
        let (lo0, lo1) = (p0 as u32, p1 as u32);
        let (hi0, hi1) = ((p0 >> 32) as u32, (p1 >> 32) as u32);
        ctr = [hi1 ^ ctr[1] ^ key[0], lo1, hi0 ^ ctr[3] ^ key[1], lo0];
    }
    ctr
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Published known answers: Random123 `tests/kat_vectors`, rows `philox4x32 10`.
    #[test]
    fn random123_known_answers() {
        assert_eq!(
            block([0; 4], [0; 2]),
            [0x6627_e8d5, 0xe169_c58d, 0xbc57_ac4c, 0x9b00_dbd8]
        );
        assert_eq!(
            block([u32::MAX; 4], [u32::MAX; 2]),
            [0x408f_276d, 0x41c8_3b0e, 0xa20b_c7c6, 0x6d54_51fd]
        );
        assert_eq!(
            block(
                [0x243f_6a88, 0x85a3_08d3, 0x1319_8a2e, 0x0370_7344],
                [0xa409_3822, 0x299f_31d0]
            ),
            [0xd16c_fe09, 0x94fd_cceb, 0x5001_e420, 0x2412_6ea1]
        );
    }

    /// The vectors of record (lithos 4.9 Stream).
    fn vectors() -> Vec<serde_json::Value> {
        let doc: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../conformance/lithos/numeric/rng_vector_01.json"
        ))
        .unwrap();
        doc["cases"].as_array().unwrap().clone()
    }

    /// The 32-bit words a vector lists under `field`, from hex.
    fn words(case: &serde_json::Value, field: &str) -> Vec<u32> {
        let a = case[field].as_array().unwrap();
        a.iter()
            .map(|w| u32::from_str_radix(w.as_str().unwrap(), 16).unwrap())
            .collect()
    }

    /// The stream a vector names.
    fn stream_of(case: &serde_json::Value) -> Philox4x32_10 {
        stream(
            case["seed"].as_u64().unwrap(),
            u32::try_from(case["run"].as_u64().unwrap()).unwrap(),
            case["name"].as_str().unwrap(),
        )
    }

    /// Key and counter prefix of the vectors of record (lithos 4.9 Stream).
    #[test]
    fn stream_derivation_matches_vectors_of_record() {
        for case in vectors() {
            let s = stream_of(&case);
            assert_eq!(s.key.to_vec(), words(&case, "key"));
            assert_eq!(s.ctr_hi.to_vec(), words(&case, "ctr_hi"));
            assert_eq!(s.next, 0);
        }
    }

    /// The first six words of the first two blocks of the vectors of record.
    #[test]
    fn first_block_words_match_vectors_of_record() {
        for case in vectors() {
            let s = stream_of(&case);
            let first = block([0, 0, s.ctr_hi[0], s.ctr_hi[1]], s.key);
            let second = block([1, 0, s.ctr_hi[0], s.ctr_hi[1]], s.key);
            let got: Vec<u32> = first.iter().chain(&second).copied().take(6).collect();
            assert_eq!(got, words(&case, "words"));
        }
    }

    #[test]
    fn draws_walk_the_block_counter_low_word_first() {
        let mut s = stream(1, 0, "a");
        s.next = (u128::from(u32::MAX) + 1) * 4 + 2;
        let want = block([0, 1, s.ctr_hi[0], s.ctr_hi[1]], s.key)[2];
        assert_eq!(s.next_word(), want);
    }
}
