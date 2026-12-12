//! IC-DIAG `Code`: a letter and five digits (stage, family, seq), printed as five characters.

use regolith_diag::{Code, Letter};

#[test]
fn a_code_parses_into_letter_stage_family_and_seq() {
    let c: Code = "Q25508".parse().expect("valid code");
    assert_eq!(c.letter(), Letter::Q);
    assert_eq!(c.stage(), 2);
    assert_eq!(c.family(), 55);
    assert_eq!(c.seq(), 8);
}

#[test]
fn a_code_prints_back_as_it_was_written() {
    for s in [
        "Q25508", "R26301", "T50405", "M00106", "P00201", "C53723", "G22105", "H52402", "F50608",
    ] {
        let c: Code = s.parse().expect(s);
        assert_eq!(c.to_string(), s);
    }
}

#[test]
fn malformed_codes_are_refused() {
    for s in [
        "", "Q2550", "Q255081", "X25508", "q25508", "Q2550a", "25508", "Q 5508",
    ] {
        assert!(s.parse::<Code>().is_err(), "{s:?} must not parse");
    }
}

#[test]
fn codes_order_by_letter_then_digits() {
    let a: Code = "R26301".parse().expect("a");
    let b: Code = "R26302".parse().expect("b");
    assert!(a < b);
}

#[test]
fn every_letter_round_trips_through_its_char() {
    for c in "RTMPCQGHF".chars() {
        let letter = Letter::from_char(c).expect("a code letter");
        assert_eq!(letter.as_char(), c);
    }
    assert_eq!(Letter::from_char('X'), None);
}
