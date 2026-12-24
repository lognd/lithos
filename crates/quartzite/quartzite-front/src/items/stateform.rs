//! The spelling of a handle's state, read at stage 2 (release 2).
//!
//! A handle type carries its state in square brackets after the type, `Flash[Locked]`, never in
//! angle brackets. One bracket holds one state, or several joined by `|` ("in one of these") on an
//! owned value. This module is the one place the wrong spellings are read:
//!
//! - `Q20311 state_in_angle_brackets`: `Flash<Locked>`, `&mut Flash<Locked>`, `Valve<Closed | Open>`.
//! - `Q20312 state_bracket_list`: states joined by a comma, `Valve[Closed, Open]`.
//! - `Q20313 state_bracket_repeated`: a second bracket after the state bracket, `Valve[Closed][Open]`.
//! - `Q20320 array_index_spelling`: the C habit `buf: u8[64]`, `Foo[3]`: any type name followed by an
//!   integer literal in brackets. A name in the bracket (`Foo[N]`, `Foo[Open]`) is not read.
//! - `Q20321 mode_type_state_bracket`: a mode type with a role in the state bracket, `Usart[Tx]`,
//!   `Dma[Coherent]`. `Dma<T, Coherent | Streaming>` and the handle state `Dma[CpuOwned]` stay legal.
//! - `Q20323 borrowed_state_set_undecided`: a borrowed handle with a set of states and no arrow,
//!   `&mut Valve[Open | Closed]`. What such a header promises on the way out is not decided.
//!
//! - `Q20322 storage_keyword_state`: the old storage keyword in a task body, `state on: bool = false;`.
//!   The word is `static` (release 1 row B4, N14-M252). Read at a statement start: after `{`, `;` or `}`.
//!
//! Stage 1 accepts all of these shapes (they parse as a type with arguments or as an index) and
//! leaves the refusal to this stage. Only a type position is read: after `:`, after `->`, after a
//! borrow `&` or `&mut` in either place. The handle heads are the types the resource declarations
//! of the corpus name; a type not in the table gets no handle finding, only name resolution. The
//! refusals are fail closed: nothing is rewritten and the message offers no fix.

use super::elemorder::{close, is_word, mask};

/// The handle types and the states each declares.
const HEADS: [&str; 14] = [
    "Flash", "Transfer", "Spi", "I2c", "Adc", "Rail", "Part", "Fpga", "Sm", "Frame", "Valve",
    "Dma", "Gate", "Pump",
];

/// The primitive types an array habit from C is written after.
const PRIMS: [&str; 11] = [
    "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64", "bool",
];

/// The mode types and the roles each takes in its angle brackets.
const MODES: [(&str, &[&str]); 2] = [
    ("Usart", &["Tx", "Rx", "Both"]),
    ("Dma", &["Coherent", "Streaming"]),
];

/// The roles of the mode type `word`, when it is one.
fn roles_of(word: &str) -> Option<&'static [&'static str]> {
    MODES.iter().find(|(name, _)| *name == word).map(|m| m.1)
}

/// Whether `word` names a type an index may follow: a primitive, or a user type (an upper-case
/// letter first and a lower-case letter somewhere, so `N` and `MAX_LEN` read as values).
fn is_type_name(word: &str) -> bool {
    PRIMS.contains(&word)
        || (word.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
            && word.bytes().any(|b| b.is_ascii_lowercase()))
}

/// An integer literal: a digit first, then letters, digits and `_` (`64`, `0x40`, `3u8`).
fn is_int_literal(s: &str) -> bool {
    let s = s.trim();
    s.as_bytes().first().is_some_and(u8::is_ascii_digit)
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A refused spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    /// The diagnostic code.
    pub code: &'static str,
    /// Byte offset of the place in the text.
    pub at: usize,
    /// Byte length of the place.
    pub len: usize,
    /// What to tell the user.
    pub why: String,
}

/// A state name: an upper-case letter, then letters and digits.
fn is_state(s: &str) -> bool {
    let bytes = s.as_bytes();
    !bytes.is_empty()
        && bytes[0].is_ascii_uppercase()
        && bytes.iter().all(u8::is_ascii_alphanumeric)
}

