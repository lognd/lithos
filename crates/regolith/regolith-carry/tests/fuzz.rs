//! Deterministic mutation fuzz from a pinned seed: `parse` never panics, and every carry it
//! accepts satisfies `print(parse(x)) == x` and `parse(print(c)) == c`; the same for `Lock`.
//! The count is `LITHOS_FUZZ_N` (default 20000; T05 names 1e6 for the release run).

mod common;

use common::{base_text, p, sealed};
use regolith_carry::{Lock, print};

struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % (n as u64)).expect("fits")
    }
}

const ALPHABET: &[u8] = b" \n:,{}[]()\"\\0123456789.-/*^=@#abcxyzVA%_";

fn mutate(rng: &mut XorShift, src: &[u8]) -> Vec<u8> {
    let mut v = src.to_vec();
    for _ in 0..=rng.below(3) {
        if v.is_empty() {
            break;
        }
        let i = rng.below(v.len());
        match rng.below(3) {
            0 => v[i] = ALPHABET[rng.below(ALPHABET.len())],
            1 => {
                v.remove(i);
            }
            _ => v.insert(i, ALPHABET[rng.below(ALPHABET.len())]),
        }
    }
    v
}

fn count() -> usize {
    std::env::var("LITHOS_FUZZ_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_000)
}

#[test]
fn carry_round_trip_under_mutation() {
    let seeds = [
        sealed(&base_text()),
        sealed(&base_text().replace(
            "gain: 1/3",
            "gain: [enclosure 1V..=2V, fail(model_fault), \"l.d.\", 0x0f, { a: [], b: {} }]",
        )),
    ];
    let mut rng = XorShift(0x5eed_0005_1717_cafe);
    let mut accepted = 0usize;
    for n in 0..count() {
        let src = seeds[n % seeds.len()].as_bytes();
        let m = mutate(&mut rng, src);
        let Ok(text) = std::str::from_utf8(&m) else {
            continue;
        };
        if let Ok(c) = p(text) {
            accepted += 1;
            let printed = print(&c);
            assert_eq!(printed, m, "print(parse(x)) != x");
            let again = p(std::str::from_utf8(&printed).expect("utf8")).expect("reparse");
            assert_eq!(again, c, "parse(print(c)) != c");
        }
    }
    assert!(accepted > 0);
}

#[test]
fn lock_round_trip_under_mutation() {
    let seed = format!(
        "lithos-lock 1\n[locked]\ncarry a.b sha256:{h}\n[packages]\nstd.x 1.0 sha256:{h}\n[engines]\nv 1 sha256:{h} platform=x86_64-linux release\n[store]\nremote = file:///s\n[refdes]\ncuprite:b@r1 q[0] Q1 u-1\n[computed]\nblob sha256:{h} bytes=3\n",
        h = "a".repeat(64)
    );
    let mut rng = XorShift(0x10c4_0005_0000_0001);
    for _ in 0..count() {
        let m = mutate(&mut rng, seed.as_bytes());
        if let Ok(l) = Lock::parse(&m) {
            assert_eq!(l.print(), m, "print(parse(x)) != x");
            assert_eq!(Lock::parse(&l.print()).expect("reparse"), l);
        }
    }
}
