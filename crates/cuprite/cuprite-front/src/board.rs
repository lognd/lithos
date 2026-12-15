//! `.cup` boards (cuprite 7.3a): the entries the netlist is built from.

use crate::cursor::{Cursor, Failure, Pos, Source};

/// A board as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Board {
    /// The board name.
    pub name: String,
    /// The revision word.
    pub rev: String,
    /// `use a.b.c [as x];`: alias (or the last segment) and the path.
    pub uses: Vec<(String, Vec<String>)>,
    /// `part` lines in source order.
    pub parts: Vec<Part>,
    /// `net` lines.
    pub nets: Vec<Net>,
    /// `rail` lines.
    pub rails: Vec<Rail>,
    /// `ref .. : ground` lines.
    pub refs: Vec<Reference>,
    /// `unused` lines.
    pub unused: Vec<Unused>,
    /// `boot <part>` lines.
    pub boot: Vec<Boot>,
    /// `power_mode` lines, one per head.
    pub modes: Vec<Mode>,
    /// Rows that do not enter the netlist and are not checked, by leading word.
    pub skipped: Vec<String>,
}

/// `part <name>: <facet>;` or `part <name>[<count>]: <facet>;`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    /// Declared name.
    pub name: String,
    /// `[<count>]`: the parts are `<name>[0]` to `<name>[count - 1]`.
    pub count: Option<u32>,
    /// The facet as written: an alias or a package path.
    pub facet: Vec<String>,
    /// Where.
    pub at: Pos,
}

/// `<part>.<pin> [as <function>] [active_low]`; `<part>` is `<name>` or `<name>[<index>]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Member {
    /// The part.
    pub part: String,
    /// The pin.
    pub pin: String,
    /// `as <function>`.
    pub function: Option<String>,
    /// `active_low`.
    pub active_low: bool,
    /// Where.
    pub at: Pos,
}

/// `net <name>: <type> { .. } [safe(off: ..)]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Net {
    /// Name.
    pub name: String,
    /// `push_pull`, `open_drain`, `analog` or `strap`.
    pub ty: String,
    /// Members in board order.
    pub members: Vec<Member>,
    /// `safe(off: low | high)`.
    pub safe: Option<String>,
    /// Where.
    pub at: Pos,
}

/// `rail <name> from <part>.<pin> { .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rail {
    /// Name.
    pub name: String,
    /// The feeding pin.
    pub from: Member,
    /// Members.
    pub members: Vec<Member>,
    /// Where.
    pub at: Pos,
}

/// `ref <name>: ground { .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reference {
    /// Name.
    pub name: String,
    /// Members.
    pub members: Vec<Member>,
    /// Where.
    pub at: Pos,
}

/// `unused <part>: <mode>;` or `unused { <part>.<pin>, .. }: nc;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unused {
    /// The unnetted pins of one part are tied off by firmware.
    Mode {
        /// The part.
        part: String,
        /// `analog`, `pull_down` or `drive_low`.
        mode: String,
        /// Where.
        at: Pos,
    },
    /// Pins left unconnected on purpose.
    Nc(Vec<Member>),
}

/// `boot <part> { mode: .., debug: .., reset: .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Boot {
    /// The programmed part.
    pub part: String,
    /// The boot source of the mode row, without its dot.
    pub mode: String,
    /// The debug kind.
    pub debug: String,
    /// `<part>.<pin>` or `none`.
    pub reset: String,
    /// Where.
    pub at: Pos,
}

/// One part of a power mode.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModeEntry {
    /// The part.
    pub part: String,
    /// Its facet power state.
    pub state: String,
    /// The named arguments, as written.
    pub args: Vec<(String, String)>,
    /// Where.
    pub at: Pos,
}

/// `power_mode <name> { .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mode {
    /// Name.
    pub name: String,
    /// The parts it names.
    pub entries: Vec<ModeEntry>,
    /// Where.
    pub at: Pos,
}

/// The most parts one declaration places.
const MAX_COUNT: u32 = 1024;

/// The digits of `[<n>]`, after its `[`, and the `]`.
fn index(c: &mut Cursor<'_>) -> Result<u32, Failure> {
    let Ok(n) = c.peek().parse() else {
        return Err(c.unexpected());
    };
    c.next();
    c.expect("]")?;
    Ok(n)
}