/// One state, or several joined by `|`.
fn is_state_set(s: &str) -> bool {
    s.split('|').all(|piece| is_state(piece.trim()))
}

/// The index of the `]` that closes the `[` at `open`, with no bracket or brace inside.
fn close_sq(bytes: &[u8], open: usize) -> Option<usize> {
    let mut pos = open + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b']' => return Some(pos),
            b'[' | b'(' | b')' | b'{' | b'}' | b';' => return None,
            _ => pos += 1,
        }
    }
    None
}

/// The index just past whitespace going backward from `start` (the end of the token before `start`).
fn back(bytes: &[u8], mut start: usize) -> usize {
    while start > 0 && bytes[start - 1].is_ascii_whitespace() {
        start -= 1;
    }
    start
}

/// Where a type is written: the start of its borrow, when it is borrowed.
struct Place {
    borrow: Option<usize>,
}

/// Whether a type is written at the place just before `start`: after `:` (not `::`) or `->`. The
/// result is the start of the borrow (`&` or `&mut`) when the type is borrowed, else `None`.
fn type_place(bytes: &[u8], start: usize) -> Option<Place> {
    let mut pos = back(bytes, start);
    let mut borrow = None;
    if pos >= 3 && &bytes[pos - 3..pos] == b"mut" && (pos == 3 || !is_word(bytes[pos - 4])) {
        let amp_end = back(bytes, pos - 3);
        if amp_end > 0 && bytes[amp_end - 1] == b'&' {
            borrow = Some(amp_end - 1);
            pos = amp_end - 1;
        }
    } else if pos > 0 && bytes[pos - 1] == b'&' {
        borrow = Some(pos - 1);
        pos -= 1;
    }
    let pos = back(bytes, pos);
    let arrow = pos >= 2 && &bytes[pos - 2..pos] == b"->";
    let colon = pos >= 1 && bytes[pos - 1] == b':' && !(pos >= 2 && bytes[pos - 2] == b':');
    (arrow || (colon && !in_struct_literal_field(bytes, pos - 1))).then_some(Place { borrow })
}

/// Whether the `:` at `colon` follows a field name in a struct literal (`Cfg { f: Foo[3] }`):
/// the value there is an expression, so `Foo[3]` is an index and no type is spelled. A struct
/// declaration (`struct Cfg { f: Foo[3] }`) is a type position and stays read.
fn in_struct_literal_field(bytes: &[u8], colon: usize) -> bool {
    let end = back(bytes, colon);
    let mut b = end;
    while b > 0 && is_word(bytes[b - 1]) {
        b -= 1;
    }
    if b == end || !(bytes[b].is_ascii_lowercase() || bytes[b] == b'_') {
        return false;
    }
    let before = back(bytes, b);
    if before == 0 || !matches!(bytes[before - 1], b'{' | b',') {
        return false;
    }
    // the unmatched `{` that opens the literal; an unmatched `(` or `[` first means no literal
    let mut depth = 0usize;
    let mut k = before;
    let open = loop {
        if k == 0 {
            return false;
        }
        k -= 1;
        match bytes[k] {
            b'}' | b')' | b']' => depth += 1,
            b'{' if depth == 0 => break k,
            b'(' | b'[' if depth == 0 => return false,
            b'{' | b'(' | b'[' => depth -= 1,
            _ => {}
        }
    };
    let name_end = back(bytes, open);
    let mut n = name_end;
    while n > 0 && is_word(bytes[n - 1]) {
        n -= 1;
    }
    if n == name_end || !bytes[n].is_ascii_uppercase() {
        return false;
    }
    // a path (`m::Cfg`) is read from its last segment; a declaration head is no literal
    let mut head = back(bytes, n);
    while head >= 2 && &bytes[head - 2..head] == b"::" {
        head = back(bytes, head - 2);
        while head > 0 && is_word(bytes[head - 1]) {
            head -= 1;
        }
        head = back(bytes, head);
    }
    let mut w = head;
    while w > 0 && is_word(bytes[w - 1]) {
        w -= 1;
    }
    let prior = std::str::from_utf8(&bytes[w..head]).unwrap_or("");
    !(matches!(
        prior,
        "struct" | "enum" | "union" | "impl" | "for" | "trait"
    ) || (head >= 2 && &bytes[head - 2..head] == b"->"))
}

