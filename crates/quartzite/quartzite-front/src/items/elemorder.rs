//! The element type comes first in the type arguments of a vector, matrix or structure type:
//! `vec<f32, 3>`, `mat<f32, 3, 4>` (3 rows, 4 columns), `spd<f32, 3>`, `banded<f32, 8, lower: 1,
//! upper: 2>` (quartzite 14.1). The old order, sizes first, is `Q25715 element_type_not_first` for
//! `vec`, `mat`, `qr`, `banded`, `chol`, `spd` and the other structure types alike: one predicate,
//! a size written where the element type goes and a type written where a size goes.
//!
//! This module is the one place the order is read. The arguments are read by resolution first: the
//! first must resolve to a type (a unit counts), a later one to an integer constant. A name the
//! program declares as an integer `const` is a constant, whatever its spelling; a primitive type or
//! a unit is a type. `vec<N, 3>` and `vec<N, M>` are accepted when `N` resolves to a type and `M`
//! to a constant, and refused when the first resolves to a constant and a later one to a type. A
//! name that resolves to neither (a generic parameter, a name a later file declares) is read as the
//! text always was: by the spelling of a size (`N`, `M`, ...). A type written with no element type
//! (`spd<N>`) is not refused. The refusal is fail closed: the old order is never accepted and never
//! rewritten, and the message states what each reading is and asks which was meant.

/// The types of one size: `T`, then `N`.
const ONE: [&str; 14] = [
    "vec", "rowvec", "diag", "sym", "spd", "tri_lo", "tri_up", "orth", "chol", "ldl", "lu", "unit",
    "sphere", "banded",
];

/// The types of two sizes: `T`, then rows, then columns.
const TWO: [&str; 2] = ["mat", "qr"];

/// What a name of a type argument resolves to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Class {
    /// A type: a primitive, a unit.
    Type,
    /// An integer constant.
    Const,
}

/// The primitive types.
const PRIMS: [&str; 11] = [
    "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64", "bool",
];

/// The units a type argument may name (SI base and the common derived).
const UNITS: [&str; 15] = [
    "m", "kg", "s", "A", "K", "mol", "cd", "N", "Pa", "J", "W", "V", "Hz", "rad", "ohm",
];

/// What `a` resolves to: a number is a constant; a name is what the program declares it (`declared`),
/// else a primitive type or a unit; anything else (an expression, an unknown name) is unresolved.
fn classify(a: &str, declared: &dyn Fn(&str) -> Option<Class>) -> Option<Class> {
    if is_number(a) {
        return Some(Class::Const);
    }
    let name = !a.is_empty() && !a.as_bytes()[0].is_ascii_digit() && a.bytes().all(is_word);
    if !name {
        return None;
    }
    declared(a).or_else(|| (PRIMS.contains(&a) || UNITS.contains(&a)).then_some(Class::Type))
}

/// A type written in the old order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    /// Byte offset of the type name in the text.
    pub at: usize,
    /// Byte length of the type, name through the closing `>`.
    pub len: usize,
    /// What to tell the user.
    pub why: String,
}