/// `<name>` or `<name>[<index>]`: the instance path of one part.
fn part_ref(c: &mut Cursor<'_>) -> Result<String, Failure> {
    let name = c.word()?.to_owned();
    if c.eat("[") {
        let i = index(c)?;
        return Ok(format!("{name}[{i}]"));
    }
    Ok(name)
}

fn member(c: &mut Cursor<'_>) -> Result<Member, Failure> {
    let at = c.pos();
    let part = part_ref(c)?;
    c.expect(".")?;
    let mut m = Member {
        part,
        pin: c.word()?.to_owned(),
        at,
        ..Member::default()
    };
    if c.eat("as") {
        m.function = Some(c.path()?.join("."));
    }
    if c.peek() == "pull" {
        return Err(Failure::not_built("`pull(..)` on a member", &c.pos()));
    }
    m.active_low = c.eat("active_low");
    Ok(m)
}

fn members(c: &mut Cursor<'_>) -> Result<Vec<Member>, Failure> {
    let mut out = Vec::new();
    c.expect("{")?;
    c.list("}", |c| {
        out.push(member(c)?);
        Ok(())
    })?;
    Ok(out)
}

/// A clause after a member list that is not read is refused, never dropped.
fn no_trailer(c: &Cursor<'_>) -> Result<(), Failure> {
    match c.peek() {
        t @ ("leak_allowed" | "assumed" | "source") => {
            Err(Failure::not_built(format!("the `{t}` clause"), &c.pos()))
        }
        _ => Ok(()),
    }
}

/// The next word, one of `allowed`.
fn one_of<'a>(c: &mut Cursor<'a>, allowed: &[&str]) -> Result<&'a str, Failure> {
    if allowed.contains(&c.peek()) {
        Ok(c.next())
    } else {
        Err(c.unexpected())
    }
}

fn net(c: &mut Cursor<'_>, at: Pos) -> Result<Net, Failure> {
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let ty = one_of(c, &["push_pull", "open_drain", "analog", "strap"])?.to_owned();
    if matches!(c.peek(), "edge" | "arbitrated_by") {
        let what = format!("`{}` on a net", c.peek());
        return Err(Failure::not_built(what, &c.pos()));
    }
    let members = members(c)?;
    let mut safe = None;
    if c.eat("safe") {
        c.expect("(")?;
        c.expect("off")?;
        c.expect(":")?;
        safe = Some(one_of(c, &["low", "high"])?.to_owned());
        c.expect(")")?;
    }
    no_trailer(c)?;
    Ok(Net {
        name,
        ty,
        members,
        safe,
        at,
    })
}

fn rail(c: &mut Cursor<'_>, at: Pos) -> Result<Rail, Failure> {
    let name = c.word()?.to_owned();
    c.expect("from")?;
    if c.peek() == "[" {
        return Err(Failure::not_built("a rail with several feeds", &c.pos()));
    }
    let from = member(c)?;
    let members = members(c)?;
    no_trailer(c)?;
    Ok(Rail {
        name,
        from,
        members,
        at,
    })
}

fn reference(c: &mut Cursor<'_>, at: Pos) -> Result<Reference, Failure> {
    let name = c.word()?.to_owned();
    c.expect(":")?;
    if !c.eat("ground") {
        return Err(Failure::not_built(
            "a reference other than `ground`",
            &c.pos(),
        ));
    }
    let members = members(c)?;
    Ok(Reference { name, members, at })
}

fn unused(c: &mut Cursor<'_>, at: Pos) -> Result<Unused, Failure> {
    if c.peek() == "{" {
        let pins = members(c)?;
        c.expect(":")?;
        c.expect("nc")?;
        return Ok(Unused::Nc(pins));
    }
    let part = part_ref(c)?;
    if c.peek() == "{" {
        return Err(Failure::not_built("`unused` with a pin list", &c.pos()));
    }
    c.expect(":")?;
    let mode = one_of(c, &["analog", "pull_down", "drive_low"])?.to_owned();
    Ok(Unused::Mode { part, mode, at })
}