/// The text of `text[from..=to]` on one line.
fn raw(text: &str, from: usize, to: usize) -> String {
    text[from..=to]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first refused spelling of `text`, if any. Comments and strings are skipped.
pub(crate) fn find(text: &str) -> Option<Found> {
    let bytes = mask(text);
    let mut start = 0;
    while start < bytes.len() {
        if !is_word(bytes[start])
            || (start > 0 && (is_word(bytes[start - 1]) || bytes[start - 1] == b'.'))
        {
            start += 1;
            continue;
        }
        let mut after = start;
        while after < bytes.len() && is_word(bytes[after]) {
            after += 1;
        }
        let word = std::str::from_utf8(&bytes[start..after]).unwrap_or("");
        let found = if word == "state" {
            storage(text, &bytes, start, after)
        } else {
            type_place(&bytes, start).and_then(|pl| in_type(text, &bytes, (start, after), &pl))
        };
        if found.is_some() {
            return found;
        }
        start = after;
    }
    None
}

/// The finding for the type name at `at.0..at.1` written at a type place: the mode bracket first,
/// then the handle spellings (heads only), then the index habit.
fn in_type(text: &str, bytes: &[u8], at: (usize, usize), place: &Place) -> Option<Found> {
    let (start, after) = at;
    let word = std::str::from_utf8(&bytes[start..after]).unwrap_or("");
    let mode_found = roles_of(word).and_then(|roles| mode(text, bytes, at, roles));
    if mode_found.is_some() {
        return mode_found;
    }
    if HEADS.contains(&word) {
        return handle(text, bytes, start, after, place.borrow);
    }
    if is_type_name(word) {
        return array(text, bytes, start, after);
    }
    None
}

/// Whether the word before `start` leaves it at a statement start: after `{`, `;` or `}`.
fn at_statement_start(bytes: &[u8], start: usize) -> bool {
    let before = back(bytes, start);
    before != 0 && matches!(bytes[before - 1], b'{' | b';' | b'}')
}

/// The lower-case name that follows `after` when a `:` follows it.
fn name_then_colon<'a>(text: &'a str, bytes: &[u8], after: usize) -> Option<&'a str> {
    let mut pos = after;
    while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
        pos += 1;
    }
    let name = pos;
    if pos == after
        || !bytes
            .get(pos)
            .is_some_and(|c| c.is_ascii_lowercase() || *c == b'_')
    {
        return None;
    }
    while pos < bytes.len() && is_word(bytes[pos]) {
        pos += 1;
    }
    let ident = &text[name..pos];
    while pos < bytes.len() && bytes[pos].is_ascii_whitespace() {
        pos += 1;
    }
    (bytes.get(pos) == Some(&b':')).then_some(ident)
}

/// `state` at `start..after` at a statement start, then a name and `:`: the old storage keyword.
fn storage(text: &str, bytes: &[u8], start: usize, after: usize) -> Option<Found> {
    if !at_statement_start(bytes, start) {
        return None;
    }
    let ident = name_then_colon(text, bytes, after)?;
    Some(Found {
        code: "Q20322",
        at: start,
        len: after - start,
        why: format!(
            "`state {ident}: ..` uses the old storage keyword; the word is `static`. \
             to repair: replace `state` with `static`, as in `static {ident}: ..;`."
        ),
    })
}

