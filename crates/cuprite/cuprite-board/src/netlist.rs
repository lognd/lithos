//! One board to `BoardNetlist@1` (cuprite 7.12).

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{
    Board, Facet, Failure, Member, Part, Pos, Source, Unused, read_board, read_facets,
};
use regolith_carry::{
    Carry, Envelope, Header, NumericEnv, PROFILE_V1, ProducerId, Section, SectionName, Value,
    request_hash,
};
use regolith_hash::sha256;

const PRODUCER: &str = "cuprite";
const NUMERIC_ENV: &str = "exact-rational/dyadic256";

/// A compiled board.
#[derive(Debug, Clone)]
pub struct Compiled {
    /// The board name.
    pub board: String,
    /// Its revision.
    pub rev: String,
    /// The sealed `BoardNetlist@1`.
    pub carry: Carry,
    /// Rows of the source that do not enter the netlist and were not checked.
    pub skipped: Vec<String>,
}

fn leaf(text: &str) -> Value {
    Value::leaf(text).unwrap_or_else(|_| {
        let quoted = text.replace('\\', "\\\\").replace('"', "\\\"");
        Value::leaf(&format!("\"{quoted}\"")).expect("a quoted string is a leaf")
    })
}

fn map<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Map(entries.map(|(k, v)| (k.to_owned(), v)).into())
}

fn hash_value(bytes: &[u8]) -> Value {
    leaf(&sha256(bytes).to_prefixed())
}

/// A part resolved to its facet.
#[derive(Clone)]
struct Resolved<'a> {
    identity: String,
    facet: &'a Facet,
}

fn unresolved(name: &str, at: &Pos) -> Failure {
    let line = format!("{}:{}", at.line, at.col);
    Failure::user("R20201", at, &[("name", name), ("span", &line)])
}

fn resolve<'a>(
    part: &Part,
    board: &Board,
    packages: &'a BTreeMap<&str, Vec<Facet>>,
) -> Result<Resolved<'a>, Failure> {
    let path = match board.uses.iter().find(|(alias, _)| *alias == part.facet[0]) {
        Some((_, target)) => target.iter().chain(&part.facet[1..]).cloned().collect(),
        None => part.facet.clone(),
    };
    let identity: String = path.join(".");
    let found = path.split_last().and_then(|(name, package)| {
        packages
            .get(package.join(".").as_str())?
            .iter()
            .find(|f| f.name == *name)
    });
    match found {
        Some(facet) => Ok(Resolved { identity, facet }),
        None => Err(unresolved(&identity, &part.at)),
    }
}

/// The parts of a board and the pins already placed in a member list.
struct Pins<'a> {
    parts: BTreeMap<String, Resolved<'a>>,
    placed: BTreeSet<(String, String)>,
}

impl<'a> Pins<'a> {
    fn facet(&self, name: &str, at: &Pos) -> Result<&'a Facet, Failure> {
        let part = self.parts.get(name).ok_or_else(|| unresolved(name, at))?;
        Ok(part.facet)
    }

    /// `m` names a pin of a part, its function is one the pin has, and no other member list
    /// holds the pin.
    fn place(&mut self, m: &Member) -> Result<(), Failure> {
        let pin = format!("{}.{}", m.part, m.pin);
        let facet = self.facet(&m.part, &m.at)?;
        if !facet.pins.contains(&m.pin) {
            return Err(unresolved(&pin, &m.at));
        }
        if let Some(f) = &m.function {
            // `gpio.out` and `gpio.in` are every signal pin's; a peripheral signal is an
            // `af` row.
            let row = facet.af.get(&m.pin).is_some_and(|r| r.contains(f));
            if !row && f != "gpio.out" && f != "gpio.in" {
                let args = [("pin", pin.as_str()), ("function", f), ("part", &m.part)];
                return Err(Failure::user("C52201", &m.at, &args));
            }
        }
        if !self.placed.insert((m.part.clone(), m.pin.clone())) {
            let what = format!("pin {pin} in two member lists");
            return Err(Failure::not_built(what, &m.at));
        }
        Ok(())
    }

    fn members(&mut self, list: &[Member]) -> Result<Value, Failure> {
        let mut out = Vec::new();
        for m in list {
            self.place(m)?;
            let mut v = BTreeMap::new();
            v.insert("pin".to_owned(), leaf(&format!("{}.{}", m.part, m.pin)));
            if let Some(f) = &m.function {
                v.insert("as".to_owned(), leaf(f));
            }
            if m.function.is_some() || m.active_low {
                let active = if m.active_low { "low" } else { "high" };
                v.insert("active".to_owned(), leaf(active));
            }
            out.push(Value::Map(v));
        }
        Ok(Value::List(out))
    }
}

