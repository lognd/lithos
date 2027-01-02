//! Selecting the one program of a loaded workspace (the slice 3 plan section 3.2;
//! decisions N14-Q263, N14-L418, N14-L420). Pure.

use quartzite_front::File;
use quartzite_front::items::std_module_items;
use regolith_carry::{KindRegistry, PROFILE_V1};
use regolith_diag::{Diagnostic, FixIt, Symbol};

use crate::source::ProgramInput;
use crate::workspace::{
    LoadFailure, Loaded, carry_candidates, carry_uses, code, is_qz, path_uses, span_at,
};

/// The selected program: its name, the stem of its artifacts and the files of its build. The
/// files borrow the bytes of the [`Loaded`] workspace; [`Selected::input`] lends them as the
/// [`ProgramInput`] of `build_program`.
#[derive(Debug, Clone)]
pub struct Selected<'a> {
    /// The member name.
    pub program: Symbol,
    /// The artifact stem: the variant, or `@default` (N14-L422).
    pub stem: String,
    /// The member sources, `tests/` included (N14-L420), in path order.
    pub sources: Vec<File<'a>>,
    /// The carries the sources `use` (N14-L418).
    pub carries: Vec<File<'a>>,
    /// The fact files in the order of N14-Q263.
    pub facts: Vec<File<'a>>,
}

impl Selected<'_> {
    /// The input of `build_program` and `check_program_graph`.
    // frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
    pub fn input(&self) -> ProgramInput<'_> {
        ProgramInput {
            program: &self.program,
            sources: &self.sources,
            carries: &self.carries,
            facts: &self.facts,
        }
    }
}

/// What a fact file states first (N14-Q263: found by content, never by name).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// `arch: <name>;`
    Arch(String),
    /// `part: <identity>, ..;`
    Part(Vec<String>),
    /// `block: <NAME>;`
    Block(String),
}

/// The statements of a fact file with their 1-based line and column, comments dropped.
fn statements(bytes: &[u8]) -> Vec<(usize, usize, String)> {
    String::from_utf8_lossy(bytes)
        .lines()
        .enumerate()
        .filter_map(|(k, l)| {
            let body = l.split("//").next().unwrap_or("");
            let t = body.trim_start();
            (!t.trim().is_empty())
                .then(|| (k + 1, body.len() - t.len() + 1, t.trim_end().to_owned()))
        })
        .collect()
}

fn head_value(stmt: &str, key: &str) -> Option<String> {
    let v = stmt.strip_prefix(key)?.trim_start().strip_prefix(':')?;
    Some(v.split(';').next().unwrap_or("").trim().to_owned())
}

fn kind_of(bytes: &[u8]) -> Option<Kind> {
    let (_, _, first) = statements(bytes).into_iter().next()?;
    if let Some(v) = head_value(&first, "arch") {
        Some(Kind::Arch(v))
    } else if let Some(v) = head_value(&first, "part") {
        Some(Kind::Part(
            v.split(',')
                .map(|x| x.trim().to_owned())
                .filter(|x| !x.is_empty())
                .collect(),
        ))
    } else {
        head_value(&first, "block").map(Kind::Block)
    }
}

/// The `peripheral <name>: <BLOCK> @ ..` rows of a file: line, column, name, block.
fn peripheral_rows(bytes: &[u8]) -> Vec<(usize, usize, String, String)> {
    statements(bytes)
        .into_iter()
        .filter_map(|(line, col, t)| {
            let rest = t.strip_prefix("peripheral ")?;
            let (name, after) = rest.split_once(':')?;
            let block: String = after
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            (!block.is_empty()).then(|| (line, col, name.trim().to_owned(), block))
        })
        .collect()
}

/// The MCU identity a board carry states: the `identity` of the `mcu` part `boot` names.
fn mcu_identity(bytes: &[u8]) -> Option<String> {
    let carry = regolith_carry::parse(bytes, KindRegistry::builtin(), &[PROFILE_V1]).ok()?;
    let values = carry.values()?;
    let parts = values.get("parts")?.as_map()?;
    let boot = values.get("boot")?.as_map()?;
    let mut ids = parts.iter().filter_map(|(name, p)| {
        let p = p.as_map()?;
        let class = p.get("class")?.as_leaf()?.text();
        (class == "mcu" && boot.contains_key(name))
            .then(|| p.get("identity")?.as_leaf().map(|l| l.text().to_owned()))
            .flatten()
    });
    let one = ids.next()?;
    ids.next().is_none().then_some(one)
}

