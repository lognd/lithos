//! Outcome types and `error` items (quartzite 15.5, 23.1; decisions N14-M241 to N14-M251).
//! Stub: the reader is written against `tests/outcome.rs`.

use regolith_syntax::Span;

/// A type as written, with spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSyntax {
    /// The text of the type in the source.
    pub span: Span,
    /// The form.
    pub kind: TypeKind,
}

/// The forms of a type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    /// A name with its arguments, as written: `u8`, `V<fixed<i16, 11>>`.
    Named(String),
    /// A prefix constructor over the ok type: `&`, `&mut`, `[]`, `[N]`, `secret`.
    Ctor {
        /// The prefix as written, without spaces.
        prefix: String,
        /// The operand.
        inner: Box<TypeSyntax>,
    },
    /// `( T )`, kept as written.
    Paren(Box<TypeSyntax>),
    /// `?T`: an outcome with an empty set.
    Optional(Box<TypeSyntax>),
    /// `T!E` and `?T!E`.
    Outcome {
        /// A leading `?`.
        optional: bool,
        /// The ok type.
        ok: Box<TypeSyntax>,
        /// The set after `!`.
        errs: ErrSet,
    },
}

/// The set after `!`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrSet {
    /// From `!` to the end of the set.
    pub span: Span,
    /// The form.
    pub kind: ErrKind,
}

/// The forms of an error set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrKind {
    /// `!auto`.
    Auto,
    /// One member or set name.
    One(String),
    /// `!(A | B)`.
    Group(Vec<ErrMember>),
}

/// One name of an error set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrMember {
    /// The name.
    pub name: String,
    /// Where it is.
    pub span: Span,
}

/// A syntax refusal with a registered code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The code, `Q10208`.
    pub code: &'static str,
    /// The slug, `type_outcome_union_unparenthesized`.
    pub slug: &'static str,
    /// Where.
    pub span: Span,
    /// The fix-it text, when the spec gives one.
    pub fixit: Option<String>,
}

/// Why a type was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeError {
    /// A spec-stated syntax refusal.
    Refused(Finding),
    /// Text that is no type form of this reader.
    Unread(Span),
}

/// A type from `text`, whose first byte is at offset `base` of the source.
///
/// # Errors
/// [`TypeError::Refused`] for a spelling the spec refuses, [`TypeError::Unread`] otherwise.
pub fn parse_type(text: &str, base: u32) -> Result<TypeSyntax, TypeError> {
    let _ = text;
    Err(TypeError::Unread(Span::new(base, base)))
}

/// One member of an `error` item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorMember {
    /// The member or set name.
    pub name: String,
    /// Where it is.
    pub span: Span,
    /// The payload text between the parentheses, when written.
    pub payload: Option<String>,
}

/// `error <Name> = <member> | ..;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorItem {
    /// The set name.
    pub name: String,
    /// Where the name is.
    pub name_span: Span,
    /// The members and composed sets, in order.
    pub members: Vec<ErrorMember>,
    /// The item.
    pub span: Span,
}

/// An `error` item from `text`, whose first byte is at offset `base`.
///
/// # Errors
/// [`TypeError::Unread`] for text that is no `error` item.
pub fn parse_error_item(text: &str, base: u32) -> Result<ErrorItem, TypeError> {
    let _ = text;
    Err(TypeError::Unread(Span::new(base, base)))
}