fn unique(
    out: &mut BTreeMap<String, Value>,
    name: &str,
    v: Value,
    at: &Pos,
) -> Result<(), Failure> {
    match out.insert(name.to_owned(), v) {
        None => Ok(()),
        Some(_) => Err(Failure::not_built(format!("`{name}` declared twice"), at)),
    }
}

/// The connectivity: `nets`, `rails`, `refs`.
fn wiring(board: &Board, pins: &mut Pins<'_>) -> Result<[Value; 3], Failure> {
    let mut nets = BTreeMap::new();
    for n in &board.nets {
        let mut v = BTreeMap::new();
        v.insert("type".to_owned(), leaf(&n.ty));
        v.insert("members".to_owned(), pins.members(&n.members)?);
        if let Some(off) = &n.safe {
            v.insert("safe".to_owned(), map([("off", leaf(off))]));
        }
        unique(&mut nets, &n.name, Value::Map(v), &n.at)?;
    }
    let mut rails = BTreeMap::new();
    for r in &board.rails {
        pins.place(&r.from)?;
        let from = leaf(&format!("{}.{}", r.from.part, r.from.pin));
        let v = map([("from", from), ("members", pins.members(&r.members)?)]);
        unique(&mut rails, &r.name, v, &r.at)?;
    }
    let mut refs = BTreeMap::new();
    for r in &board.refs {
        let v = map([
            ("kind", leaf("ground")),
            ("members", pins.members(&r.members)?),
        ]);
        unique(&mut refs, &r.name, v, &r.at)?;
    }
    Ok([Value::Map(nets), Value::Map(rails), Value::Map(refs)])
}

/// `unused` and `nc`.
fn tied_off(board: &Board, pins: &mut Pins<'_>) -> Result<(Value, Vec<String>), Failure> {
    let mut unused = BTreeMap::new();
    let mut nc = Vec::new();
    for u in &board.unused {
        match u {
            Unused::Mode { part, mode, at } => {
                pins.facet(part, at)?;
                unique(&mut unused, part, leaf(mode), at)?;
            }
            Unused::Nc(list) => {
                for m in list {
                    pins.place(m)?;
                    nc.push(format!("{}.{}", m.part, m.pin));
                }
            }
        }
    }
    nc.sort();
    Ok((Value::Map(unused), nc))
}

fn boot(board: &Board, pins: &Pins<'_>) -> Result<Value, Failure> {
    let mut out = BTreeMap::new();
    for b in &board.boot {
        let facet = pins.facet(&b.part, &b.at)?;
        if b.debug != "none" && !facet.debug.contains(&b.debug) {
            return Err(unresolved(&b.debug, &b.at));
        }
        if b.reset != "none" {
            let ok = b.reset.split_once('.').is_some_and(|(part, pin)| {
                pins.facet(part, &b.at)
                    .is_ok_and(|f| f.pins.iter().any(|p| p == pin))
            });
            if !ok {
                return Err(unresolved(&b.reset, &b.at));
            }
        }
        let v = map([
            ("debug", leaf(&b.debug)),
            ("mode", leaf(&b.mode)),
            ("reset", leaf(&b.reset)),
        ]);
        unique(&mut out, &b.part, v, &b.at)?;
    }
    Ok(Value::Map(out))
}

fn power_modes(board: &Board, pins: &Pins<'_>) -> Result<Value, Failure> {
    let mut modes = BTreeMap::new();
    for m in &board.modes {
        let mut on = BTreeMap::new();
        for e in &m.entries {
            let facet = pins.facet(&e.part, &e.at)?;
            if !facet.power_states.contains(&e.state) {
                return Err(unresolved(&format!("{}.{}", e.part, e.state), &e.at));
            }
            let mut v = BTreeMap::new();
            v.insert("state".to_owned(), leaf(&e.state));
            for (k, x) in &e.args {
                v.insert(k.clone(), leaf(x));
            }
            unique(&mut on, &e.part, Value::Map(v), &e.at)?;
        }
        unique(&mut modes, &m.name, Value::Map(on), &m.at)?;
    }
    Ok(Value::Map(modes))
}