fn duplicated(what: &str, first: &str, second: &str) -> Diagnostic {
    Diagnostic::new(code("Q07003"))
        .note(format!("{what} is stated by `{first}` and by `{second}`"))
        .span(span_at(second, 1, 1, 1))
}

fn absent(
    name: &str,
    layer: &str,
    owner: &str,
    thing: &str,
    source: &str,
    fix: &str,
) -> Diagnostic {
    Diagnostic::new(code("Q07009"))
        .arg("name", name)
        .arg("layer", layer)
        .arg("owner", owner)
        .arg("thing", thing)
        .arg("file or carry", source)
        .arg("where, if known", "no file of this fact set")
        .arg("spelling that works here", fix)
        .witness("name", name)
}

/// A fact file found by content: its path, bytes and the identities its `part:` states.
type PartFile<'a> = (&'a str, &'a [u8], Vec<String>);

/// The facet whose `part:` states the carry's MCU identity (N14-Q263).
fn pick_facet<'a>(
    parts: &[PartFile<'a>],
    identity: Option<&str>,
    carry: &str,
    diags: &mut Vec<Diagnostic>,
) -> Option<(&'a str, &'a [u8], String)> {
    match identity {
        Some(id) => {
            let hits: Vec<_> = parts
                .iter()
                .filter(|p| p.2.iter().any(|x| x == id))
                .collect();
            match hits.as_slice() {
                [one] => Some((one.0, one.1, id.to_owned())),
                [] => {
                    diags.push(absent(
                        id,
                        "part",
                        id,
                        "facet",
                        carry,
                        "add the package that holds the part's facet to `[dependencies]`",
                    ));
                    None
                }
                [first, second, ..] => {
                    diags.push(duplicated(&format!("part `{id}`"), first.0, second.0));
                    None
                }
            }
        }
        // The carry does not parse: its own refusal comes from the build (R008xx); take the one
        // facet there is, so that refusal is the one printed.
        None => {
            if let [one] = parts {
                Some((one.0, one.1, one.2.join(", ")))
            } else {
                diags.push(absent(
                    "mcu",
                    "board",
                    carry,
                    "part identity",
                    carry,
                    "give the board's MCU a part identity and derive the carry again",
                ));
                None
            }
        }
    }
}

