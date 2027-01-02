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
    /// `port` lines.
    pub ports: Vec<Port>,
    /// `inst` lines of std patterns.
    pub insts: Vec<Inst>,
    /// `refdes { parts: { <path>: "<ref>", .. } }`; `by_class` is read and not kept.
    pub refdes: Option<Refdes>,
    /// The names of the `testpoint` rows, which are not entered into the netlist.
    pub testpoints: Vec<String>,
    /// The `net:` of each testpoint that names one: testpoint name and net name.
    pub testpoint_nets: Vec<(String, String)>,
    /// Each `testpoint` row with its keys as written; the netlist does not enter them.
    pub testpoint_rows: Vec<Testpoint>,
    /// Each `assumed(<slug>, because: "..", expires: "..")` trailer of a net, rail or port.
    pub waivers: Vec<Waiver>,
    /// `layout: kicad_pcb("<path>", ..)`: the layout file as written; `None` for `layout: none`.
    pub layout: Option<String>,
    /// The arguments of the `kicad_pcb(..)` call after the path, as written (`origin: [x, y]`).
    pub layout_args: Option<String>,
    /// The `mech { .. }` row as written (comments and layout collapsed); the layout comparison
    /// reads its `outline`.
    pub mech: Option<String>,
    /// `module <name>(<params>) { .. }` declarations; the bodies are not read.
    pub modules: Vec<Module>,
    /// `proto <Name> { electrical { .. } }` declarations of the file (cuprite 7.6).
    pub protos: Vec<ProtoDecl>,
    /// `inst <name> = <module>(..)` lines.
    pub module_insts: Vec<ModuleInst>,
    /// `identity: strap(..)`; `None` is `identity: none(..)` or no line.
    pub identity: Option<Strap>,
    /// `part` and `connector` lines in source order.
    pub parts: Vec<Part>,
    /// `net` lines.
    pub nets: Vec<Net>,
    /// `rail` lines.
    pub rails: Vec<Rail>,
    /// `ref` lines.
    pub refs: Vec<Reference>,
    /// `bond a -> b at x` lines.
    pub bonds: Vec<Bond>,
    /// `unused` lines.
    pub unused: Vec<Unused>,
    /// `boot <part>` lines.
    pub boot: Vec<Boot>,
    /// `power_mode` lines, one per head.
    pub modes: Vec<Mode>,
    /// `sense_chain` rows in source order.
    pub chains: Vec<Chain>,
    /// The instance of each `require one_shot <inst>: ..` row (cuprite 7.3, CU-B7).
    pub one_shot_rows: Vec<String>,
    /// `axis` lines in source order (cuprite 7.4, decision N14-C108).
    pub axes: Vec<Axis>,
    /// `bus` lines in source order (v0.5, cuprite 7.21).
    pub buses: Vec<Bus>,
    /// `cases.max` of a `policy { }` (cuprite 7.4 The cap); `None` is the default.
    pub cases_max: Option<u64>,
    /// `require` rows that are not an exported row of its own reader, in source order.
    pub rows: Vec<Row>,
    /// `parasitic <net> { c: .. }` rows (7.3): the declared capacitance of a net.
    pub parasitics: Vec<Parasitic>,
    /// The `todo`, `layout` and `power_mode` entries by keyword and place (7.3: board entries,
    /// `C53137 board_only_entry_in_module` in a module).
    pub board_only: Vec<(String, Pos)>,
    /// Rows that do not enter the netlist and are not checked, by leading word.
    pub skipped: Vec<String>,
}

/// `testpoint <name>: Probe { net, class, side, pitch, bandwidth, inject }` (cuprite 7.3): each
/// key as written, `None` when absent; the checks that read them decide what a missing key means.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Testpoint {
    /// The testpoint name.
    pub name: String,
    /// `net:` word.
    pub net: Option<String>,
    /// Where the `net:` value stands.
    pub net_at: Option<Pos>,
    /// `class:` as written (`.pogo`, `.pad`).
    pub class: Option<String>,
    /// `side:` as written (`.top`, `.bottom`).
    pub side: Option<String>,
    /// `pitch:` as written (`2.54mm`).
    pub pitch: Option<String>,
    /// `bandwidth:` as written (`100MHz`).
    pub bandwidth: Option<String>,
    /// The words of `inject: [..]`; empty when absent.
    pub inject: Vec<String>,
    /// Where the row starts.
    pub at: Pos,
}

/// One counted waiver, `assumed(<slug>, because: "..", expires: "..")` (cuprite 7.3), read from
/// a trailer; carried only, no check applies it yet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waiver {
    /// The waiver slug (`net_unreachable`).
    pub slug: String,
    /// The `because:` text, without quotes.
    pub because: String,
    /// The `expires:` text, without quotes.
    pub expires: String,
    /// Where `assumed` is written.
    pub at: Pos,
    /// The name of the net, rail or port whose trailer holds it.
    pub owner: String,
}

/// `parasitic <net> { c: lo..=hi ~ dist source "..", .. }`: the `c` as a band text, the
/// distribution and source clauses removed; `None` when the row states no `c`. Other keys
/// (`l`) are not read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parasitic {
    /// The net the row names.
    pub net: String,
    /// The `c:` band as written (`15pF..=40pF`).
    pub c: Option<String>,
}

/// A `require` row: its name and the axes it quantifies with `over` (cuprite 7.4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// The row name: `<name>` of `require <name>: ..`, `<kind> <subject>` of an exported row,
    /// or the claim text of a nameless row.
    pub name: String,
    /// The path after each `over`, as written (`cells`, `j1.pos`, `power_mode.run`).
    pub over: Vec<String>,
    /// Where the row starts.
    pub at: Pos,
    /// The word after the row kind of `require <kind> <subject>: ..`, with its place.
    pub subject: Option<(String, Pos)>,
    /// The bare words of the claim that may name a board item, with their places.
    pub names: Vec<(String, Pos)>,
}

/// `bus <name>: <Proto> { <role>: <part>.<interface>[(<signal>: <pin>, ..)], .. } [except [<signal>, ..]]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bus {
    /// The bus name.
    pub name: String,
    /// The proto as written, without a face (`I2c`).
    pub proto: String,
    /// The members in written order.
    pub members: Vec<BusMember>,
    /// `except [..]`: the signals declared by hand.
    pub except: Vec<String>,
    /// `assumed(..)` after the bus (decision N14-L901): at most one, owner the bus name.
    pub waivers: Vec<Waiver>,
    /// Where.
    pub at: Pos,
}

/// One member of a `bus`: the role it plays and the interface group of a part.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BusMember {
    /// The role, a face of the proto (`controller`).
    pub role: String,
    /// The part, `<name>` or `<name>[<index>]`.
    pub part: String,
    /// The group of the part's facet `interfaces`.
    pub interface: String,
    /// `(<signal>: <pin>, ..)`: pins that replace the group's; empty for `(..)` or no list.
    pub pins: Vec<(String, String)>,
    /// Where the role is.
    pub at: Pos,
}

/// `axis <name>: [<point>, ..] [on <connector>] [{ <entry>: [<value>, ..], .. }]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Axis {
    /// The axis name.
    pub name: String,
    /// The points, in order.
    pub points: Vec<String>,
    /// `on <connector>`.
    pub on: Option<String>,
    /// The gang entries in written order.
    pub gangs: Vec<Gang>,
    /// Where.
    pub at: Pos,
}

/// One gang entry of an axis: `<part>.<state>` or `<net>.level`, one value per point.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gang {
    /// The entry as written.
    pub entry: String,
    /// The values, in point order.
    pub values: Vec<String>,
    /// Where the entry is.
    pub at: Pos,
}

/// `part <name>: <facet>;` or `part <name>[<count>]: <facet>;`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    /// Declared name.
    pub name: String,
    /// `[<count>]`: the parts are `<name>[0]` to `<name>[count - 1]`.
    pub count: Option<u32>,
    /// The facet as written: an alias or a package path, a gender last on a connector.
    pub facet: Vec<String>,
    /// `(n)`: the member of a connector family with `n` positions.
    pub positions: Option<u32>,
    /// `any_of(..)`: the alternates, each a facet as written; `facet` is empty then.
    pub alternates: Vec<Vec<String>>,
    /// Where the name is.
    pub name_at: Pos,
    /// `when <axis>.<point>` behind a part, as written, and where it stands (a module part).
    pub when: Option<(String, Pos)>,
    /// The body of a `generic.<class>` part, fields in written order.
    pub fields: Vec<GenericField>,
    /// Where.
    pub at: Pos,
}