/// A handle head at `start..after`: its angle bracket, comma list, repeated bracket or borrowed set.
fn handle(
    text: &str,
    bytes: &[u8],
    start: usize,
    after: usize,
    borrow: Option<usize>,
) -> Option<Found> {
    match bytes.get(after) {
        Some(b'<') => {
            let last = close(bytes, after)?;
            let inner = std::str::from_utf8(&bytes[after + 1..last]).ok()?;
            if inner.contains("->") || !is_state_set(inner) {
                return None;
            }
            let shown = raw(text, start, last);
            Some(Found {
                code: "Q20311",
                at: start,
                len: last + 1 - start,
                why: format!(
                    "`{shown}` writes the state in angle brackets. States stand in [..] after the \
                     type, and angle brackets do not hold a state."
                ),
            })
        }
        Some(b'[') => {
            let last = close_sq(bytes, after)?;
            let inner = std::str::from_utf8(&bytes[after + 1..last]).ok()?;
            if inner.contains("->") {
                return None;
            }
            let pieces: Vec<&str> = inner.split(',').collect();
            if pieces.len() >= 2 && pieces.iter().all(|piece| is_state_set(piece)) {
                let shown = raw(text, start, last);
                return Some(Found {
                    code: "Q20312",
                    at: start,
                    len: last + 1 - start,
                    why: format!(
                        "`{shown}` lists states with a comma. A state bracket holds one state, or \
                         several joined by `|` for \"in one of these\"."
                    ),
                });
            }
            if pieces.len() != 1 || !is_state_set(inner) {
                return None;
            }
            if bytes.get(last + 1) == Some(&b'[') {
                let last2 = close_sq(bytes, last + 1)?;
                let second = std::str::from_utf8(&bytes[last + 2..last2]).ok()?;
                if is_state_set(second) {
                    let shown = raw(text, start, last2);
                    return Some(Found {
                        code: "Q20313",
                        at: last + 1,
                        len: last2 - last,
                        why: format!(
                            "`{shown}` has a second bracket after the state bracket. A type takes \
                             one state bracket."
                        ),
                    });
                }
                return None;
            }
            let at = borrow?;
            inner.contains('|').then(|| Found {
                code: "Q20323",
                at,
                len: last + 1 - at,
                why: "what this header promises on the way out is not decided; write one state, \
                      or wait"
                    .to_owned(),
            })
        }
        _ => None,
    }
}

/// A mode type at `at.0..at.1`, with its angle brackets if any, followed by a bracket of its roles.
fn mode(text: &str, bytes: &[u8], at: (usize, usize), roles: &[&str]) -> Option<Found> {
    let (start, mut after) = at;
    if bytes.get(after) == Some(&b'<') {
        after = close(bytes, after)? + 1;
    }
    if bytes.get(after) != Some(&b'[') {
        return None;
    }
    let last = close_sq(bytes, after)?;
    let inner = std::str::from_utf8(&bytes[after + 1..last]).ok()?;
    let mut named = inner.split(['|', ',']).map(str::trim);
    if !named.all(|shown| roles.contains(&shown)) {
        return None;
    }
    let shown = raw(text, start, last);
    Some(Found {
        code: "Q20321",
        at: start,
        len: last + 1 - start,
        why: format!(
            "`{shown}` writes a mode in square brackets. A mode is not a state: it stays in the \
             angle brackets of its type."
        ),
    })
}

