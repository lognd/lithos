//! IC-RNG against the lithos 4.9 vectors of record (`lithos.rng.v1`) and stream stability.

use regolith_hash::Exact;
use regolith_rng::{draw_u, stream};

const VECTORS: &str = include_str!("../../../../conformance/lithos/numeric/rng_vector_01.json");

fn exact(s: &str) -> Exact {
    let (p, q) = s.split_once('/').unwrap();
    Exact::ratio(p.parse().unwrap(), q.parse().unwrap()).unwrap()
}

#[test]
fn draws_match_vectors_of_record() {
    let doc: serde_json::Value = serde_json::from_str(VECTORS).unwrap();
    let cases = doc["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let seed = case["seed"].as_u64().unwrap();
        let run = u32::try_from(case["run"].as_u64().unwrap()).unwrap();
        let name = case["name"].as_str().unwrap();
        let mut s = stream(seed, run, name);
        let want = case["u"].as_array().unwrap();
        assert_eq!(want.len(), 6, "crosses a block boundary");
        for u in want {
            assert_eq!(draw_u(&mut s), exact(u.as_str().unwrap()), "{name}");
        }
        // Source variables e = 2u - 1.
        let mut s = stream(seed, run, name);
        for e in case["uniform_m1_p1"].as_array().unwrap() {
            let got = draw_u(&mut s)
                .checked_mul(&Exact::from_int(2))
                .and_then(|x| x.checked_sub(&Exact::one()))
                .unwrap();
            assert_eq!(got, exact(e.as_str().unwrap()), "{name}");
        }
    }
}

fn first(s: (u64, u32, &str), n: usize) -> Vec<Exact> {
    let mut st = stream(s.0, s.1, s.2);
    (0..n).map(|_| draw_u(&mut st)).collect()
}

/// Property (T34a): a stream depends only on `(seed, run, name)`, so declaring, removing,
/// reordering or interleaving other streams never shifts it.
#[test]
fn streams_are_stable_under_reordering_of_unrelated_streams() {
    let names: Vec<String> = (0..12).map(|i| format!("world.room.n{i}")).collect();
    for (seed, run) in [(0, 0), (0x2A, 7312), (u64::MAX, u32::MAX)] {
        let alone: Vec<_> = names.iter().map(|n| first((seed, run, n), 9)).collect();
        // Every rotation, forwards and backwards, drawing round-robin.
        for rot in 0..names.len() {
            for reverse in [false, true] {
                let mut order: Vec<usize> = (0..names.len()).collect();
                order.rotate_left(rot);
                if reverse {
                    order.reverse();
                }
                order.truncate(1 + rot); // a subset: the others are not declared at all
                let mut live: Vec<_> = order
                    .iter()
                    .map(|&i| (i, stream(seed, run, &names[i])))
                    .collect();
                let mut got = vec![Vec::new(); live.len()];
                for _ in 0..9 {
                    for ((_, s), g) in live.iter_mut().zip(&mut got) {
                        g.push(draw_u(s));
                    }
                }
                for ((i, _), g) in live.iter().zip(&got) {
                    assert_eq!(g, &alone[*i]);
                }
            }
        }
    }
}

#[test]
fn each_key_part_separates_streams() {
    let base = first((1, 0, "a"), 4);
    assert_ne!(base, first((2, 0, "a"), 4));
    assert_ne!(base, first((1, 1, "a"), 4));
    assert_ne!(base, first((1, 0, "b"), 4));
}

#[test]
fn a_cloned_stream_forks_at_the_same_draw() {
    let mut s = stream(1, 0, "a");
    for _ in 0..5 {
        draw_u(&mut s);
    }
    let mut fork = s.clone();
    assert_eq!(draw_u(&mut fork), draw_u(&mut s));
    assert_eq!(s, fork);
}
