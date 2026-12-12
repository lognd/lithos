//! The lossless concrete syntax tree: every token of the source, trivia included, in order.

use crate::lexer::Token;
use crate::pos::Span;

/// The bracket of a [`NodeKind::Group`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Delim {
    /// `( )`.
    Paren,
    /// `[ ]`.
    Bracket,
    /// `#( )`, the elaboration list (galena).
    Elab,
}

/// What an entry starts with (grammar.ebnf.md `entry`); a coarse class from the first words
/// and the product's registry tables, never a full parse of the entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntryKind {
    /// `use ..;`.
    Use,
    /// An item: a `<HEAD>` or `<HEAD2>` word of the product not followed by a head stop.
    Item,
    /// A control form: `if`, `for`, `forall`, `while`, `loop`, `match`, a timed block.
    Control,
    /// A statement led by a `<LEAD>` word.
    Lead,
    /// Anything else: a keyed entry, an assignment, an expression statement, a chain.
    Other,
}

/// The kind of a CST node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// The whole file.
    File,
    /// `#![..]` on the enclosing scope.
    InnerAttr,
    /// `#[..]` on the next entry.
    Attr,
    /// One entry, its terminator (`;` or `,`) included when written.
    Entry(EntryKind),
    /// `{ entry* }`.
    Block,
    /// A balanced bracket group.
    Group(Delim),
}

/// A child of a node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Element {
    /// A token, trivia included.
    Token(Token),
    /// A nested node.
    Node(Node),
}

impl Element {
    /// The span of this element.
    pub fn span(&self) -> Span {
        match self {
            Self::Token(t) => t.span,
            Self::Node(n) => n.span,
        }
    }
}

/// A CST node: its kind, span and children in source order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Node kind.
    pub kind: NodeKind,
    /// Bytes covered (from the first child to the last).
    pub span: Span,
    /// Children in source order.
    pub children: Vec<Element>,
}

impl Node {
    /// Child nodes, in order.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.children.iter().filter_map(|c| match c {
            Element::Node(n) => Some(n),
            Element::Token(_) => None,
        })
    }

    /// Every token under this node, in order.
    pub fn tokens(&self) -> Vec<Token> {
        let mut out = Vec::new();
        self.collect_tokens(&mut out);
        out
    }

    fn collect_tokens(&self, out: &mut Vec<Token>) {
        for c in &self.children {
            match c {
                Element::Token(t) => out.push(*t),
                Element::Node(n) => n.collect_tokens(out),
            }
        }
    }

    /// The source text this node prints: the concatenation of its tokens.
    pub fn print(&self, src: &str) -> String {
        self.tokens().iter().map(|t| t.text(src)).collect()
    }

    /// The entries directly under this node (a file or block).
    pub fn entries(&self) -> impl Iterator<Item = &Node> {
        self.nodes()
            .filter(|n| matches!(n.kind, NodeKind::Entry(_)))
    }
}
