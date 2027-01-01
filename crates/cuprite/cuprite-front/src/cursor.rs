//! The token cursor both readers walk, and the refusals they return.

use regolith_diag::{Code, Diagnostic, Span};
use regolith_syntax::{Level, LineIndex, Node, Product, Token, TokenKind as Kind, parse};

/// One source file: a workspace-relative path and its text.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    /// The path diagnostics name.
    pub path: &'a str,
    /// The text.
    pub text: &'a str,
}

/// A 1-based place in a source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pos {
    /// The file.
    pub path: String,
    /// The line.
    pub line: u32,
    /// The column.
    pub col: u32,
}

/// Why a source was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The design is wrong: registered codes.
    User(Vec<Diagnostic>),
    /// The design uses a construct this toolchain does not build yet.
    NotBuilt {
        /// The construct, in plain words.
        what: String,
        /// The file.
        path: String,
        /// The line.
        line: u32,
        /// The column.
        col: u32,
    },
}

/// The one-point span of `at`.
pub(crate) fn span_of(at: &Pos) -> Span {
    Span {
        file: at.path.clone(),
        line: at.line,
        col: at.col,
        end_line: at.line,
        end_col: at.col,
    }
}

impl Failure {
    /// A registered code at `at` with its message arguments.
    ///
    /// # Panics
    ///
    /// When `code` is not a code literal.
    // frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::wrong_boards_are_refused_with_their_codes
    pub fn user(code: &str, at: &Pos, args: &[(&str, &str)]) -> Failure {
        let code: Code = code.parse().expect("a registered code literal");
        let mut d = Diagnostic::new(code).span(span_of(at));
        for (k, v) in args {
            d = d.arg(*k, *v);
        }
        Failure::User(vec![d])
    }

    /// A registered code at `at` whose message is a plain-words note.
    ///
    /// # Panics
    ///
    /// When `code` is not a code literal.
    pub fn user_note(code: &str, at: &Pos, note: String) -> Failure {
        let code: Code = code.parse().expect("a registered code literal");
        let d = Diagnostic::new(code).span(span_of(at)).note(note);
        Failure::User(vec![d])
    }

    /// A construct this toolchain does not build.
    // frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::a_construct_the_compiler_does_not_read_is_named_never_dropped
    pub fn not_built(what: impl Into<String>, at: &Pos) -> Failure {
        Failure::NotBuilt {
            what: what.into(),
            path: at.path.clone(),
            line: at.line,
            col: at.col,
        }
    }
}

/// The significant tokens of one source, read left to right.
pub(crate) struct Cursor<'a> {
    src: Source<'a>,
    toks: Vec<Token>,
    index: LineIndex,
    at: usize,
}

fn tokens(n: &Node) -> Vec<Token> {
    let mut t = n.tokens();
    t.retain(|t| !t.kind.is_trivia());
    t
}

impl<'a> Cursor<'a> {
    /// Parse `src` with the shared grammar; a stage-1 error stops here.
    pub(crate) fn new(src: Source<'a>) -> Result<Cursor<'a>, Failure> {
        let parsed = parse(src.text, Some(Product::Cuprite));
        let index = LineIndex::new(src.text);
        let errors: Vec<Diagnostic> = parsed
            .diagnostics
            .iter()
            .filter(|d| d.level() == Level::Error)
            .map(|d| d.to_diag(src.path, &index))
            .collect();
        if !errors.is_empty() {
            return Err(Failure::User(errors));
        }
        Ok(Cursor {
            src,
            toks: tokens(&parsed.cst),
            index,
            at: 0,
        })
    }

    pub(crate) fn pos(&self) -> Pos {
        let start = self
            .toks
            .get(self.at)
            .or_else(|| self.toks.last())
            .map_or(0, |t| t.span.start);
        let at = self.index.line_col(start);
        Pos {
            path: self.src.path.to_owned(),
            line: at.line,
            col: at.col,
        }
    }

    pub(crate) fn peek(&self) -> &'a str {
        self.toks.get(self.at).map_or("", |t| t.text(self.src.text))
    }