// frob:accept DUP002 because="GenericField is a plain record; it matches unrelated records only in shape; drop with frob ~ZQQAAW6"
/// `<key>: <value>` of a generic part's body.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GenericField {
    /// Key.
    pub key: String,
    /// The value as written, layout collapsed.
    pub value: String,
    /// Where.
    pub at: Pos,
}

/// `bond <a> -> <b> at <part>;`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bond {
    /// One reference.
    pub a: String,
    /// The other.
    pub b: String,
    /// The part the two meet at.
    pub at_part: String,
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
    /// `pull(up|down)`.
    pub pull: Option<String>,
    /// `active_low`.
    pub active_low: bool,
    /// The first of `as`, `pull`, `active_low` after the pin, and where it stands.
    pub suffix: Option<(String, Pos)>,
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
    /// `arbitrated_by <party>` (E3, 7.11), as written.
    pub arbitrated_by: Option<String>,
    /// What its clauses say besides the members (7.3a).
    pub clauses: Clauses,
    /// Failures of its trailers that a module body keeps for its wire check.
    pub late: Vec<Failure>,
    /// Where.
    pub at: Pos,
    /// Where the net's name is.
    pub name_at: Pos,
}

/// The clauses of a net or rail that the five rules of a wire read (cuprite 7.3 `Two sides of
/// one wire`): what asks (`edge`, `safe`) and what excuses (`arbitrated_by`, `leak_allowed`,
/// `assumed`), each excuse with the place of its word.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Clauses {
    /// `edge <band>`: its tokens joined by one space.
    pub edge: Option<String>,
    /// The excuse words written, in source order, each with its place.
    pub excuses: Vec<(String, Pos)>,
}

/// `rail <name> from <part>.<pin> { .. }` or `rail <name> from [<part>.<pin>, ..] { .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rail {
    /// Name.
    pub name: String,
    /// The feeding pin, or the first entry of a `from [..]` list.
    pub from: Member,
    /// The other entries of a `from [..]` list, in source order.
    pub also: Vec<Member>,
    /// The rail names an `arbitrated_by` party (E3/E4, 7.11).
    pub arbitrated: bool,
    /// `from` is written as a `[..]` list, even of one entry.
    pub listed: bool,
    /// Members.
    pub members: Vec<Member>,
    /// `safe(off: low | high)`.
    pub safe: Option<String>,
    /// What its clauses say besides the members (7.3a).
    pub clauses: Clauses,
    /// Failures of its trailers that a module body keeps for its wire check.
    pub late: Vec<Failure>,
    /// Where the rail line starts.
    pub at: Pos,
    /// Where the rail's name is.
    pub name_at: Pos,
}

impl Rail {
    /// Every entry of `from`, in source order.
    pub fn feeds(&self) -> impl Iterator<Item = &Member> {
        std::iter::once(&self.from).chain(&self.also)
    }

    /// Every pin of the rail: the `from` entries, then the members.
    pub fn pins(&self) -> impl Iterator<Item = &Member> {
        self.feeds().chain(&self.members)
    }
}

// frob:accept DUP002 because="Reference is a plain record; it matches Stage and the other plain records only in shape; drop with frob ~ZQQAAW6"
/// `ref <name>: <kind> [{ .. }]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reference {
    /// Name.
    pub name: String,
    /// `ground`, `chassis` or `pe`.
    pub kind: String,
    /// Members.
    pub members: Vec<Member>,
    /// Where.
    pub at: Pos,
    /// Where the name is.
    pub name_at: Pos,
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
    /// The nets a `strap(..)` mode row reads.
    pub straps: Vec<String>,
    /// The mode row is `register(..)`: a programmed fact, not a level on a pin.
    pub programmed: bool,
    /// The debug kind.
    pub debug: String,
    /// `<part>.<pin>` or `none`.
    pub reset: String,
    /// The path of the host part of `loaded_by: host(..)`, when the record states one.
    pub loaded_by: Option<String>,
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
    /// The arguments of the mode's own head, as written without a leading dot.
    pub args: Vec<(String, String)>,
    /// The parts it names.
    pub entries: Vec<ModeEntry>,
    /// Where.
    pub at: Pos,
}

/// `stage <name> = <head>[(<args>)];` of a sense chain.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stage {
    /// The stage name (`shunt`, `amp`, `adc`).
    pub name: String,
    /// The part or function as written, without its arguments: `rs[0]`, `drv.csa`, `mcu.adc1.ch`.
    pub head: String,
    /// The text of the parenthesised arguments, when written.
    pub args: Option<String>,
    /// Where.
    pub at: Pos,
}

/// `sense_chain <name>: <quantity> { .. }`: the rows that read the board text alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chain {
    /// Name.
    pub name: String,
    /// The quantity word (`Current`, `Voltage`).
    pub quantity: String,
    /// Stages in written order.
    pub stages: Vec<Stage>,
    /// `in_modes [..]`.
    pub in_modes: Vec<String>,
    /// `plant <name>`, when written.
    pub plant: Option<String>,
    /// Where.
    pub at: Pos,
}

/// `port <name>: <proto> on <connector> { .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Port {
    /// Name.
    pub name: String,
    /// The proto path as written.
    pub proto: String,
    /// The declared connector it binds, or the facet of the connector it places.
    pub on: Vec<String>,
    /// `(n)` of the placed connector.
    pub positions: Option<u32>,
    /// `pins { role: position }`.
    pub pins: Vec<(String, String)>,
    /// The other body fields.
    pub fields: Vec<PortField>,
    /// Where the `port` line starts.
    pub at: Pos,
    /// Where the port's name is.
    pub name_at: Pos,
}

/// `<key>: <value> [source ".."]` of a port body.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortField {
    /// Key.
    pub key: String,
    /// The value as written, layout collapsed.
    pub value: String,
    /// The `source` string, quotes included.
    pub source: Option<String>,
    /// Where.
    pub at: Pos,
}

/// `inst <name> = std.<pattern>(..) [source ".."];`; `pattern` is `chopper`, `half_bridges` or
/// `one_shot`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inst {
    /// Instance name.
    pub name: String,
    /// The pattern name.
    pub pattern: String,
    /// The arguments: each is the words it lists (one word unless written `[..]`), flat, in the
    /// order written: the flat view of `elements` (one writer, `inst()`).
    pub args: Vec<(String, Vec<String>)>,
    /// The arguments as elements (decisions N14-L623, N14-L646): each argument is a list of
    /// elements, each element a non-empty list of part words. A bare `q[1]` is the one-element
    /// list `[q[1]]`; a non-list argument is one one-word element; `high: [[q[0], q[6]], q[2]]`
    /// is two elements (two paralleled FETs, one FET).
    pub elements: Vec<(String, Vec<Vec<String>>)>,
    /// `assumed(..)` after the instance (decision N14-L901): at most one, owner the instance name.
    pub waivers: Vec<Waiver>,
    /// Where.
    pub at: Pos,
}

impl Inst {
    /// The words of argument `name` flat, in channel-major order (empty when not written).
    #[must_use]
    pub fn flat(&self, name: &str) -> Vec<&str> {
        self.args
            .iter()
            .find(|(k, _)| k == name)
            .map_or_else(Vec::new, |(_, v)| v.iter().map(String::as_str).collect())
    }
}

/// `refdes { .. }`: the references a board gives its parts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Refdes {
    /// `parts` entries: instance path, reference (unquoted) and where.
    pub parts: Vec<(String, String, Pos)>,
    /// A `by_class` entry is written (read and not kept).
    pub by_class: bool,
    /// Where.
    pub at: Pos,
}

/// `module <name>(<param>: <type>, ..) [proves ..] { .. }`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Module {
    /// Name.
    pub name: String,
    /// Parameter names, with the place of each (decision N14-M243).
    pub params: Vec<String>,
    /// The place of each parameter name, in the order of `params`.
    pub param_at: Vec<Pos>,
    /// The body read as board entries (a module body is `board_entry*`, decision N14-M243);
    /// `None` when the body holds an entry this reader does not build, in which case the
    /// module stays in `skipped` and no check reads it.
    pub body: Option<Box<Board>>,
    /// The module writes a `proves [..] over { .. }` clause: read, compared with nothing
    /// (decision N14-M257).
    pub proves: bool,
    /// Where.
    pub at: Pos,
}

