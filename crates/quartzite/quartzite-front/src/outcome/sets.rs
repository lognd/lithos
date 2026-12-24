//! The set-name checks over `error` items and written sets (quartzite 23.1): `Q25812
//! error_set_name_clash` for a set named twice, `Q25813 error_set_undeclared` for a bare name after
//! `!` that no declaration gives, `Q25814 error_member_payload_restated` for a mention whose payload
//! differs from the one that declared it.

use regolith_syntax::Span;

use super::{ErrKind, ErrorItem, TypeKind, TypeSyntax};

/// A finding of a set-name check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetFinding {
    /// The code, `Q25812`.
    pub code: &'static str,
    /// The slug, `error_set_name_clash`.
    pub slug: &'static str,
    /// Where.
    pub span: Span,
    /// The name the finding is about.
    pub name: String,
    /// A plain-words note.
    pub note: String,
    /// The index of the culprit in the input: of the `items` slice for `Q25812` and `Q25814`, of
    /// the `types` slice for `Q25813`.
    pub index: usize,
}

fn squeeze(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The set-name findings of `items` (the `error` items of a module, in order) and `types` (the
/// types written in its signatures).
#[must_use]
pub fn check_error_sets(items: &[ErrorItem], types: &[&TypeSyntax]) -> Vec<SetFinding> {
    let mut out = Vec::new();
    let mut sets: Vec<&str> = Vec::new();
    let mut owners: Vec<(&str, String)> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if sets.contains(&item.name.as_str()) {
            out.push(SetFinding {
                code: "Q25812",
                slug: "error_set_name_clash",
                span: item.name_span,
                name: item.name.clone(),
                note: format!(
                    "`{}` is already an error set of this module; set and member names share \
                     one namespace, so rename this set",
                    item.name
                ),
                index,
            });
        } else {
            sets.push(&item.name);
        }
        for m in &item.members {
            let Some(payload) = &m.payload else { continue };
            let want = squeeze(payload);
            match owners.iter().find(|(n, _)| *n == m.name) {
                Some((_, have)) if *have != want => out.push(SetFinding {
                    code: "Q25814",
                    slug: "error_member_payload_restated",
                    span: m.span,
                    name: m.name.clone(),
                    note: format!(
                        "`{}({payload})` restates a member declared as `{}({have})`; write `{}` \
                         bare, the payload comes from the one declaration",
                        m.name, m.name, m.name
                    ),
                    index,
                }),
                Some(_) => {}
                None => owners.push((&m.name, want)),
            }
        }
    }
    let mut known: Vec<&str> = sets;
    known.extend(
        items
            .iter()
            .flat_map(|i| i.members.iter().map(|m| m.name.as_str())),
    );
    for t in types {
        groups(t, &mut known);
    }
    for (index, t) in types.iter().enumerate() {
        undeclared(t, &known, index, &mut out);
    }
    out
}

/// The member names a parenthesized set introduces (23.1).
fn groups<'t>(t: &'t TypeSyntax, known: &mut Vec<&'t str>) {
    match &t.kind {
        TypeKind::Named(_) => {}
        TypeKind::Ctor { inner, .. } | TypeKind::Paren(inner) | TypeKind::Optional(inner) => {
            groups(inner, known);
        }
        TypeKind::Outcome { ok, errs, .. } => {
            groups(ok, known);
            if let ErrKind::Group(ms) = &errs.kind {
                known.extend(ms.iter().map(|m| m.name.as_str()));
            }
        }
    }
}

fn undeclared(t: &TypeSyntax, known: &[&str], index: usize, out: &mut Vec<SetFinding>) {
    match &t.kind {
        TypeKind::Named(_) => {}
        TypeKind::Ctor { inner, .. } | TypeKind::Paren(inner) | TypeKind::Optional(inner) => {
            undeclared(inner, known, index, out);
        }
        TypeKind::Outcome { ok, errs, .. } => {
            undeclared(ok, known, index, out);
            // a qualified name is a module's member: resolved with the modules, not here
            if let ErrKind::One(name) = &errs.kind
                && !name.contains('.')
                && !known.contains(&name.as_str())
            {
                let len = u32::try_from(name.len()).unwrap_or(0);
                out.push(SetFinding {
                    code: "Q25813",
                    slug: "error_set_undeclared",
                    span: Span::new(errs.span.end - len, errs.span.end),
                    name: name.clone(),
                    note: format!(
                        "`{name}` names no declared set or member; declare `error {name} = ..;` \
                         or write the members in parentheses"
                    ),
                    index,
                });
            }
        }
    }
}