/// The fact files of a program in the order of N14-Q263.
fn fact_list<'a>(
    l: &'a Loaded,
    identity: Option<&str>,
    carry: &str,
) -> Result<Vec<File<'a>>, Vec<Diagnostic>> {
    let mut diags = Vec::new();
    let mut archs: Vec<(&'a str, &'a [u8], String)> = Vec::new();
    let mut parts: Vec<PartFile<'a>> = Vec::new();
    let mut blocks: Vec<(String, &'a str, &'a [u8])> = Vec::new();
    for (dir, pkg) in &l.packages {
        if !pkg.products.iter().any(|p| p == "quartzite") {
            continue;
        }
        let prefix = format!("{dir}/");
        for (path, bytes) in l.files.range(prefix.clone()..) {
            if !path.starts_with(&prefix) {
                break;
            }
            match kind_of(bytes) {
                Some(Kind::Arch(a)) => archs.push((path, bytes, a)),
                Some(Kind::Part(ids)) => parts.push((path, bytes, ids)),
                Some(Kind::Block(b)) => {
                    if let Some((_, first, _)) = blocks.iter().find(|(n, _, _)| *n == b) {
                        diags.push(duplicated(&format!("block `{b}`"), first, path));
                    } else {
                        blocks.push((b, path, bytes));
                    }
                }
                None => {}
            }
        }
    }
    let arch = match archs.as_slice() {
        [one] => Some(one.clone()),
        [] => {
            diags.push(absent(
                "architecture",
                "package",
                "[dependencies]",
                "architecture file",
                "lithos.toml",
                "add the architecture package to `[dependencies]`",
            ));
            None
        }
        [first, second, ..] => {
            diags.push(duplicated("an architecture", first.0, second.0));
            None
        }
    };
    let facet = pick_facet(&parts, identity, carry, &mut diags);
    if !diags.is_empty() {
        return Err(diags);
    }
    let mut out: Vec<File<'a>> = Vec::new();
    let push = |out: &mut Vec<File<'a>>, path: &'a str, bytes: &'a [u8]| {
        if !out.iter().any(|f| f.path == path) {
            out.push(File { path, bytes });
        }
    };
    let layers = [
        arch.map(|(p, b, a)| (p, b, "architecture", a)),
        facet.map(|(p, b, id)| (p, b, "part", id)),
    ];
    for (path, bytes, layer, owner) in layers.into_iter().flatten() {
        push(&mut out, path, bytes);
        for (line, col, name, block) in peripheral_rows(bytes) {
            match blocks.iter().find(|(n, _, _)| *n == block) {
                Some((_, p, b)) => push(&mut out, p, b),
                None => diags.push(
                    absent(
                        &name,
                        layer,
                        &owner,
                        &format!("block file `{block}`"),
                        path,
                        "add that block file to the package",
                    )
                    .span(span_at(path, line, col, "peripheral".len())),
                ),
            }
        }
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

/// The one member whose `products` holds `quartzite`, its sources, its carry and its ordered
/// fact list.
///
/// # Errors
/// [`LoadFailure::User`]: `M00104 word_unknown` for an undeclared variant, `R26003
/// subject_unresolved` for a missing carry (N14-L418), `Q07003 fact_duplicated_across_layers` and
/// `Q07009 hardware_absent` for the fact list (N14-Q263); [`LoadFailure::Unsupported`] for two
/// programs.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/workspace.rs::the_blinky_selection_is_the_input_of_e2e_blinky
// frob:tests crates/quartzite/qz/tests/workspace.rs::an_undeclared_variant_is_m00104
// frob:tests crates/quartzite/qz/tests/workspace.rs::a_missing_board_carry_is_refused_as_h1_decides
pub fn select_program<'a>(
    l: &'a Loaded,
    variant: Option<&str>,
) -> Result<Selected<'a>, LoadFailure> {
    let programs: Vec<&(String, magnetite::Package)> = l
        .members
        .iter()
        .filter(|(_, p)| p.products.iter().any(|x| x == "quartzite"))
        .collect();
    let (dir, pkg) = match programs.as_slice() {
        [one] => *one,
        [] => {
            return Err(LoadFailure::Unsupported(
                "a workspace with no quartzite member".into(),
            ));
        }
        _ => {
            return Err(LoadFailure::Unsupported(
                "a workspace with two quartzite members".into(),
            ));
        }
    };
    if let Some(v) = variant {
        return Err(LoadFailure::User(vec![
            Diagnostic::new(code("M00104")).note(format!(
                "`build` names the variant `{v}`; program `{}` declares none",
                pkg.name
            )),
        ]));
    }
    // The member `.` (empty `dir`) is every source outside the dependency packages (N14-L433).
    let under = |p: &str, d: &str| p.strip_prefix(d).is_some_and(|rest| rest.starts_with('/'));
    let sources: Vec<File<'a>> = l
        .files
        .iter()
        .filter(|(p, _)| {
            is_qz(p)
                && if dir.is_empty() {
                    !l.packages.iter().any(|(d, _)| under(p, d))
                } else {
                    under(p, dir)
                }
        })
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();

    let member_dirs: Vec<String> = l.members.iter().map(|(d, _)| d.clone()).collect();
    let mut carries: Vec<File<'a>> = Vec::new();
    // One `R26003 subject_unresolved` per missing carry, at its first `use`, the other `use`
    // lines as notes (finding E14 of ~04Y1TJR: one cause, one diagnostic).
    let mut missing: Vec<(String, Diagnostic)> = Vec::new();
    for src in &sources {
        for u in carry_uses(src.bytes) {
            let cands = carry_candidates(&u.rel, &member_dirs);
            if let Some((p, b)) = cands.iter().find_map(|c| l.files.get_key_value(c)) {
                if !carries.iter().any(|f| f.path == p.as_str()) {
                    carries.push(File { path: p, bytes: b });
                }
                continue;
            }
            let also = format!("also `use`d at {}:{}:{}", src.path, u.line, u.col);
            if let Some((_, d)) = missing.iter_mut().find(|(r, _)| *r == u.rel) {
                *d = d.clone().note(also);
                continue;
            }
            missing.push((
                u.rel.clone(),
                Diagnostic::new(code("R26003"))
                    .note(format!(
                        "`use {}`: no carry at `{}`, the committed path read, nor under `.lithos/run/`",
                        u.text, cands[0]
                    ))
                    .fixit(FixIt {
                        text: format!(
                            "restore `{}` from version control (`git checkout -- {}`); this toolchain has no verb that writes a carry",
                            cands[0], cands[0]
                        ),
                        replace: None,
                    })
                    .span(span_at(src.path, u.line, u.col, u.text.len())),
            ));
        }
    }
    let mut diags: Vec<Diagnostic> = missing.into_iter().map(|(_, d)| d).collect();
    diags.extend(path_use_diags(l, &sources));
    if !diags.is_empty() {
        return Err(LoadFailure::User(diags));
    }
    let board = carries
        .iter()
        .find(|f| f.path.ends_with(".board_netlist.lart"))
        .or(carries.first());
    let identity = board.and_then(|f| mcu_identity(f.bytes));
    let carry_path = board.map_or("board carry", |f| f.path);
    let facts = fact_list(l, identity.as_deref(), carry_path).map_err(LoadFailure::User)?;
    Ok(Selected {
        program: Symbol::new(pkg.name.as_str()),
        stem: "@default".to_owned(),
        sources,
        carries,
        facts,
    })
}