/// `fixed -> .s` or `register(..) -> .s`.
fn boot_row(c: &mut Cursor<'_>) -> Result<String, Failure> {
    let at = c.pos();
    match c.word()? {
        "fixed" => {}
        "register" => c.skip_group()?,
        other => return Err(Failure::not_built(format!("boot mode `{other}`"), &at)),
    }
    c.expect("->")?;
    c.expect(".")?;
    Ok(c.word()?.to_owned())
}

fn boot(c: &mut Cursor<'_>, at: Pos) -> Result<Boot, Failure> {
    let mut b = Boot {
        part: part_ref(c)?,
        at,
        ..Boot::default()
    };
    c.expect("{")?;
    c.list("}", |c| {
        let key_at = c.pos();
        let key = c.word()?;
        c.expect(":")?;
        match key {
            "mode" => b.mode = boot_row(c)?,
            "debug" => {
                c.word()?.clone_into(&mut b.debug);
                if b.debug == "none" || c.eat("on") {
                    c.skip_group()?;
                }
            }
            "reset" => {
                b.reset = if c.eat("none") {
                    "none".to_owned()
                } else {
                    let part = part_ref(c)?;
                    c.expect(".")?;
                    format!("{part}.{}", c.word()?)
                }
            }
            other => {
                return Err(Failure::not_built(format!("boot field `{other}`"), &key_at));
            }
        }
        Ok(())
    })?;
    for (field, v) in [("mode", &b.mode), ("debug", &b.debug), ("reset", &b.reset)] {
        if v.is_empty() {
            let what = format!("field_missing {field}");
            return Err(Failure::user("C53117", &b.at, &[("what", &what)]));
        }
    }
    Ok(b)
}

fn mode_entry(c: &mut Cursor<'_>) -> Result<ModeEntry, Failure> {
    let at = c.pos();
    let part = part_ref(c)?;
    c.expect(":")?;
    let mut e = ModeEntry {
        part,
        state: c.word()?.to_owned(),
        args: Vec::new(),
        at,
    };
    if c.eat("(") {
        c.list(")", |c| {
            let key = c.word()?.to_owned();
            c.expect(":")?;
            let value_at = c.pos();
            let value = c.word()?.to_owned();
            if !matches!(c.peek(), "," | ")") {
                return Err(Failure::not_built("this mode argument", &value_at));
            }
            e.args.push((key, value));
            Ok(())
        })?;
    }
    Ok(e)
}

fn power_mode(c: &mut Cursor<'_>, out: &mut Vec<Mode>) -> Result<(), Failure> {
    let mut heads = Vec::new();
    while !matches!(c.peek(), "{" | ";" | "}" | "") {
        let at = c.pos();
        heads.push((c.word()?.to_owned(), at));
        if c.peek() == "(" {
            return Err(Failure::not_built("a power mode with arguments", &c.pos()));
        }
    }
    if heads.is_empty() {
        return Err(c.unexpected());
    }
    let mut entries = Vec::new();
    if c.eat("{") {
        c.list("}", |c| {
            entries.push(mode_entry(c)?);
            Ok(())
        })?;
    }
    for (name, at) in heads {
        out.push(Mode {
            name,
            entries: entries.clone(),
            at,
        });
    }
    Ok(())
}

/// A row that does not enter the netlist: it ends at its `;` or after its `{ }` block.
fn skip_row(c: &mut Cursor<'_>) -> Result<(), Failure> {
    c.skip_until(&[";", "{"]);
    if c.peek() == "{" {
        c.skip_group()?;
    }
    Ok(())
}

fn part(c: &mut Cursor<'_>, at: Pos) -> Result<Part, Failure> {
    let name = c.word()?.to_owned();
    let mut count = None;
    if c.eat("[") {
        let count_at = c.pos();
        let n = index(c)?;
        if n > MAX_COUNT {
            let what = format!("more than {MAX_COUNT} parts in one declaration");
            return Err(Failure::not_built(what, &count_at));
        }
        count = Some(n);
    }
    c.expect(":")?;
    let facet_at = c.pos();
    let facet: Vec<String> = c.path()?.iter().map(|s| (*s).to_owned()).collect();
    if matches!(facet[0].as_str(), "generic" | "Supply" | "any_of") {
        let what = format!("a `{}` part", facet[0]);
        return Err(Failure::not_built(what, &facet_at));
    }
    if matches!(c.peek(), "{" | "when" | "assumed" | "(") {
        let what = format!("`{}` on a part", c.peek());
        return Err(Failure::not_built(what, &c.pos()));
    }
    c.expect(";")?;
    Ok(Part {
        name,
        count,
        facet,
        at,
    })
}