/// `proto <Name> { electrical { faces: [..], roles: { <role>: { kind, from, .. }, .. } } }`
/// (cuprite 7.6): the faces and the `power` roles; a role's other keys are read and not kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProtoDecl {
    /// Name.
    pub name: String,
    /// The faces, in source order.
    pub faces: Vec<String>,
    /// The roles, in source order.
    pub roles: Vec<ProtoRole>,
    /// Where.
    pub at: Pos,
}

/// One role of a [`ProtoDecl`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtoRole {
    /// Name.
    pub name: String,
    /// `kind:` word (`power`, `ground`, `signal`, ..).
    pub kind: String,
    /// `from:` word (a face or `any`), when written.
    pub from: Option<String>,
}

/// `inst <name> = <module>(<param>: <value>, ..);`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModuleInst {
    /// Instance name.
    pub name: String,
    /// The module.
    pub module: String,
    /// The parameters given.
    pub args: Vec<String>,
    /// `assumed(..)` after the instance (decision N14-L901): at most one, owner the instance name.
    pub waivers: Vec<Waiver>,
    /// Where the name is written.
    pub name_at: Pos,
    /// Where.
    pub at: Pos,
}

/// `identity: strap(<operand>, .., levels: [..]);`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Strap {
    /// Nets or pins.
    pub operands: Vec<String>,
    /// `low` or `high`, one per operand.
    pub levels: Vec<String>,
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

/// `<part>.<pin>`, or `<inst>.<port>.<role>` / `<inst>.<word>.<word>` of an instance: the words
/// after the first dot are kept joined by dots in `pin` (decision N14-M247).
fn member(c: &mut Cursor<'_>) -> Result<Member, Failure> {
    let at = c.pos();
    let part = part_ref(c)?;
    c.expect(".")?;
    let mut pin = c.word()?.to_owned();
    while c.eat(".") {
        pin = format!("{pin}.{}", c.word()?);
    }
    let mut m = Member {
        part,
        pin,
        at,
        ..Member::default()
    };
    let w = c.peek();
    m.suffix = matches!(w, "as" | "pull" | "active_low").then(|| (w.to_owned(), c.pos()));
    if c.eat("as") {
        m.function = Some(c.path()?.join("."));
    }
    if c.eat("pull") {
        c.expect("(")?;
        m.pull = Some(c.word()?.to_owned());
        c.expect(")")?;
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

/// The locator after `source`: a string, or a call such as `datasheet(page: 1)`.
fn source_locator(c: &mut Cursor<'_>) -> Result<(), Failure> {
    c.next();
    if c.peek() == "(" {
        c.skip_group()?;
    }
    Ok(())
}

/// The clauses between a net or rail head and its body (7.3a): `edge <band>` (documentation)
/// and `arbitrated_by <party>` (E3, 7.11). `edge` is recorded as not checked and kept as text;
/// the party is returned for the caller to read or to record.
fn head_clauses(
    c: &mut Cursor<'_>,
    skipped: &mut Vec<String>,
    said: &mut Clauses,
) -> Result<Option<String>, Failure> {
    let mut party = None;
    loop {
        match c.peek() {
            "edge" => {
                let from = c.mark();
                c.next();
                c.skip_until(&["{", "arbitrated_by"]);
                said.edge = Some(c.joined(from));
                skipped.push("edge".to_owned());
            }
            "arbitrated_by" => {
                said.excuses.push(("arbitrated_by".to_owned(), c.pos()));
                c.next();
                party = Some(arbiter(c)?);
            }
            _ => return Ok(party),
        }
    }
}

/// The party of `arbitrated_by`: a path (`u2`, `fw.main`) or a subject `<product>:<unit>`
/// (`quartzite:sensor_fw`), as written.
fn arbiter(c: &mut Cursor<'_>) -> Result<String, Failure> {
    let mut text = c.path()?.join(".");
    if c.eat(":") {
        text = format!("{text}:{}", c.path()?.join("."));
    }
    Ok(text)
}

/// The clauses after a member list of a port: see [`wire_trailers`]. A malformed waiver is
/// refused where it stands.
fn trailers(
    c: &mut Cursor<'_>,
    skipped: &mut Vec<String>,
    waivers: &mut Vec<Waiver>,
    owner: &str,
) -> Result<(), Failure> {
    let mut late = Vec::new();
    wire_trailers(
        c,
        skipped,
        waivers,
        &mut Clauses::default(),
        &mut late,
        owner,
    )?;
    late.into_iter().next().map_or(Ok(()), Err)
}

/// The clauses after a member list that state no connectivity: `leak_allowed: .. source ".."`
/// and `assumed(..)`. Each is recorded as not checked except `source`, which states no claim
/// (N14-L922); a bare `source` is refused. The excuses are kept with their places. A waiver
/// whose fields are wrong after its closing parenthesis goes to `late`, for the body that reads
/// the net to refuse where the board refuses it.
fn wire_trailers(
    c: &mut Cursor<'_>,
    skipped: &mut Vec<String>,
    waivers: &mut Vec<Waiver>,
    said: &mut Clauses,
    late: &mut Vec<Failure>,
    owner: &str,
) -> Result<(), Failure> {
    loop {
        match c.peek() {
            "leak_allowed" => {
                said.excuses.push(("leak_allowed".to_owned(), c.pos()));
                c.next();
                c.expect(":")?;
                c.skip_until(&["source", "net", "rail", "ref"]);
                if c.eat("source") {
                    c.next();
                }
                skipped.push("leak_allowed".to_owned());
            }
            "assumed" => {
                let at = c.pos();
                said.excuses.push(("assumed".to_owned(), at.clone()));
                c.next();
                match crate::waiver::read_late(c, at, owner)? {
                    Ok(w) => waivers.push(w),
                    Err(f) => late.push(f),
                }
                skipped.push("assumed".to_owned());
            }
            "source" => {
                c.next();
                source_locator(c)?;
            }
            _ => return Ok(()),
        }
    }
}

/// The words of a probe `class:` (cuprite 7.3 Objects).
const PROBE_CLASSES: [&str; 2] = [".pogo", ".pad"];

/// The words of a probe `side:` (cuprite 7.3 Objects).
const PROBE_SIDES: [&str; 2] = [".top", ".bottom"];

/// The `value` of probe key `key` when it is one of `allowed`, else `R10201 syntax_unexpected`
/// (decision N14-L906).
fn probe_word(key: &str, value: String, allowed: &[&str], at: &Pos) -> Result<String, Failure> {
    if allowed.contains(&value.as_str()) {
        return Ok(value);
    }
    let note = format!(
        "`{value}` is no `{key}` of a `Probe`: expected {}",
        allowed.join(" or ")
    );
    Err(Failure::user_note("R10201", at, note))
}

/// `testpoint <name>: Probe { key: value, .. }`, after the word `testpoint`. The keys of cuprite
/// 7.3 are carried as written; a key of another name, or a `side` or `class` word outside the
/// closed lists, is `R10201 syntax_unexpected` (decision N14-L906).
fn testpoint(c: &mut Cursor<'_>, at: Pos) -> Result<Testpoint, Failure> {
    let mut t = Testpoint {
        name: c.word()?.to_owned(),
        at,
        ..Testpoint::default()
    };
    c.expect(":")?;
    c.word()?;
    c.expect("{")?;
    c.list("}", |c| {
        let key_at = c.pos();
        let key = c.word()?;
        c.expect(":")?;
        if key == "inject" {
            t.inject = c.word_list()?;
            return Ok(());
        }
        let value_at = c.pos();
        let from = c.mark();
        c.skip_until(&[",", "}"]);
        let value = c.slice(from);
        match key {
            "net" => {
                t.net = Some(value);
                t.net_at = Some(value_at.clone());
            }
            "class" => t.class = Some(probe_word(key, value, &PROBE_CLASSES, &value_at)?),
            "side" => t.side = Some(probe_word(key, value, &PROBE_SIDES, &value_at)?),
            "pitch" => t.pitch = Some(value),
            "bandwidth" => t.bandwidth = Some(value),
            _ => {
                let note = format!("`{key}` is no key of a `Probe` (decision N14-L906)");
                return Err(Failure::user_note("R10201", &key_at, note));
            }
        }
        Ok(())
    })?;
    Ok(t)
}

/// The next word, one of `allowed`.
fn one_of<'a>(c: &mut Cursor<'a>, allowed: &[&str]) -> Result<&'a str, Failure> {
    if allowed.contains(&c.peek()) {
        Ok(c.next())
    } else {
        Err(c.unexpected())
    }
}