/// A type name at `start..after` followed by an integer-literal index, `u8[64]`, `Foo[3]`.
fn array(text: &str, bytes: &[u8], start: usize, after: usize) -> Option<Found> {
    if bytes.get(after) != Some(&b'[') {
        return None;
    }
    let last = close_sq(bytes, after)?;
    let inner = std::str::from_utf8(&bytes[after + 1..last]).ok()?;
    if !is_int_literal(inner) {
        return None;
    }
    let shown = raw(text, start, last);
    Some(Found {
        code: "Q20320",
        at: start,
        len: last + 1 - start,
        why: format!(
            "`{shown}` reads as an index, not as a type. An array type writes its length before the \
             element type."
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(t: &str) -> Option<&'static str> {
        find(t).map(|f| f.code)
    }

    #[test]
    fn each_wrong_spelling_has_its_code() {
        for (t, c) in [
            ("fn f(a: Flash<Locked>) { }", "Q20311"),
            ("fn f(a: &mut Flash<Locked>) { }", "Q20311"),
            ("fn f(a: Valve<Closed | Open>) { }", "Q20311"),
            ("fn f() -> Spi<Clocked> { }", "Q20311"),
            ("fn f(a: Adc<Calibrated>) { }", "Q20311"),
            ("fn f(a: Valve[Closed, Open]) { }", "Q20312"),
            ("fn f(a: Valve[Closed | Open, Fault]) { }", "Q20312"),
            ("fn f(a: Valve[Closed][Open]) { }", "Q20313"),
            ("fn f(a: &mut Valve[Closed][Open]) { }", "Q20313"),
            ("fn f(buf: u8[64]) { }", "Q20320"),
            ("fn f() -> f32[4] { }", "Q20320"),
            ("fn f(buf: Foo[3]) { }", "Q20320"),
            ("fn f() -> Foo[0x10] { }", "Q20320"),
            ("fn f(buf: &mut Foo[3]) { }", "Q20320"),
            ("fn f(u: Dma[Coherent]) { }", "Q20321"),
            ("fn f(u: Dma<u8>[Streaming]) { }", "Q20321"),
            ("fn f(u: Dma[Coherent | Streaming]) { }", "Q20321"),
            ("fn f(u: Usart[Tx]) { }", "Q20321"),
            ("fn f(u: Usart[Tx | Rx]) { }", "Q20321"),
            ("fn f(a: &mut Valve[Open | Closed]) { }", "Q20323"),
            ("fn f(a: &Valve[Open | Closed]) { }", "Q20323"),
            ("task t() { state on: bool = false; }", "Q20322"),
            (
                "task t() { static a: u8 = 0;\n state on: bool = false; }",
                "Q20322",
            ),
        ] {
            assert_eq!(code(t), Some(c), "{t}");
        }
    }

    #[test]
    fn the_good_spellings_and_the_stage_1_cases_are_left_alone() {
        for t in [
            "fn f(a: Flash[Locked]) { }",
            "fn f(a: Valve[Closed | Open]) { }",
            "fn f(a: &mut Valve[Open]) { }",
            "fn f(a: &mut Valve[Open -> Closed]) { }",
            "fn f(a: Valve<Closed -> Open>) { }",
            "fn f(a: Valve[]) { }",
            "fn f(a: Valve [Closed, Open]) { }",
            "fn f(u: Usart<Tx>) { }",
            "fn f(u: Usart<Tx|Rx|Both>) { }",
            "fn f(u: Usart[Other]) { }",
            "fn f(buf: u8[N]) { }",
            "fn f(buf: Foo[N]) { }",
            "fn f(buf: Foo[Open]) { }",
            "fn f(buf: Foo[]) { }",
            "fn f(buf: foo[3]) { }",
            "fn f(u: Dma<T, Coherent | Streaming>) { }",
            "fn f(u: Dma[CpuOwned]) { }",
            "fn f(u: Dma<u8>[CpuOwned]) { }",
            "fn f(buf: [64]u8) { }",
            "fn f(buf: u8) { buf[0] }",
            "fn f(p: Pin[Output]) { }",
            "let x = Flash<Locked>;",
            "let x = v < Closed;",
            "x.Flash<Locked>",
            "// fn f(a: Flash<Locked>) { }",
            "let s = \"fn f(a: Flash<Locked>)\";",
            "task t() { static on: bool = false; }",
            "state count: u16 = 0;",
            "task t() { x.state y: u8 }",
            "task t() { // state on: bool = false;\n }",
        ] {
            assert_eq!(code(t), None, "{t}");
        }
    }

    #[test]
    fn a_struct_literal_field_value_gets_no_finding() {
        for t in [
            "let a = Cfg { f: Foo[3] };",
            "let a = Cfg { x: 1, f: Foo[3] };",
            "let a = Cfg {\n    f: Foo[0x10],\n};",
            "let a = Cfg { f: &Foo[3] };",
            "let a = m::Cfg { f: u8[3] };",
            "let a = Cfg { f: Dma[Coherent] };",
            "let a = Cfg { inner: Inner { f: Foo[3] } };",
        ] {
            assert_eq!(code(t), None, "{t}");
        }
    }

    #[test]
    fn a_struct_declaration_and_a_body_are_still_read() {
        for (t, c) in [
            ("struct Cfg { f: Foo[3] }", "Q20320"),
            ("struct Cfg<T> { f: u8[64] }", "Q20320"),
            ("fn g() -> Cfg { let a: Foo[3] = x; }", "Q20320"),
            ("fn g(a: Cfg, b: Foo[3]) { }", "Q20320"),
        ] {
            assert_eq!(code(t), Some(c), "{t}");
        }
    }

    #[test]
    fn spi_state_is_bracketed_and_spi_has_no_role_word() {
        assert_eq!(code("fn f(b: Spi[Clocked]) { }"), None);
        assert_eq!(code("fn f(b: &mut Spi[Clocked]) { }"), None);
        assert_eq!(code("fn f(b: Spi<Clocked>) { }"), Some("Q20311"));
        assert_eq!(code("fn f(b: Spi<Tx>) { }"), Some("Q20311"));
        assert_eq!(code("fn f(b: Spi[Tx]) { }"), None);
    }

    #[test]
    fn a_type_outside_the_head_table_gets_no_handle_finding() {
        for t in [
            "fn f(a: Widget<Locked>) { }",
            "fn f(a: Widget[Closed, Open]) { }",
            "fn f(a: Widget[Closed][Open]) { }",
            "fn f(a: &mut Widget[Open | Closed]) { }",
            "fn f(a: Widget[Tx]) { }",
            "fn f(a: Widget[Coherent]) { }",
        ] {
            assert_eq!(code(t), None, "{t}");
        }
    }

    #[test]
    fn the_place_is_read_per_code() {
        let t = "fn f(a: Valve[Closed][Open]) { }";
        let f = find(t).expect("repeated");
        assert_eq!(&t[f.at..=f.at], "[");
        assert_eq!(f.at, 21);
    }

    #[test]
    fn the_borrowed_set_is_placed_at_the_borrow() {
        let t = "fn f(a: &mut Valve[Open | Closed]) { }";
        let f = find(t).expect("set");
        assert_eq!(f.at, 8);
        assert_eq!(
            f.why,
            "what this header promises on the way out is not decided; write one state, or wait"
        );
    }

    #[test]
    fn the_messages_name_the_form_and_offer_no_rewrite() {
        let f = find("fn f(a: Flash<Locked>) { }").expect("angle");
        assert!(f.why.contains("`Flash<Locked>`") && f.why.contains("angle brackets"));
        assert!(!f.why.contains("Flash[Locked]"), "no fix-it: {}", f.why);
        let f = find("fn f(a: Valve[Closed, Open]) { }").expect("list");
        assert!(f.why.contains("comma"));
    }

    #[test]
    fn the_old_frame_spelling_is_q20311() {
        for t in [
            "fn f(a: Frame<Owned>) { }",
            "fn f(a: Frame<Stale>) { }",
            "fn f(a: &mut Frame<Owned>) { }",
            "fn f() -> Frame<Stale> { }",
        ] {
            assert_eq!(find(t).map(|f| f.code), Some("Q20311"), "{t}");
        }
    }

    #[test]
    fn the_frame_bracket_spelling_is_left_alone() {
        for t in [
            "fn f(a: Frame[Owned]) { }",
            "fn f(a: Frame[Stale]) { }",
            "fn f(a: &mut Frame[Owned]) { }",
            "fn f() -> Frame[Stale] { }",
            "fn f(a: Frame[Owned | Stale]) { }",
        ] {
            assert!(find(t).is_none(), "{t}");
        }
    }

    #[test]
    fn the_frame_refusals_follow_the_other_handles() {
        assert_eq!(
            find("fn f(a: Frame[Owned, Stale]) { }").map(|f| f.code),
            Some("Q20312")
        );
        assert_eq!(
            find("fn f(a: Frame[Owned][Stale]) { }").map(|f| f.code),
            Some("Q20313")
        );
        assert_eq!(
            find("fn f(a: &mut Frame[Owned | Stale]) { }").map(|f| f.code),
            Some("Q20323")
        );
    }
}