/// The `---values` fields of the board.
fn values(board: &Board, pins: &mut Pins<'_>) -> Result<BTreeMap<String, Value>, Failure> {
    let [nets, rails, refs] = wiring(board, pins)?;
    let (unused, nc) = tied_off(board, pins)?;
    let mut parts = BTreeMap::new();
    let mut physical = BTreeMap::new();
    for (name, p) in &pins.parts {
        let footprint = p.facet.footprint.as_deref().unwrap_or("none");
        parts.insert(
            name.clone(),
            map([
                ("class", leaf(&p.facet.class)),
                ("facet_hash", hash_value(p.facet.text.as_bytes())),
                ("identity", leaf(&p.identity)),
            ]),
        );
        physical.insert(
            name.clone(),
            map([
                ("footprint", leaf(footprint)),
                ("identity", leaf(&p.identity)),
                ("package", leaf(&p.facet.package)),
            ]),
        );
    }
    // H_phys (cuprite 7.12, Locking): the copper, not the facet rows and not the firmware
    // settings.
    let h_phys = map([
        ("nets", nets.clone()),
        ("parts", Value::Map(physical)),
        ("rails", rails.clone()),
        ("refs", refs.clone()),
    ]);
    let mut out: BTreeMap<String, Value> = [
        ("boot", boot(board, pins)?),
        ("h_phys", hash_value(h_phys.print().as_bytes())),
        ("identity", leaf("none")),
        ("nets", nets),
        ("parts", Value::Map(parts)),
        ("power_modes", power_modes(board, pins)?),
        ("rails", rails),
        ("refs", refs),
        ("unused", unused),
    ]
    .map(|(k, v)| (k.to_owned(), v))
    .into();
    if !nc.is_empty() {
        let list = Value::List(nc.iter().map(|p| leaf(p)).collect());
        out.insert("nc".to_owned(), list);
    }
    Ok(out)
}

fn seal(board: &Board, request: Section, values: &BTreeMap<String, Value>) -> Carry {
    let version = env!("CARGO_PKG_VERSION");
    let request_hash = request_hash(
        &request,
        &ProducerId::new(PRODUCER, version),
        &NumericEnv::new(NUMERIC_ENV),
        PROFILE_V1,
    );
    let subject = format!("cuprite:{}@{}", board.name, board.rev);
    let producer = format!("{PRODUCER} {version}");
    let zero = format!("sha256:{}", "0".repeat(64));
    let mut header = Header::new();
    for (k, v) in [
        ("kind", "BoardNetlist@1"),
        ("subject", &subject),
        ("role", "value"),
        ("origin", "derived"),
        ("posture", "model_derived"),
        ("status", "ok"),
        ("claim_mode", "describes"),
        ("producer", &producer),
        ("profile", PROFILE_V1.0),
        ("numeric_env", NUMERIC_ENV),
        ("platform_scope", "any"),
        ("request_hash", &request_hash.to_prefixed()),
        ("hash", &zero),
        ("self_hash", &zero),
    ] {
        header.set(k, v);
    }
    let envelope = Envelope {
        computed_from: Some(Vec::new()),
        ..Envelope::default()
    };
    let mut carry = Carry::new(header, envelope);
    let mut section = Section::new();
    for (k, v) in values {
        section.insert(k, v.clone());
    }
    carry.set_section(SectionName::Request, Some(request));
    carry.set_section(SectionName::Values, Some(section));
    carry.seal();
    carry
}

/// Compile the board of `source` against the facet files of its packages, each given with
/// its package name (`lib.st`).
///
/// # Errors
/// [`Failure::User`] for a wrong source (the reader's codes, `R20201 name_unresolved` for a
/// part, pin, facet or state that does not exist, `C52201 af_illegal`); [`Failure::NotBuilt`]
/// for a construct the netlist is not built from yet.
// frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::the_fields_quartzite_reads_match_the_authored_fixture
// frob:tests crates/cuprite/cuprite-board/tests/netlist.rs::connectivity_moves_h_phys_and_a_power_mode_does_not
pub fn compile_board(
    source: Source<'_>,
    packages: &[(&str, Source<'_>)],
) -> Result<Compiled, Failure> {
    let board = read_board(source)?;
    let mut facets: BTreeMap<&str, Vec<Facet>> = BTreeMap::new();
    for (name, file) in packages {
        facets.entry(name).or_default().extend(read_facets(*file)?);
    }
    let mut pins = Pins {
        parts: BTreeMap::new(),
        placed: BTreeSet::new(),
    };
    let mut declared = BTreeSet::new();
    for part in &board.parts {
        let resolved = resolve(part, &board, &facets)?;
        if !declared.insert(part.name.as_str()) {
            let what = format!("part `{}` declared twice", part.name);
            return Err(Failure::not_built(what, &part.at));
        }
        match part.count {
            None => {
                pins.parts.insert(part.name.clone(), resolved);
            }
            Some(n) => pins
                .parts
                .extend((0..n).map(|i| (format!("{}[{i}]", part.name), resolved.clone()))),
        }
    }
    let values = values(&board, &mut pins)?;

    let mut request = Section::new();
    request.insert("source", hash_value(source.text.as_bytes()));
    let deps = packages
        .iter()
        .map(|(name, file)| ((*name).to_owned(), hash_value(file.text.as_bytes())))
        .collect();
    request.insert("facets", Value::Map(deps));

    Ok(Compiled {
        carry: seal(&board, request, &values),
        board: board.name,
        rev: board.rev,
        skipped: board.skipped,
    })
}