// frob:accept DUP002 because="net, rail, reference, part and port each read one record's fields from a cursor; the tails match in shape while the fields and diagnostics differ; drop when frob ~ZQQAAW6 ships"
fn net(
    c: &mut Cursor<'_>,
    at: Pos,
    skipped: &mut Vec<String>,
    waivers: &mut Vec<Waiver>,
) -> Result<Net, Failure> {
    let name_at = c.pos();
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let ty = one_of(
        c,
        &["push_pull", "open_drain", "analog", "strap", "inherited"],
    )?
    .to_owned();
    let mut clauses = Clauses::default();
    let arbitrated_by = head_clauses(c, skipped, &mut clauses)?;
    let members = members(c)?;
    let mut late = Vec::new();
    let safe = wire_tail(c, skipped, waivers, &mut clauses, &mut late, &name)?;
    Ok(Net {
        name,
        ty,
        members,
        safe,
        arbitrated_by,
        clauses,
        late,
        at,
        name_at,
    })
}

/// What follows a member list: `safe(off: ..)` and the excuses, in either order.
fn wire_tail(
    c: &mut Cursor<'_>,
    skipped: &mut Vec<String>,
    waivers: &mut Vec<Waiver>,
    said: &mut Clauses,
    late: &mut Vec<Failure>,
    owner: &str,
) -> Result<Option<String>, Failure> {
    let mut safe = safe_clause(c)?;
    wire_trailers(c, skipped, waivers, said, late, owner)?;
    if safe.is_none() {
        safe = safe_clause(c)?;
        wire_trailers(c, skipped, waivers, said, late, owner)?;
    }
    Ok(safe)
}

/// `safe(off: low | high)` behind a member list, when written.
fn safe_clause(c: &mut Cursor<'_>) -> Result<Option<String>, Failure> {
    if !c.eat("safe") {
        return Ok(None);
    }
    c.expect("(")?;
    c.expect("off")?;
    c.expect(":")?;
    let level = one_of(c, &["low", "high"])?.to_owned();
    c.expect(")")?;
    Ok(Some(level))
}

/// The entries after `from`: one member, or a non-empty `[..]` list of them (7.3 Objects).
fn feeds(c: &mut Cursor<'_>) -> Result<Vec<Member>, Failure> {
    if !c.eat("[") {
        return Ok(vec![member(c)?]);
    }
    let at = c.pos();
    let mut out = Vec::new();
    c.list("]", |c| {
        out.push(member(c)?);
        Ok(())
    })?;
    if out.is_empty() {
        return Err(Failure::not_built("an empty `from` list", &at));
    }
    Ok(out)
}

// frob:accept DUP002 because="rail, reference, part and port each read one record's fields from a cursor; the tails match in shape while the fields and diagnostics differ; drop when frob ~ZQQAAW6 ships"
fn rail(
    c: &mut Cursor<'_>,
    at: Pos,
    skipped: &mut Vec<String>,
    waivers: &mut Vec<Waiver>,
) -> Result<Rail, Failure> {
    let name_at = c.pos();
    let name = c.word()?.to_owned();
    c.expect("from")?;
    let listed = c.peek() == "[";
    let mut feeds = feeds(c)?.into_iter();
    let from = feeds.next().expect("feeds reads at least one entry");
    let also = feeds.collect();
    // E4 reads a rail's clause, not E3: it stays named as not checked
    let mut clauses = Clauses::default();
    let arbitrated = head_clauses(c, skipped, &mut clauses)?.is_some();
    if arbitrated {
        skipped.push("arbitrated_by".to_owned());
    }
    let members = members(c)?;
    let mut late = Vec::new();
    let safe = wire_tail(c, skipped, waivers, &mut clauses, &mut late, &name)?;
    Ok(Rail {
        name,
        from,
        also,
        arbitrated,
        listed,
        members,
        safe,
        clauses,
        late,
        at,
        name_at,
    })
}

/// The kind word of a reference: one of the three the board reads.
fn reference_kind(c: &mut Cursor<'_>) -> Result<String, Failure> {
    let at = c.pos();
    match c.word()? {
        kind @ ("ground" | "chassis" | "pe") => Ok(kind.to_owned()),
        other => Err(Failure::not_built(
            format!("a reference of kind `{other}`"),
            &at,
        )),
    }
}

// frob:accept DUP002 because="reference reads one record's fields from a cursor like net, rail, part and port; the tail matches in shape while the fields differ; drop when frob ~ZQQAAW6 ships"
fn reference(c: &mut Cursor<'_>, at: Pos) -> Result<Reference, Failure> {
    let name_at = c.pos();
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let kind = reference_kind(c)?;
    let members = if c.peek() == "{" {
        members(c)?
    } else {
        Vec::new()
    };
    Ok(Reference {
        name,
        kind,
        members,
        at,
        name_at,
    })
}