/// The nearest of `known` to `name` within two edits, for the `Nearest:` note.
fn nearest<'a>(name: &str, known: &[&'a str]) -> Option<&'a str> {
    fn dist(a: &str, b: &str) -> usize {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, ca) in a.chars().enumerate() {
            let mut prev = row[0];
            row[0] = i + 1;
            for (j, cb) in b.iter().enumerate() {
                let cur = row[j + 1];
                row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
                prev = cur;
            }
        }
        row[b.len()]
    }
    known
        .iter()
        .map(|k| (dist(name, k), *k))
        .filter(|(d, _)| *d <= 2)
        .min()
        .map(|(_, k)| k)
}

/// `R26003 subject_unresolved` for each part of a path `use` that names nothing (lithos 3.6
/// Imports): a package, module or item that does not exist, or the wildcard, which has no form.
fn unresolved_uses(src: &File<'_>, roots: &[String]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for parts in path_uses(src.bytes) {
        let root = parts[0].text.as_str();
        let module = parts
            .iter()
            .find(|p| p.depth == Some(1))
            .map(|p| p.text.as_str());
        for p in &parts {
            let (what, known): (String, Vec<&str>) = if p.text.contains('*') {
                (
                    "there is no wildcard `use`; list the names in braces".to_owned(),
                    Vec::new(),
                )
            } else if p.depth == Some(0) && !roots.iter().any(|r| r == root) {
                let known: Vec<&str> = roots.iter().map(String::as_str).collect();
                (
                    format!("no package, module or item `{root}` is in scope"),
                    known,
                )
            } else if root == "std" && p.depth == Some(1) && std_module_items(&p.text).is_none() {
                (
                    format!("`std` holds no module `{}`", p.text),
                    vec!["control", "pwm"],
                )
            } else if root == "std"
                && (p.depth.is_none() || p.depth == Some(2))
                && let Some(items) = module.and_then(std_module_items)
                && !items.contains(&p.text.as_str())
            {
                (
                    format!(
                        "`std.{}` holds no item `{}`",
                        module.unwrap_or_default(),
                        p.text
                    ),
                    items.to_vec(),
                )
            } else if root == "std" && p.depth.is_some_and(|d| d >= 3) {
                (
                    format!("`{}` is not a module or item of `std`", p.text),
                    Vec::new(),
                )
            } else {
                continue;
            };
            let mut d = Diagnostic::new(code("R26003"))
                .note(format!("`{}`: {what}", p.text))
                .span(span_at(src.path, p.line, p.col, p.text.len()));
            if let Some(n) = nearest(&p.text, &known) {
                d = d.note(format!("Nearest: `{n}`."));
            }
            out.push(d);
            if p.depth.is_some() {
                break;
            }
        }
    }
    out
}

/// The path `use` refusals of `sources`: a root is `std`, a package of the workspace or a module
/// of it.
fn path_use_diags(l: &Loaded, sources: &[File<'_>]) -> Vec<Diagnostic> {
    let mut roots: Vec<String> = vec!["std".to_owned()];
    roots.extend(
        l.members
            .iter()
            .chain(&l.packages)
            .map(|(_, p)| p.name.clone()),
    );
    for p in l.files.keys().filter(|p| is_qz(p)) {
        roots.extend(
            p.split('/')
                .map(|s| s.strip_suffix(".qz").unwrap_or(s).to_owned()),
        );
    }
    sources
        .iter()
        .flat_map(|src| unresolved_uses(src, &roots))
        .collect()
}