/// One board entry. `seen` holds the declarations a board must write.
fn entry(c: &mut Cursor<'_>, b: &mut Board, seen: &mut Vec<&'static str>) -> Result<(), Failure> {
    let at = c.pos();
    match c.word()? {
        "boundary" => {
            seen.push("boundary");
            c.skip_group()?;
        }
        "derating" => {
            seen.push("derating");
            c.expect(":")?;
            c.path()?;
        }
        "layout" => {
            seen.push("layout");
            c.expect(":")?;
            c.skip_until(&[";"]);
        }
        "part" => b.parts.push(part(c, at)?),
        "net" => b.nets.push(net(c, at)?),
        "rail" => b.rails.push(rail(c, at)?),
        "ref" => b.refs.push(reference(c, at)?),
        "unused" => b.unused.push(unused(c, at)?),
        "boot" => b.boot.push(boot(c, at)?),
        "identity" => {
            c.expect(":")?;
            if !c.eat("none") {
                return Err(Failure::not_built("a board identity source", &at));
            }
            c.skip_group()?;
        }
        "power_mode" => power_mode(c, &mut b.modes)?,
        w @ ("require" | "carry" | "testpoint" | "mech") => {
            b.skipped.push(w.to_owned());
            skip_row(c)?;
        }
        other => return Err(Failure::not_built(format!("`{other}`"), &at)),
    }
    c.eat(";");
    Ok(())
}

/// The body of `board <name> rev <word> { .. }`, after the word `board`.
fn board(c: &mut Cursor<'_>, b: &mut Board, at: &Pos) -> Result<(), Failure> {
    c.word()?.clone_into(&mut b.name);
    c.expect("rev")?;
    c.word()?.clone_into(&mut b.rev);
    c.expect("{")?;
    let mut seen = Vec::new();
    while !c.eat("}") {
        if c.done() {
            return Err(c.unexpected());
        }
        entry(c, b, &mut seen)?;
    }
    if !b.modes.is_empty() {
        seen.push("power_mode");
    }
    for what in ["boundary", "derating", "layout", "power_mode"] {
        if !seen.contains(&what) {
            let args = [("board", b.name.as_str()), ("what", what)];
            return Err(Failure::user("C53110", at, &args));
        }
    }
    Ok(())
}

/// Read the one board of a `.cup` file.
///
/// # Errors
/// Registered codes for a wrong source (the shared parser's stage-1 codes, `C53110
/// board_declaration_missing`, `C53117 boot_incomplete`); [`Failure::NotBuilt`] for a
/// construct or shape this reader does not build.
// frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::a_construct_the_compiler_does_not_read_is_named_never_dropped
pub fn read_board(src: Source<'_>) -> Result<Board, Failure> {
    let mut c = Cursor::new(src)?;
    let mut b = Board::default();
    let mut found = false;
    while !c.done() {
        let at = c.pos();
        match c.word()? {
            "use" => {
                let path: Vec<String> = c.path()?.iter().map(|s| (*s).to_owned()).collect();
                let alias = if c.eat("as") {
                    c.word()?.to_owned()
                } else {
                    path.last().cloned().unwrap_or_default()
                };
                c.expect(";")?;
                b.uses.push((alias, path));
            }
            "board" if !found => {
                found = true;
                board(&mut c, &mut b, &at)?;
            }
            "test" => {
                b.skipped.push("test".to_owned());
                skip_row(&mut c)?;
            }
            other => return Err(Failure::not_built(format!("top-level `{other}`"), &at)),
        }
    }
    if found {
        Ok(b)
    } else {
        Err(Failure::not_built("a file with no board", &c.pos()))
    }
}