/// `text` with every `//` comment and string literal blanked to spaces, byte for byte.
pub(super) fn mask(text: &str) -> Vec<u8> {
    let b = text.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'"' {
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' && b[j] != b'\n' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            let end = (j + 1).min(b.len());
            out[i..end].fill(b' ');
            i = end;
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            let mut j = i;
            while j < b.len() && b[j] != b'\n' {
                j += 1;
            }
            out[i..j].fill(b' ');
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

pub(super) fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The index of the `>` that closes the `<` at `open`, or `None` when the text ends the type first.
pub(super) fn close(b: &[u8], open: usize) -> Option<usize> {
    let (mut angle, mut inner) = (0_i32, 0_i32);
    for (k, &c) in b.iter().enumerate().skip(open) {
        match c {
            b'(' | b'[' => inner += 1,
            b')' | b']' => {
                inner -= 1;
                if inner < 0 {
                    return None;
                }
            }
            b';' | b'{' | b'}' => return None,
            b'<' if inner == 0 || is_word(b[k - 1]) => angle += 1,
            b'>' if !matches!(b[k - 1], b'-' | b'=') => {
                angle -= 1;
                if angle == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// The top-level comma-separated arguments of `s`, trimmed.
fn split(s: &str) -> Vec<&str> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0_i32, 0);
    let b = s.as_bytes();
    for (k, &c) in b.iter().enumerate() {
        match c {
            b'(' | b'[' | b'<' => depth += 1,
            b')' | b']' => depth -= 1,
            b'>' if k == 0 || !matches!(b[k - 1], b'-' | b'=') => depth -= 1,
            b',' if depth == 0 => {
                out.push(s[from..k].trim());
                from = k + 1;
            }
            _ => {}
        }
    }
    if !s[from..].trim().is_empty() {
        out.push(s[from..].trim());
    }
    out
}

/// A `name:` label (`units:`, `rows:`, `cols:`, `lower:`, `upper:`).
fn labelled(a: &str) -> bool {
    let name_end = a.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
    match name_end {
        Some(k) if k > 0 && !a.as_bytes()[0].is_ascii_digit() => {
            let rest = a[k..].trim_start();
            rest.starts_with(':') && !rest.starts_with("::")
        }
        _ => false,
    }
}

/// A whole number.
fn is_number(a: &str) -> bool {
    !a.is_empty() && a.bytes().all(|c| c.is_ascii_digit())
}

/// A size: a whole number, or a size name (`N`, `M`, `R`, `C`, `K`, any case) with an optional
/// `+ k` or `- k`.
fn is_size(a: &str) -> bool {
    if is_number(a) {
        return true;
    }
    let a = a.trim();
    let (name, tail) = match a.find(['+', '-']) {
        Some(k) => (a[..k].trim_end(), Some(a[k + 1..].trim())),
        None => (a, None),
    };
    let named = name.len() == 1 && "NMRCKnmrck".contains(name);
    named && tail.is_none_or(is_number)
}

/// The verdict of resolution when it has one: `Some(true)` for a constant first and a type later,
/// `Some(false)` for a type first and only constants later, else `None` (read by spelling).
fn resolved_order(pos: &[&str], declared: &dyn Fn(&str) -> Option<Class>) -> Option<bool> {
    let cls: Vec<Option<Class>> = pos.iter().map(|a| classify(a, declared)).collect();
    if cls[0] == Some(Class::Const) && cls[1..].contains(&Some(Class::Type)) {
        return Some(true);
    }
    (cls[0] == Some(Class::Type) && cls[1..].iter().all(|c| *c == Some(Class::Const)))
        .then_some(false)
}

/// The old order read by the spelling of a size, for arguments that do not resolve.
fn spelled_order(pos: &[&str]) -> bool {
    let (first, last) = (pos[0], pos[pos.len() - 1]);
    if is_number(first) {
        return !is_number(last);
    }
    pos[..pos.len() - 1].iter().all(|p| is_size(p)) && !is_size(last)
}

/// Whether the positional arguments `pos` of a type with `want` of them are in the old order:
/// by resolution when the arguments resolve, else by the spelling of a size.
fn old_order(pos: &[&str], want: usize, declared: &dyn Fn(&str) -> Option<Class>) -> bool {
    if pos.len() != want || pos.contains(&"..") {
        return false;
    }
    resolved_order(pos, declared).unwrap_or_else(|| spelled_order(pos))
}

/// The first type of `text` written in the old order, if any. Comments and strings are skipped.
/// `declared` says what a name the program declares is.
pub(crate) fn find(text: &str, declared: &dyn Fn(&str) -> Option<Class>) -> Option<Found> {
    let b = mask(text);
    for (i, &c) in b.iter().enumerate() {
        if c != b'<' || i == 0 || !is_word(b[i - 1]) {
            continue;
        }
        if matches!(b.get(i + 1), Some(b'=' | b'<' | b'-')) {
            continue;
        }
        let mut s = i;
        while s > 0 && is_word(b[s - 1]) {
            s -= 1;
        }
        if s > 0 && b[s - 1] == b'.' {
            continue;
        }
        let Ok(name) = std::str::from_utf8(&b[s..i]) else {
            continue;
        };
        let want = if ONE.contains(&name) {
            2
        } else if TWO.contains(&name) {
            3
        } else {
            continue;
        };
        let Some(e) = close(&b, i) else { continue };
        let Ok(inner) = std::str::from_utf8(&b[i + 1..e]) else {
            continue;
        };
        let args = split(inner);
        let pos: Vec<&str> = args.iter().copied().filter(|a| !labelled(a)).collect();
        if old_order(&pos, want, declared) {
            let raw = text[s..=e].split_whitespace().collect::<Vec<_>>().join(" ");
            return Some(Found {
                at: s,
                len: e + 1 - s,
                why: why(&raw, &pos),
            });
        }
    }
    None
}

/// The message: both readings, then the question; no rewrite is offered.
fn why(raw: &str, pos: &[&str]) -> String {
    let (first, last) = (pos[0], pos[pos.len() - 1]);
    let sizes = pos[..pos.len() - 1].join(", ");
    format!(
        "`{raw}` has a size where the element type goes. The element type comes first, then the \
         sizes (rows before columns). Read in that order, `{first}` is the element type and `{last}` \
         a size, which is no type; read as it is written, `{last}` is the element type and the \
         sizes are `{sizes}`. Which was meant?"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn old(t: &str) -> bool {
        find(t, &|_| None).is_some()
    }

    /// Whether `t` is in the old order when `rows` and `cols` are declared integer constants.
    fn old_with_consts(t: &str) -> bool {
        let declared = |n: &str| matches!(n, "rows" | "cols").then_some(Class::Const);
        find(t, &declared).is_some()
    }

    #[test]
    fn the_old_order_of_every_head_is_found() {
        for t in [
            "vec<3, f32>",
            "vec<3,f32>",
            "mat<3, 4, f32>",
            "qr<3, 4, f32>",
            "banded<8, f32, lower: 1, upper: 2>",
            "chol<3, f32>",
            "spd<N, T>",
            "spd<3, f32>",
            "ldl<3, f32>",
            "tri_lo<3, f32>",
            "mat<N, M, f32>",
            "vec<3, f32, units: [theta: rad, omega: rad/s]>",
            "vec<3, m>",
            "fn f(a: vec<3, f32>) -> f32 { 0.0 }",
        ] {
            assert!(old(t), "{t}");
        }
    }

    #[test]
    fn the_new_order_and_the_unlabelled_forms_are_left_alone() {
        for t in [
            "vec<f32, 3>",
            "mat<f32, 3, 4>",
            "qr<f32, 3, 4>",
            "banded<f32, 8, lower: 1, upper: 2>",
            "chol<f32, 3>",
            "spd<f32, N>",
            "spd<T, N>",
            "spd<N>",
            "mat<3, 3>",
            "vec<N-1>",
            "vec<N, 3>",
            "vec<f32, 2, units: [theta: rad, omega: rad/s]>",
            "mat<N, 3, 4>",
            "[4]f32",
            "let lu = a < 3;",
            "x.vec<3, f32>",
            "// vec<3, f32>",
            "let s = \"vec<3, f32>\";",
        ] {
            assert!(!old(t), "{t}");
        }
    }

    #[test]
    fn the_place_is_the_type_name_and_the_message_states_both_readings() {
        let f = find("fn pick(a: vec<3, f32>) -> f32 { 0.0 }", &|_| None).expect("old order");
        assert_eq!(f.at, 11);
        assert!(f.why.contains("`vec<3, f32>`"), "{}", f.why);
        assert!(f.why.contains("`3` is the element type"), "{}", f.why);
        assert!(f.why.contains("`f32` is the element type"), "{}", f.why);
        assert!(f.why.ends_with("Which was meant?"), "{}", f.why);
        assert!(!f.why.contains("vec<f32, 3>"), "no fix-it: {}", f.why);
    }

    #[test]
    fn a_matrix_names_its_sizes() {
        let f = find("let m: mat<3, 4, f32> = z;", &|_| None).expect("old order");
        assert!(f.why.contains("`3, 4`"), "{}", f.why);
    }

    #[test]
    fn a_declared_constant_first_and_a_type_later_is_the_old_order() {
        for t in [
            "vec<rows, f32>",
            "mat<rows, cols, f32>",
            "spd<rows, m>",
            "banded<rows, f32, lower: 1, upper: 2>",
        ] {
            assert!(old_with_consts(t), "{t}");
        }
    }

    #[test]
    fn a_type_first_and_integer_constants_later_is_accepted() {
        for t in [
            "vec<f32, rows>",
            "mat<f32, rows, cols>",
            "vec<N, 3>",
            "vec<N, M>",
            "vec<N, rows>",
            "vec<m, rows>",
            "mat<N, rows, cols>",
            "vec<rows, cols>",
        ] {
            assert!(!old_with_consts(t), "{t}");
        }
    }

    #[test]
    fn an_unresolved_name_is_read_by_its_spelling_as_before() {
        // `Vx` and `Wy` resolve to nothing: the spelling of a size decides, so neither is a size
        assert!(!old("vec<Vx, Wy>"));
        // `N` is newton (a type) and `T` resolves to nothing: the old order stays refused
        assert!(old("spd<N, T>"));
    }

    #[test]
    fn a_declared_name_shadows_a_unit() {
        let declared = |n: &str| (n == "N").then_some(Class::Const);
        assert!(find("vec<N, f32>", &declared).is_some());
        // the unit `N` and `3`: a type first and a constant later
        assert!(find("vec<N, 3>", &|_| None).is_none());
    }
}
