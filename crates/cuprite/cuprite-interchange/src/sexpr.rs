//! KiCad s-expressions: lists of atoms; a quoted string is an atom without its quotes.

/// A node: an atom or a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Node {
    /// A bare word, a number or a quoted string.
    Atom(String),
    /// `( .. )`.
    List(Vec<Node>),
}

impl Node {
    /// The text of an atom.
    pub(crate) fn atom(&self) -> Option<&str> {
        match self {
            Node::Atom(a) => Some(a),
            Node::List(_) => None,
        }
    }

    /// The items of a list; an atom has none.
    pub(crate) fn items(&self) -> &[Node] {
        match self {
            Node::List(l) => l,
            Node::Atom(_) => &[],
        }
    }

    /// The first atom of a list: the node's name.
    pub(crate) fn head(&self) -> Option<&str> {
        self.items().first().and_then(Node::atom)
    }

    /// The child lists whose head is `name`.
    pub(crate) fn children<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.items().iter().filter(move |n| n.head() == Some(name))
    }

    /// The atom after the head of the first child `name`.
    pub(crate) fn field<'a>(&'a self, name: &'a str) -> Option<&'a str> {
        self.children(name)
            .next()
            .and_then(|c| c.items().get(1))
            .and_then(Node::atom)
    }
}

/// The first expression of `text`.
///
/// # Errors
/// A reason, for text that is not one balanced expression.
pub(crate) fn parse(text: &str) -> Result<Node, String> {
    let mut stack: Vec<Vec<Node>> = Vec::new();
    let mut done: Option<Node> = None;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let node = match c {
            c if c.is_whitespace() => continue,
            '(' => {
                stack.push(Vec::new());
                continue;
            }
            ')' => Node::List(stack.pop().ok_or("an unmatched `)`")?),
            '"' => {
                let mut s = String::new();
                loop {
                    match chars.next() {
                        None => return Err("an unterminated string".to_owned()),
                        Some('"') => break,
                        Some('\\') => s.extend(chars.next()),
                        Some(x) => s.push(x),
                    }
                }
                Node::Atom(s)
            }
            first => {
                let mut s = String::from(first);
                while let Some(&x) = chars.peek() {
                    if x.is_whitespace() || x == '(' || x == ')' || x == '"' {
                        break;
                    }
                    s.push(x);
                    chars.next();
                }
                Node::Atom(s)
            }
        };
        match stack.last_mut() {
            Some(top) => top.push(node),
            None if done.is_none() => done = Some(node),
            None => return Err("text after the expression".to_owned()),
        }
    }
    if !stack.is_empty() {
        return Err("an unclosed `(`".to_owned());
    }
    done.ok_or_else(|| "no expression".to_owned())
}