    pub(crate) fn next(&mut self) -> &'a str {
        let t = self.peek();
        self.at = (self.at + 1).min(self.toks.len());
        t
    }

    pub(crate) fn done(&self) -> bool {
        self.at >= self.toks.len()
    }

    pub(crate) fn eat(&mut self, t: &str) -> bool {
        let hit = self.peek() == t;
        if hit {
            self.next();
        }
        hit
    }

    /// The current token is not the shape read here. The shared parser has already raised
    /// every code a wrong source has, so what reaches this is a form this reader does not
    /// build.
    pub(crate) fn unexpected(&self) -> Failure {
        let found = if self.done() {
            "end of file"
        } else {
            self.peek()
        };
        Failure::not_built(format!("`{found}` here"), &self.pos())
    }

    pub(crate) fn expect(&mut self, t: &str) -> Result<(), Failure> {
        if self.eat(t) {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    pub(crate) fn word(&mut self) -> Result<&'a str, Failure> {
        let ok = self
            .peek()
            .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        if ok {
            Ok(self.next())
        } else {
            Err(self.unexpected())
        }
    }

    /// `a`, `a.b`, `a.b.c`.
    pub(crate) fn path(&mut self) -> Result<Vec<&'a str>, Failure> {
        let mut out = vec![self.word()?];
        while self.eat(".") {
            out.push(self.word()?);
        }
        Ok(out)
    }

    /// Items separated by `,` up to and including `close`; a trailing `,` is allowed.
    pub(crate) fn list(
        &mut self,
        close: &str,
        mut item: impl FnMut(&mut Self) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        while !self.eat(close) {
            item(self)?;
            if !self.eat(",") {
                return self.expect(close);
            }
        }
        Ok(())
    }

    /// `[a, b, ..]`: the words of a bracketed list.
    pub(crate) fn word_list(&mut self) -> Result<Vec<String>, Failure> {
        let mut out = Vec::new();
        self.expect("[")?;
        self.list("]", |c| {
            out.push(c.word()?.to_owned());
            Ok(())
        })?;
        Ok(out)
    }

    /// Skip tokens up to one of `ends` outside every bracket; the end is not consumed. A
    /// closing bracket of an enclosing group also ends the skip.
    pub(crate) fn skip_until(&mut self, ends: &[&str]) {
        let mut depth = 0_u32;
        while !self.done() {
            let t = self.peek();
            if depth == 0 && ends.contains(&t) {
                return;
            }
            match t {
                "{" | "(" | "[" | "#[" | "#(" => depth += 1,
                "}" | ")" | "]" => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                _ => {}
            }
            self.next();
        }
    }

    /// Skip a bracket group starting at the current token.
    pub(crate) fn skip_group(&mut self) -> Result<(), Failure> {
        let close = match self.peek() {
            "{" => "}",
            "(" => ")",
            "[" => "]",
            _ => return Err(self.unexpected()),
        };
        self.next();
        self.skip_until(&[close]);
        self.expect(close)
    }

    /// The tokens from mark `from` to here joined by one space: the text with comments and
    /// layout removed.
    pub(crate) fn joined(&self, from: usize) -> String {
        let parts: Vec<&str> = self.toks[from..self.at]
            .iter()
            .map(|t| t.text(self.src.text))
            .collect();
        parts.join(" ")
    }

    /// The source text from mark `from` to here, each run of layout or comments one space.
    pub(crate) fn slice(&self, from: usize) -> String {
        let mut out = String::new();
        let mut end = None;
        for t in &self.toks[from..self.at] {
            if end.is_some_and(|e| e != t.span.start) {
                out.push(' ');
            }
            out.push_str(t.text(self.src.text));
            end = Some(t.span.end);
        }
        out
    }

    /// The name of the row read from mark `from` to here: the word before a `:` that is one or
    /// two tokens in (`budget:`, `part_temp u1:`), else the tokens before the first `over`.
    pub(crate) fn name_before_colon(&self, from: usize) -> String {
        let text = |i: usize| {
            self.toks
                .get(from + i)
                .filter(|_| from + i < self.at)
                .map_or("", |t| t.text(self.src.text))
        };
        if text(1) == ":" {
            return text(0).to_owned();
        }
        if text(2) == ":" {
            return format!("{} {}", text(0), text(1));
        }
        let words: Vec<&str> = self.toks[from..self.at]
            .iter()
            .map(|t| t.text(self.src.text))
            .take_while(|w| *w != "over")
            .collect();
        words.join(" ")
    }

    pub(crate) fn mark(&self) -> usize {
        self.at
    }

    /// Go back (or forward) to a mark taken with [`Cursor::mark`].
    pub(crate) fn rewind(&mut self, to: usize) {
        self.at = to;
    }

    /// The tokens from mark `from` to here: text, whether the token is a word, and where it
    /// starts.
    pub(crate) fn words_from(&self, from: usize) -> Vec<(&'a str, bool, Pos)> {
        self.toks[from..self.at]
            .iter()
            .map(|t| {
                let at = self.index.line_col(t.span.start);
                let pos = Pos {
                    path: self.src.path.to_owned(),
                    line: at.line,
                    col: at.col,
                };
                (t.text(self.src.text), t.kind == Kind::Word, pos)
            })
            .collect()
    }
}

impl Failure {
    /// The failure with the spans of its diagnostics moved and its words rewritten: `at` gives,
    /// for a line and column, the line, column and length of the name that stands there on
    /// the file as it was written (`None` keeps the span); `text` rewrites each word.
    // frob:tests crates/cuprite/cuprite-board/tests/corpus.rs::refuse_sides_of_release_5_reader
    #[must_use]
    pub fn remapped(
        self,
        at: impl Fn(u32, u32) -> Option<(u32, u32, u32)>,
        text: impl Fn(&str) -> String,
    ) -> Failure {
        match self {
            Failure::User(ds) => Failure::User(
                ds.into_iter()
                    .map(|d| {
                        d.remapped(
                            |s| {
                                let (line, col, len) = at(s.line, s.col)?;
                                Some(Span {
                                    file: s.file.clone(),
                                    line,
                                    col,
                                    end_line: line,
                                    end_col: col + len,
                                })
                            },
                            &text,
                        )
                    })
                    .collect(),
            ),
            Failure::NotBuilt { .. } => self,
        }
    }
}