fn bond(c: &mut Cursor<'_>, at: Pos) -> Result<Bond, Failure> {
    let a = c.word()?.to_owned();
    c.expect("->")?;
    let b = c.word()?.to_owned();
    c.expect("at")?;
    Ok(Bond {
        a,
        b,
        at_part: part_path(c)?,
        at,
    })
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

/// `fixed -> .s`, `register(..) -> .s` or `strap(<net>, ..) -> .s`: the source and the
/// strap nets.
fn boot_row(c: &mut Cursor<'_>) -> Result<(String, Vec<String>, bool), Failure> {
    let at = c.pos();
    let mut straps = Vec::new();
    let mut programmed = false;
    match c.word()? {
        "fixed" => {}
        "register" => {
            programmed = true;
            c.skip_group()?;
        }
        "strap" => {
            c.expect("(")?;
            c.list(")", |c| {
                straps.push(c.word()?.to_owned());
                Ok(())
            })?;
        }
        other => return Err(Failure::not_built(format!("boot mode `{other}`"), &at)),
    }
    c.expect("->")?;
    c.expect(".")?;
    Ok((c.word()?.to_owned(), straps, programmed))
}

/// A part by its path, `u3` or `m.u3` (an instance, then the part inside it).
fn part_path(c: &mut Cursor<'_>) -> Result<String, Failure> {
    let mut path = part_ref(c)?;
    while c.peek() == "." {
        c.next();
        path = format!("{path}.{}", part_ref(c)?);
    }
    Ok(path)
}

/// The word `host`, the only source `loaded_by` takes.
fn host_word(c: &mut Cursor<'_>) -> Result<(), Failure> {
    let at = c.pos();
    let how = c.word()?;
    if how != "host" {
        return Err(Failure::not_built(format!("loaded_by `{how}`"), &at));
    }
    Ok(())
}

/// `(<part path>[, over: <bus or port>])`; the path of the host part. The bus or port is read
/// and dropped.
fn host_args(c: &mut Cursor<'_>) -> Result<String, Failure> {
    c.expect("(")?;
    let host = part_path(c)?;
    if c.eat(",") {
        c.expect("over")?;
        c.expect(":")?;
        part_path(c)?;
    }
    c.expect(")")?;
    Ok(host)
}

fn boot(c: &mut Cursor<'_>, at: Pos) -> Result<Boot, Failure> {
    let mut b = Boot {
        part: part_path(c)?,
        at,
        ..Boot::default()
    };
    c.expect("{")?;
    c.list("}", |c| {
        let key_at = c.pos();
        let key = c.word()?;
        c.expect(":")?;
        match key {
            "mode" => (b.mode, b.straps, b.programmed) = boot_row(c)?,
            "loaded_by" => {
                host_word(c)?;
                b.loaded_by = Some(host_args(c)?);
            }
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
                    // `<part path>.<pin>`: the last word is the pin
                    let path = part_path(c)?;
                    if path.contains('.') {
                        path
                    } else {
                        c.expect(".")?;
                        format!("{path}.{}", c.word()?)
                    }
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

/// `( k: v, .. )` with each value one word, an enum value without its dot.
fn mode_args(c: &mut Cursor<'_>) -> Result<Vec<(String, String)>, Failure> {
    let mut out = Vec::new();
    c.expect("(")?;
    c.list(")", |c| {
        let key = c.word()?.to_owned();
        c.expect(":")?;
        let value_at = c.pos();
        c.eat(".");
        let value = c.word()?.to_owned();
        if !matches!(c.peek(), "," | ")") {
            return Err(Failure::not_built("this mode argument", &value_at));
        }
        out.push((key, value));
        Ok(())
    })?;
    Ok(out)
}

fn mode_entry(c: &mut Cursor<'_>) -> Result<ModeEntry, Failure> {
    let at = c.pos();
    let part = part_path(c)?;
    c.expect(":")?;
    let mut e = ModeEntry {
        part,
        state: c.word()?.to_owned(),
        args: Vec::new(),
        at,
    };
    if c.peek() == "(" {
        e.args = mode_args(c)?;
    }
    Ok(e)
}

fn power_mode(c: &mut Cursor<'_>, out: &mut Vec<Mode>) -> Result<(), Failure> {
    let mut heads = Vec::new();
    while !matches!(c.peek(), "{" | ";" | "}" | "") {
        let at = c.pos();
        let name = c.word()?.to_owned();
        let args = if c.peek() == "(" {
            mode_args(c)?
        } else {
            Vec::new()
        };
        heads.push((name, args, at));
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
    for (name, args, at) in heads {
        out.push(Mode {
            name,
            args,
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

/// `stage <name> = <head>[(<args>)];`, after the word `stage`.
fn stage(c: &mut Cursor<'_>, at: Pos) -> Result<Stage, Failure> {
    let name = c.word()?.to_owned();
    c.expect("=")?;
    let from = c.mark();
    c.word()?;
    while c.peek() == "[" || c.eat(".") {
        if c.peek() == "[" {
            c.skip_group()?;
        } else {
            c.word()?;
        }
    }
    let head = c.slice(from);
    let args = if c.peek() == "(" {
        let from = c.mark();
        c.skip_group()?;
        Some(c.slice(from))
    } else {
        None
    };
    Ok(Stage {
        name,
        head,
        args,
        at,
    })
}

/// `sense_chain <name>: <quantity> { .. }`, after the word `sense_chain`. `ref` and `cal` rows do
/// not enter the carry and are named in `skipped`.
fn chain(c: &mut Cursor<'_>, at: Pos, skipped: &mut Vec<String>) -> Result<Chain, Failure> {
    let mut chain = Chain {
        name: c.word()?.to_owned(),
        at,
        ..Chain::default()
    };
    c.expect(":")?;
    c.word()?.clone_into(&mut chain.quantity);
    c.expect("{")?;
    while !c.eat("}") {
        let at = c.pos();
        match c.word()? {
            "stage" => chain.stages.push(stage(c, at)?),
            "in_modes" => {
                chain.in_modes = c.word_list()?;
            }
            "plant" => chain.plant = Some(c.word()?.to_owned()),
            w @ ("ref" | "cal") => {
                skipped.push(format!("sense_chain.{w}"));
                c.skip_until(&[";"]);
            }
            other => {
                return Err(Failure::not_built(
                    format!("sense_chain row `{other}`"),
                    &at,
                ));
            }
        }
        c.expect(";")?;
    }
    Ok(chain)
}

/// `<path>` and the `(n)` of a sized connector.
fn facet_ref(c: &mut Cursor<'_>) -> Result<(Vec<String>, Option<u32>), Failure> {
    let path = c.path()?.iter().map(|s| (*s).to_owned()).collect();
    let mut positions = None;
    if c.eat("(") {
        let Ok(n) = c.peek().parse() else {
            return Err(c.unexpected());
        };
        c.next();
        c.expect(")")?;
        positions = Some(n);
    }
    Ok((path, positions))
}

/// `{ <key>: <value> [source ".."], .. }` of a generic part.
fn generic_body(c: &mut Cursor<'_>) -> Result<Vec<GenericField>, Failure> {
    let mut out = Vec::new();
    c.expect("{")?;
    c.list("}", |c| {
        let at = c.pos();
        let key = c.word()?.to_owned();
        c.expect(":")?;
        let from = c.mark();
        c.skip_until(&[",", "source", "}"]);
        let value = c.slice(from);
        if value.is_empty() {
            return Err(c.unexpected());
        }
        if c.eat("source") {
            c.next();
        }
        out.push(GenericField { key, value, at });
        Ok(())
    })?;
    Ok(out)
}

// frob:accept DUP002 because="part reads one record's fields from a cursor like net, rail, reference and bus; the tail matches in shape while the fields differ; drop when frob ~ZQQAAW6 ships"
fn part(c: &mut Cursor<'_>, at: Pos) -> Result<Part, Failure> {
    let name_at = c.pos();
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
    if c.eat("any_of") {
        let mut alternates = Vec::new();
        c.expect("(")?;
        c.list(")", |c| {
            alternates.push(c.path()?.iter().map(|s| (*s).to_owned()).collect());
            Ok(())
        })?;
        c.expect(";")?;
        return Ok(Part {
            name,
            count,
            alternates,
            name_at,
            at,
            ..Part::default()
        });
    }
    let (facet, positions) = facet_ref(c)?;
    if matches!(facet[0].as_str(), "Supply" | "any_of") {
        let what = format!("a `{}` part", facet[0]);
        return Err(Failure::not_built(what, &facet_at));
    }
    let generic = facet[0] == "generic";
    let mut fields = Vec::new();
    if generic && c.peek() == "{" {
        fields = generic_body(c)?;
        if c.eat("source") {
            c.next();
            if c.peek() == "(" {
                c.skip_group()?;
            }
        }
    }
    let mut when = None;
    if c.peek() == "when" {
        let when_at = c.pos();
        c.next();
        when = Some((c.path()?.join("."), when_at));
    }
    if matches!(c.peek(), "{" | "when" | "assumed" | "(") {
        let what = format!("`{}` on a part", c.peek());
        return Err(Failure::not_built(what, &c.pos()));
    }
    if !generic {
        c.expect(";")?;
    }
    Ok(Part {
        name,
        count,
        facet,
        positions,
        name_at,
        when,
        fields,
        at,
        ..Part::default()
    })
}

/// `connector <name>: <facet> [{ side: .x }]`: a placed part; the side is layout.
fn connector(c: &mut Cursor<'_>, at: Pos) -> Result<Part, Failure> {
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let (facet, positions) = facet_ref(c)?;
    if c.peek() == "{" {
        c.next();
        c.list("}", |c| {
            let key_at = c.pos();
            let key = c.word()?;
            if key != "side" {
                let what = format!("connector field `{key}`");
                return Err(Failure::not_built(what, &key_at));
            }
            c.expect(":")?;
            c.expect(".")?;
            c.word()?;
            Ok(())
        })?;
    } else if c.peek() != ";" {
        return Err(c.unexpected());
    }
    Ok(Part {
        name,
        count: None,
        facet,
        positions,
        fields: Vec::new(),
        at,
        ..Part::default()
    })
}

fn port_field(c: &mut Cursor<'_>, key: String, at: Pos) -> Result<PortField, Failure> {
    c.expect(":")?;
    let from = c.mark();
    c.skip_until(&[",", "source", "}"]);
    let value = c.slice(from);
    if value.is_empty() {
        return Err(c.unexpected());
    }
    let source = c.eat("source").then(|| c.next().to_owned());
    Ok(PortField {
        key,
        value,
        source,
        at,
    })
}

fn port(
    c: &mut Cursor<'_>,
    at: Pos,
    skipped: &mut Vec<String>,
    waivers: &mut Vec<Waiver>,
) -> Result<Port, Failure> {
    let name_at = c.pos();
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let proto = c.path()?.join(".");
    let (on, positions) = if c.eat("on") {
        facet_ref(c)?
    } else {
        (Vec::new(), None)
    };
    let mut p = Port {
        name,
        proto,
        on,
        positions,
        at,
        name_at,
        ..Port::default()
    };
    if c.peek() != "{" {
        // a port with no record: the face alone, nothing declared (7.3, N14-M257)
        trailers(c, skipped, waivers, &p.name)?;
        return Ok(p);
    }
    c.expect("{")?;
    c.list("}", |c| {
        let key_at = c.pos();
        match c.word()? {
            "pins" => {
                c.expect("{")?;
                c.list("}", |c| {
                    let role = c.word()?.to_owned();
                    c.expect(":")?;
                    p.pins.push((role, c.word()?.to_owned()));
                    Ok(())
                })?;
            }
            "supply_event" => {
                skipped.push("supply_event".to_owned());
                c.skip_until(&[",", "}"]);
            }
            key => p.fields.push(port_field(c, key.to_owned(), key_at)?),
        }
        Ok(())
    })?;
    trailers(c, skipped, waivers, &p.name)?;
    Ok(p)
}

/// The rest of `inst <name> = <module>(..) [source ".."];`: the parameter names given.
fn module_inst(
    c: &mut Cursor<'_>,
    name: String,
    name_at: Pos,
    module: String,
    at: Pos,
) -> Result<ModuleInst, Failure> {
    let mut args = Vec::new();
    c.expect("(")?;
    c.list(")", |c| {
        args.push(c.word()?.to_owned());
        c.expect(":")?;
        c.skip_until(&[",", ")"]);
        Ok(())
    })?;
    let waivers = inst_suffix(c, &name)?;
    Ok(ModuleInst {
        name,
        module,
        args,
        waivers,
        name_at,
        at,
    })
}

/// `[assumed(..)]` (`assumed_sfx`, 7.3a): the waiver of an instance or a bus, at most one.
fn assumed_sfx(c: &mut Cursor<'_>, owner: &str) -> Result<Vec<Waiver>, Failure> {
    let mut out = Vec::new();
    if c.peek() == "assumed" {
        let at = c.pos();
        c.next();
        out.push(crate::waiver::read(c, at, owner)?);
    }
    Ok(out)
}

/// After the `(..)` of an instance: `[source ".."] [assumed(..)]`.
fn inst_suffix(c: &mut Cursor<'_>, owner: &str) -> Result<Vec<Waiver>, Failure> {
    if c.eat("source") {
        c.next();
    }
    assumed_sfx(c, owner)
}

/// A word that starts a part name (a letter or `_`).
fn starts_part(word: &str) -> bool {
    word.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_')
}

/// The refusal (`R10201 syntax_unexpected`) of a word that does not start a part of an element.
fn not_a_part(c: &Cursor<'_>) -> Failure {
    let note = format!(
        "`{}` is not a part of an element of a `high` or `low` list",
        c.peek()
    );
    Failure::user_note("R10201", &c.pos(), note)
}

/// After the part `part` of an element: refuse (`R10201 syntax_unexpected`) a pin reference.
fn expect_no_pin(c: &Cursor<'_>, part: &str) -> Result<(), Failure> {
    if c.peek() != "." {
        return Ok(());
    }
    let note = format!("a pin reference after `{part}`: an element lists parts, not pins");
    Err(Failure::user_note("R10201", &c.pos(), note))
}

/// One part word of an element: a part or `name[i]`, never a pin reference.
fn element_word(c: &mut Cursor<'_>) -> Result<String, Failure> {
    if !starts_part(c.peek()) {
        return Err(not_a_part(c));
    }
    let part = part_ref(c)?;
    expect_no_pin(c, &part)?;
    Ok(part)
}

/// After an item of a list: a `,` continues, a `]` ends (the list's `]` is eaten); anything else
/// is `R10201 syntax_unexpected`.
fn more(c: &mut Cursor<'_>) -> Result<bool, Failure> {
    if c.eat(",") {
        return Ok(true);
    }
    if c.eat("]") {
        return Ok(false);
    }
    let note = format!("`{}` in a list of elements: expected `,` or `]`", c.peek());
    Err(Failure::user_note("R10201", &c.pos(), note))
}

/// The elements of a `high` or `low` list, its `[` (at `open`) eaten: `elem := part |
/// "[" part {"," part} [","] "]"`, one nesting level, a trailing `,` allowed, never empty.
fn element_list(c: &mut Cursor<'_>, open: &Pos) -> Result<Vec<Vec<String>>, Failure> {
    let mut out = Vec::new();
    while !c.eat("]") {
        let at = c.pos();
        match c.peek() {
            "," => {
                let note = "an empty element: a `,` with no part before it".to_owned();
                return Err(Failure::user_note("R10201", &at, note));
            }
            "[" => {
                c.next();
                let mut el = Vec::new();
                while !c.eat("]") {
                    if c.peek() == "[" {
                        let note = "a list nested deeper than an element of parts".to_owned();
                        return Err(Failure::user_note("R10201", &c.pos(), note));
                    }
                    if c.peek() == "," {
                        let note = "an empty element: a `,` with no part before it".to_owned();
                        return Err(Failure::user_note("R10201", &c.pos(), note));
                    }
                    el.push(element_word(c)?);
                    if !more(c)? {
                        break;
                    }
                }
                if el.is_empty() {
                    let note = "an empty element `[]`".to_owned();
                    return Err(Failure::user_note("R10201", &at, note));
                }
                out.push(el);
            }
            _ => out.push(vec![element_word(c)?]),
        }
        if !more(c)? {
            break;
        }
    }
    if out.is_empty() {
        let note = "an empty list: `high` and `low` list at least one element".to_owned();
        return Err(Failure::user_note("R10201", open, note));
    }
    Ok(out)
}

fn inst(c: &mut Cursor<'_>, at: Pos, b: &mut Board) -> Result<(), Failure> {
    let name_at = c.pos();
    let name = c.word()?.to_owned();
    c.expect("=")?;
    let target_at = c.pos();
    let target = c.path()?;
    if let [module] = target.as_slice() {
        let mi = module_inst(c, name, name_at, (*module).to_owned(), at)?;
        b.skipped.push("module".to_owned());
        b.module_insts.push(mi);
        return Ok(());
    }
    let ["std", pattern @ ("chopper" | "half_bridges" | "one_shot")] = target.as_slice() else {
        let what = format!("an instance of `{}`", target.join("."));
        return Err(Failure::not_built(what, &target_at));
    };
    let pattern = (*pattern).to_owned();
    let mut elements = Vec::new();
    c.expect("(")?;
    c.list(")", |c| {
        let key = c.word()?.to_owned();
        c.expect(":")?;
        let mut rows: Vec<Vec<String>> = Vec::new();
        if c.peek() == "[" {
            let open = c.pos();
            c.next();
            if key == "high" || key == "low" {
                rows = element_list(c, &open)?;
            } else {
                c.list("]", |c| {
                    if c.peek() == "[" {
                        let note = format!(
                            "a nested list in `{key}`: only `high` and `low` take elements"
                        );
                        return Err(Failure::user_note("R10201", &c.pos(), note));
                    }
                    rows.push(vec![part_ref(c)?]);
                    Ok(())
                })?;
            }
        } else if c.eat(".") {
            rows.push(vec![c.word()?.to_owned()]);
        } else {
            rows.push(vec![part_ref(c)?]);
            if c.peek() == "(" {
                c.skip_group()?;
            }
        }
        elements.push((key, rows));
        Ok(())
    })?;
    let args = elements
        .iter()
        .map(|(k, rows)| (k.clone(), rows.concat()))
        .collect();
    let waivers = inst_suffix(c, &name)?;
    b.insts.push(Inst {
        name,
        pattern,
        args,
        elements,
        waivers,
        at,
    });
    Ok(())
}

fn identity(c: &mut Cursor<'_>, at: Pos) -> Result<Option<Strap>, Failure> {
    c.expect(":")?;
    if c.eat("none") {
        c.skip_group()?;
        return Ok(None);
    }
    if !c.eat("strap") {
        return Err(Failure::not_built("this board identity source", &at));
    }
    let mut s = Strap {
        at,
        ..Strap::default()
    };
    c.expect("(")?;
    c.list(")", |c| {
        let first = part_ref(c)?;
        if first == "levels" && c.eat(":") {
            c.expect("[")?;
            return c.list("]", |c| {
                s.levels.push(one_of(c, &["low", "high"])?.to_owned());
                Ok(())
            });
        }
        let operand = if c.eat(".") {
            format!("{first}.{}", c.word()?)
        } else {
            first
        };
        s.operands.push(operand);
        Ok(())
    })?;
    Ok(Some(s))
}

/// `refdes { [by_class: {..},] [parts: { <path>: "<ref>", .. },] }`, after the word `refdes`.
fn refdes(c: &mut Cursor<'_>, at: Pos) -> Result<Refdes, Failure> {
    let mut r = Refdes {
        at,
        ..Refdes::default()
    };
    c.expect("{")?;
    c.list("}", |c| {
        match c.word()? {
            "by_class" => {
                r.by_class = true;
                c.expect(":")?;
                c.skip_group()?;
            }
            "parts" => {
                c.expect(":")?;
                c.expect("{")?;
                c.list("}", |c| {
                    let at = c.pos();
                    let path = c.path()?.join(".");
                    c.expect(":")?;
                    let value = c.next().trim_matches('"').to_owned();
                    r.parts.push((path, value, at));
                    Ok(())
                })?;
            }
            _ => return Err(c.unexpected()),
        }
        Ok(())
    })?;
    Ok(r)
}

/// The row kinds a `require` may name before a subject (cuprite 7.3a Obligation rows; lithos
/// 3.6, decision N14-L346): `std.rows@n`, which no file registers yet.
const ROW_KINDS: [&str; 11] = [
    "hard_fault",
    "heartbeat",
    "duty_max",
    "progress",
    "phase_limit",
    "drive_limit",
    "part_temp",
    "dead_time",
    "one_shot",
    "loaded",
    "stored",
];

/// Words of a claim that are no name: the connectives of the claim forms and the row
/// quantity of `dead_time`.
const CLAIM_WORDS: [&str; 12] = [
    "within", "when", "on", "and", "or", "not", "in", "true", "false", "margin", "else", "if",
];

/// The clause words that end the claim of a row (cuprite 7.3a).
const CLAUSES: [&str; 5] = ["source", "proved_by", "ref", "at", "over"];

/// `require <row>`, after the word `require`: the row ends at its `;` or after its `{ }` block;
/// every `over <axis>` is recorded, with the subject word of a row kind and the names its
/// claim reads. A word before the subject that is no row kind is `R10201 syntax_unexpected`
/// (lithos grammar check 15).
fn require(c: &mut Cursor<'_>, at: Pos) -> Result<Row, Failure> {
    let from = c.mark();
    let mut over = Vec::new();
    loop {
        c.skip_until(&[";", "{", "over"]);
        if !c.eat("over") {
            break;
        }
        over.push(c.path()?.join("."));
    }
    let words = c.words_from(from);
    // A head is the words (and dots) before a first `:`; a `:` after other tokens is the
    // named argument of a call in a nameless claim.
    let colon = words.iter().position(|(t, _, _)| *t == ":");
    let head_len = colon.filter(|&k| words[..k].iter().all(|(t, w, _)| *w || *t == "."));
    let mut subject = None;
    if head_len.is_some_and(|k| k >= 2) {
        let (kind, _, kind_at) = &words[0];
        if !ROW_KINDS.contains(kind) {
            let note = format!(
                "`{kind}` is no row kind of `require <kind> <subject>: ..` (hard_fault, heartbeat, duty_max, progress, phase_limit, drive_limit, part_temp, dead_time, one_shot, stored); a claim with a name of its own is `require <name>: ..`"
            );
            return Err(Failure::user_note("R10201", kind_at, note));
        }
        // `progress <name>` declares its name; every other kind names a board item.
        if *kind != "progress" {
            let (subj, _, subj_at) = &words[1];
            subject = Some(((*subj).to_owned(), subj_at.clone()));
        }
    }
    let mut names = Vec::new();
    let mut depth = 0_u32;
    for (i, (t, is_word, pos)) in words.iter().enumerate().skip(head_len.map_or(0, |k| k + 1)) {
        match *t {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 && CLAUSES.contains(t) {
            break;
        }
        let at = |d: usize| words.get(i + d).map_or("", |w| w.0);
        let before = if i == 0 { "" } else { words[i - 1].0 };
        if *is_word && before != "." && !CLAIM_WORDS.contains(t) && at(1) != "(" && at(1) != ":" {
            names.push(((*t).to_owned(), pos.clone()));
        }
    }
    if c.peek() == "{" {
        c.skip_group()?;
    }
    Ok(Row {
        name: c.name_before_colon(from),
        over,
        at,
        subject,
        names,
    })
}

/// `policy { ..<base>, cases.max: <n> }`, after the word `policy`: the base and `cases.max` are
/// read; any other key is a construct this reader does not build.
fn policy(c: &mut Cursor<'_>, cases_max: &mut Option<u64>) -> Result<(), Failure> {
    c.expect("{")?;
    c.list("}", |c| {
        if c.eat("..") {
            c.path()?;
            return Ok(());
        }
        let at = c.pos();
        let key = c.path()?.join(".");
        c.expect(":")?;
        if key != "cases.max" {
            return Err(Failure::not_built(format!("policy key `{key}`"), &at));
        }
        let n = c.word()?;
        *cases_max = Some(
            n.parse()
                .map_err(|_| Failure::not_built("a `cases.max` that is no integer", &at))?,
        );
        Ok(())
    })
}

/// `bus <name>: <Proto> { .. } [except [..]]`, after the word `bus`.
fn bus(c: &mut Cursor<'_>, at: Pos) -> Result<Bus, Failure> {
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let proto = c.path()?.join(".");
    let mut members = Vec::new();
    c.expect("{")?;
    c.list("}", |c| {
        let at = c.pos();
        let role = c.word()?.to_owned();
        c.expect(":")?;
        let part = part_ref(c)?;
        c.expect(".")?;
        let interface = c.word()?.to_owned();
        let mut pins = Vec::new();
        if c.eat("(") {
            if c.eat("..") {
                c.expect(")")?;
            } else {
                c.list(")", |c| {
                    let signal = c.word()?.to_owned();
                    c.expect(":")?;
                    pins.push((signal, c.word()?.to_owned()));
                    Ok(())
                })?;
            }
        }
        members.push(BusMember {
            role,
            part,
            interface,
            pins,
            at,
        });
        Ok(())
    })?;
    let except = if c.eat("except") {
        c.word_list()?
    } else {
        Vec::new()
    };
    let waivers = assumed_sfx(c, &name)?;
    Ok(Bus {
        name,
        proto,
        members,
        except,
        waivers,
        at,
    })
}

/// `axis <name>: [..] [on <connector>] [{ .. }]`, after the word `axis`.
fn axis(c: &mut Cursor<'_>, at: Pos) -> Result<Axis, Failure> {
    let name = c.word()?.to_owned();
    c.expect(":")?;
    let points = c.word_list()?;
    let on = if c.eat("on") {
        Some(part_path(c)?)
    } else {
        None
    };
    let mut gangs = Vec::new();
    if c.eat("{") {
        c.list("}", |c| {
            let at = c.pos();
            let entry = c.path()?.join(".");
            c.expect(":")?;
            let values = c.word_list()?;
            gangs.push(Gang { entry, values, at });
            Ok(())
        })?;
    }
    Ok(Axis {
        name,
        points,
        on,
        gangs,
        at,
    })
}

/// `parasitic <net> { c: <band> ~ <dist> source "..", .. }`: the declared bus capacitance is read
/// (the rise-time check, 7.5 E3); every other key stays skipped, and the row is named skipped.
fn parasitic(c: &mut Cursor<'_>, b: &mut Board) -> Result<(), Failure> {
    b.skipped.push("parasitic".to_owned());
    let net = c.word()?.to_owned();
    let mut row = Parasitic { net, c: None };
    c.expect("{")?;
    c.list("}", |c| {
        let key = c.word()?;
        c.expect(":")?;
        let from = c.mark();
        c.skip_until(&[",", "}"]);
        if key == "c" {
            let text = c.slice(from);
            let end = text
                .find(" ~")
                .or_else(|| text.find(" source"))
                .unwrap_or(text.len());
            row.c = Some(text[..end].trim().to_owned());
        }
        Ok(())
    })?;
    b.parasitics.push(row);
    Ok(())
}

/// One board entry. `seen` holds the declarations a board must write.
fn entry(c: &mut Cursor<'_>, b: &mut Board, seen: &mut Vec<&'static str>) -> Result<(), Failure> {
    let at = c.pos();
    match c.word()? {
        "refdes" => {
            if b.refdes.is_some() {
                return Err(Failure::not_built("a second `refdes`", &at));
            }
            b.refdes = Some(refdes(c, at)?);
        }
        "testpoint" => {
            b.skipped.push("testpoint".to_owned());
            let t = testpoint(c, at)?;
            if let Some(net) = &t.net {
                b.testpoint_nets.push((t.name.clone(), net.clone()));
            }
            b.testpoints.push(t.name.clone());
            b.testpoint_rows.push(t);
        }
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
            b.board_only.push(("layout".to_owned(), at.clone()));
            seen.push("layout");
            layout_line(c, b)?;
        }
        "part" => b.parts.push(part(c, at)?),
        "net" => {
            let n = net(c, at, &mut b.skipped, &mut b.waivers)?;
            b.nets.push(n);
        }
        "rail" => {
            let r = rail(c, at, &mut b.skipped, &mut b.waivers)?;
            b.rails.push(r);
        }
        "axis" => {
            let a = axis(c, at)?;
            b.axes.push(a);
        }
        "policy" => policy(c, &mut b.cases_max)?,
        "todo" => b.board_only.push(("todo".to_owned(), at)),
        "bus" => {
            let x = bus(c, at)?;
            b.buses.push(x);
        }
        "ref" => b.refs.push(reference(c, at)?),
        "bond" => b.bonds.push(bond(c, at)?),
        "unused" => b.unused.push(unused(c, at)?),
        "boot" => b.boot.push(boot(c, at)?),
        "identity" => b.identity = identity(c, at)?,
        "connector" => b.parts.push(connector(c, at)?),
        "port" => {
            let p = port(c, at, &mut b.skipped, &mut b.waivers)?;
            b.ports.push(p);
        }
        "inst" => inst(c, at, b)?,
        "power_mode" => {
            b.board_only.push(("power_mode".to_owned(), at));
            power_mode(c, &mut b.modes)?;
        }
        "sense_chain" => {
            let ch = chain(c, at, &mut b.skipped)?;
            b.chains.push(ch);
        }
        "parasitic" => parasitic(c, b)?,
        w @ ("require" | "carry" | "mech" | "plant" | "correlated") => {
            b.skipped.push(w.to_owned());
            if w == "require" && c.eat("one_shot") {
                b.one_shot_rows.push(c.word()?.to_owned());
                skip_row(c)?;
            } else if w == "require" {
                let r = require(c, at)?;
                b.rows.push(r);
            } else if w == "mech" {
                let from = c.mark();
                skip_row(c)?;
                b.mech = Some(c.slice(from));
            } else {
                skip_row(c)?;
            }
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
        let nets = b.nets.last().into_iter().map(|n| &n.late);
        let rails = b.rails.last().into_iter().map(|r| &r.late);
        if let Some(f) = nets.chain(rails).flatten().next() {
            return Err(f.clone());
        }
    }
    if !b.modes.is_empty() {
        seen.push("power_mode");
    }
    for what in ["boundary", "derating", "layout", "power_mode"] {
        if !seen.contains(&what) {
            let args = [
                ("board", b.name.as_str()),
                ("what", what),
                ("lo", "-40 degC"),
                ("hi", "85 degC"),
            ];
            return Err(Failure::user("C53110", at, &args));
        }
    }
    Ok(())
}

/// `module <name>(<params>) [proves ..] { .. }`, after the word `module`; the body is skipped.
fn module(c: &mut Cursor<'_>, at: Pos) -> Result<Module, Failure> {
    let name = c.word()?.to_owned();
    let (params, param_at) = module_params(c)?;
    let proves = proves_clause(c)?;
    let body = module_skipping_body(c)?;
    Ok(Module {
        name,
        params,
        param_at,
        body,
        proves,
        at,
    })
}

/// `proves [<name>, ..] over { .. }` of a module head; `true` when one is written.
fn proves_clause(c: &mut Cursor<'_>) -> Result<bool, Failure> {
    if !c.eat("proves") {
        return Ok(false);
    }
    c.skip_group()?;
    c.expect("over")?;
    c.skip_group()?;
    Ok(true)
}

/// The parameter names of a module and where each is written.
fn module_params(c: &mut Cursor<'_>) -> Result<(Vec<String>, Vec<Pos>), Failure> {
    let mut params = Vec::new();
    let mut param_at = Vec::new();
    c.expect("(")?;
    c.list(")", |c| {
        param_at.push(c.pos());
        params.push(c.word()?.to_owned());
        c.expect(":")?;
        c.skip_until(&[",", ")"]);
        Ok(())
    })?;
    Ok((params, param_at))
}

/// Read a module body as board entries; one that is not built is stepped past as a group.
fn module_skipping_body(c: &mut Cursor<'_>) -> Result<Option<Box<Board>>, Failure> {
    c.skip_until(&["{"]);
    let open = c.mark();
    let body = module_body(c);
    if body.is_none() {
        c.rewind(open);
        c.skip_group()?;
    }
    Ok(body)
}

/// The entries of a module body, read as the entries of a board; `None` when one is not built.
fn module_body(c: &mut Cursor<'_>) -> Option<Box<Board>> {
    let mut sub = Board::default();
    let mut seen = Vec::new();
    c.expect("{").ok()?;
    while !c.eat("}") {
        if c.done() {
            return None;
        }
        entry(c, &mut sub, &mut seen).ok()?;
    }
    Some(Box::new(sub))
}

/// The path of a `use`: `a.b.c`, or a registry path `galena:top.interface` whose first segment
/// is the whole `galena:top` (cuprite 7.6).
fn use_path(c: &mut Cursor<'_>) -> Result<Vec<String>, Failure> {
    let mut path = vec![c.word()?.to_owned()];
    if c.eat(":") {
        let package = c.word()?;
        path[0] = format!("{}:{package}", path[0]);
    }
    while c.eat(".") {
        path.push(c.word()?.to_owned());
    }
    Ok(path)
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
                let path = use_path(&mut c)?;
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
            "policy" => policy(&mut c, &mut b.cases_max)?,
            "proto" => {
                let p = proto_decl(&mut c, at)?;
                b.protos.push(p);
            }
            "module" => {
                let m = module(&mut c, at)?;
                b.skipped.push("module".to_owned());
                b.modules.push(m);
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

/// `proto <Name> { electrical { faces: [..], roles: { .. }, [optional: [..],] } }`, after the
/// word `proto`; a key this reader does not build is named, never dropped.
fn proto_decl(c: &mut Cursor<'_>, at: Pos) -> Result<ProtoDecl, Failure> {
    let name = c.word()?.to_owned();
    let mut p = ProtoDecl {
        name,
        faces: Vec::new(),
        roles: Vec::new(),
        at,
    };
    c.expect("{")?;
    c.expect("electrical")?;
    c.expect("{")?;
    c.list("}", |c| {
        let at = c.pos();
        match c.word()? {
            "faces" => {
                c.expect(":")?;
                p.faces = c.word_list()?;
            }
            "optional" => {
                c.expect(":")?;
                c.word_list()?;
            }
            "roles" => {
                c.expect(":")?;
                c.expect("{")?;
                c.list("}", |c| {
                    let name = c.word()?.to_owned();
                    c.expect(":")?;
                    let mut role = ProtoRole {
                        name,
                        kind: String::new(),
                        from: None,
                    };
                    c.expect("{")?;
                    c.list("}", |c| {
                        let key = c.word()?;
                        c.expect(":")?;
                        let value = c.word()?.to_owned();
                        match key {
                            "kind" => role.kind = value,
                            "from" => role.from = Some(value),
                            _ => {}
                        }
                        Ok(())
                    })?;
                    p.roles.push(role);
                    Ok(())
                })?;
            }
            other => {
                return Err(Failure::not_built(format!("proto key `{other}`"), &at));
            }
        }
        Ok(())
    })?;
    c.expect("}")?;
    Ok(p)
}

/// The rest of a `layout:` line after its word: `kicad_pcb("<path>", ..);` or `none ..;`.
fn layout_line(c: &mut Cursor<'_>, b: &mut Board) -> Result<(), Failure> {
    c.expect(":")?;
    if c.eat("kicad_pcb") {
        c.expect("(")?;
        b.layout = Some(c.next().trim_matches('"').to_owned());
        let from = c.mark();
        c.skip_until(&[")"]);
        b.layout_args = Some(c.slice(from));
        c.expect(")")?;
    }
    c.skip_until(&[";"]);
    Ok(())
}
