//! The removed outcome spelling `error.none`, read at stage 1 in any item text.
//!
//! `none` is not an error name (quartzite 23.1): the absent value is the optional `?T`. The
//! refusal is `Q10301 spelling_outcome_none_member`, at the `none`, whether `error.none` is an
//! expression (`return error.none;`) or an arm pattern (`error.none => ..`). The two readers are
//! the outcome module's: `parse_match` for a `match` block, `parse_error_expr` for the expression
//! form. Text that those readers do not read is left to the item's own reader.

use crate::outcome::{TypeError, parse_error_expr, parse_match};

use super::elemorder::{is_word, mask};
use super::stateform::Found;

/// The refusal of the first `error.none` in `text` (an item), at its byte offsets in `text`.
pub(crate) fn find(text: &str) -> Option<Found> {
    let bytes = mask(text);
    let mut i = 0;
    while i < bytes.len() {
        let starts_word =
            is_word(bytes[i]) && (i == 0 || !(is_word(bytes[i - 1]) || bytes[i - 1] == b'.'));
        if !starts_word {
            i += 1;
            continue;
        }
        let end = word_end(&bytes, i);
        let found = match &text[i..end] {
            "match" => in_match(text, &bytes, i),
            "error" if bytes.get(end) == Some(&b'.') => {
                let name_end = word_end(&bytes, end + 1);
                refusal(parse_error_expr(&text[i..name_end], offset(i)))
            }
            _ => None,
        };
        if found.is_some() {
            return found;
        }
        i = end;
    }
    None
}

/// The refusal of the `match` block that starts at `at`: the text up to its closing brace.
fn in_match(text: &str, bytes: &[u8], at: usize) -> Option<Found> {
    let open = at + bytes[at..].iter().position(|&c| c == b'{')?;
    let mut depth = 0_i32;
    for (k, &c) in bytes.iter().enumerate().skip(open) {
        match c {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return refusal(parse_match(&text[at..=k], offset(at)));
        }
    }
    None
}

/// The end of the word that starts at `at`.
fn word_end(bytes: &[u8], at: usize) -> usize {
    at + bytes[at..].iter().take_while(|&&c| is_word(c)).count()
}

fn offset(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(0)
}

/// The finding of a reader that refused with `Q10301`; any other outcome is no finding here.
fn refusal<T>(read: Result<T, TypeError>) -> Option<Found> {
    let Err(TypeError::Refused(f)) = read else {
        return None;
    };
    Some(Found {
        code: f.code,
        at: f.span.start as usize,
        len: (f.span.end - f.span.start) as usize,
        why: format!("{}: write `{}`", f.slug, f.fixit.as_deref().unwrap_or("")),
    })
}
