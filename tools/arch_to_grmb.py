"""Generate design/model.grmb for lithos from the tables of spec 14.1, 14.2, 14.4 (lithos 14.7.6).

Usage: python -I tools/arch_to_grmb.py [OUT_FILE] [--root REPO] [--stub DIR]
OUT_FILE defaults to design/model.grmb and REPO to the repository holding this script; only crates
whose src/ exists under REPO are bound. --stub creates crates/<area>/<crate>/src/lib.rs stubs under
DIR (test only).
"""
import sys
from pathlib import Path

# (namespace, node, crate dir, layer, group, order, ships, task, ic list, doc)
N = []
def _node(ns, name, crate, layer, ships, task, ics, doc, group=None, order=0, glob=None):
    N.append(dict(ns=ns, name=name, crate=crate, layer=layer, ships=ships, task=task,
                  ics=ics, doc=doc, group=group, order=order, glob=glob))

R = "regolith"
_node(R, "num", "regolith-num", 0, "0.1", "T01", ["IC-NUM"], "Exact magnitudes p/q * pi^k, dyadic rationals, closed intervals with no ==, outward rounding, the arithmetic-mode enum.")
_node(R, "diag", "regolith-diag", 0, "0.1", "T07", ["IC-DIAG"], "The code registry, the one text printer, the JSON stream object, the edition RENUMBER table.")
_node(R, "rng", "regolith-rng", 0, "0.1", "T34", ["IC-RNG"], "Philox4x32-10 keyed (seed, run, stream_id).")
_node("lithos", "protocol", "lithos-protocol", 0, "0.1", "T16", ["IC-RECORDS", "IC-PRODUCER", "IC-COSIM"], "JSON schemas and serde types for the record stream, the producer request and response, the cosim wire frames.")
_node(R, "units", "regolith-units", 1, "0.1", "T02", ["IC-UNITS"], "Dimension vectors, the unit table, prefixes, log views, affine temperature, the kind lattice.")
_node(R, "hash", "regolith-hash", 1, "0.1", "T04", ["IC-HASH"], "SHA-256, len_prefixed, the canonical-JSON projection, the K8 hash and its test vectors.")
_node(R, "time", "regolith-time", 1, "0.1", "T31", ["IC-TIME"], "Instant, Ticks, clock kinds, ClockTree, events, windows, waveform records.")
_node(R, "uncertain", "regolith-uncertain", 2, "0.1", "T03", ["IC-BAND"], "Band<Q> affine forms over sources with identity; the one affine engine.")
_node(R, "syntax", "regolith-syntax", 2, "0.1", "T08, T09", ["IC-LEX", "IC-CST", "IC-AST", "IC-FRONTEND"], "The one lexer, lossless CST, AST lowering, keyword-table merge, fmt, the K7 semantic-hash normaliser.")
_node(R, "records", "regolith-records", 2, "0.1", "T33", ["IC-RECORDS-SCHEMA"], "Record schemas (part identity, material, medium, boundary, capability, instrument, plant_terms) and validation.")
_node(R, "store", "regolith-store", 2, "0.1", "T06", ["IC-STORE"], "Content-addressed blob store .lithos/store and gc under the K21 pin rule.")
_node(R, "proto", "regolith-proto", 2, "0.1", "T33", ["IC-PROTO"], "proto and wave records with owner-checked layers.")
_node(R, "profile", "regolith-profile", 3, "0.1", "T11", ["IC-PROFILE"], "The numeric profile v1: pinned routines and precision per member.")
_node(R, "sym", "regolith-sym", 3, "0.1", "T12", ["IC-SYM"], "Canonical expression trees, exact differentiation, rewrites, linearisation with the trusted residual bound.")
_node(R, "structured", "regolith-structured", 3, "0.1", "T31", ["IC-STRUCT"], "Unit-carrying vectors and matrices, the structure lattice, Lie groups, the frames forest.")
_node(R, "carry", "regolith-carry", 3, "0.1", "T05", ["IC-CARRY"], "The .lart file, the kinds registry, the acceptance matrix, integrity and freshness.")
_node(R, "lti", "regolith-lti", 4, "0.1", "T13", ["IC-LTI"], "Tf<S>, Tf<Z>, Ss with band entries, discretisation, stability certificates, discrete_plant.")
_node(R, "network", "regolith-network", 4, "0.1", "T14", ["IC-NET"], "Kind-typed MNA, exact net.tf, PWL regions, DC solve, trapezoidal stepping.")
_node(R, "checkers", "regolith-checkers", 4, "0.1", "T11", ["IC-CHECK"], "Krawczyk, interval solve, Riccati residual, outward Cholesky, fit recheck, certificate kinds.")
_node(R, "tir", "regolith-tir", 4, "0.1", "T10", ["IC-TIR"], "Name resolution, the typed IR over the type spine, use resolution and freshness.")
_node(R, "sched", "regolith-sched", 4, "0.1", "T32", ["IC-SCHED"], "SRP ceilings, response-time analysis, data age, the stack bound.")
_node(R, "query", "regolith-query", 4, "0.1", "T32", ["IC-QUERY"], "The total select engine, any_of, explain.")
_node(R, "scenario", "regolith-scenario", 4, "0.1", "T34", ["IC-SCENARIO"], "The shared test grammar core, test levels, the fault registry, the verdict enum.")
_node(R, "obligation", "regolith-obligation", 5, "0.1", "T15", ["IC-LEDGER"], "Claims, outcomes, the grade chain, waivers and ceilings, the ledger join, staleness, debt.")
_node(R, "lsp", "regolith-lsp", 5, "0.3", "T39", ["IC-LSP"], "Diagnostics, go-to-definition, hover, fix-its; embedded by each product binary as <prod> lsp.")
_node("lithos", "io", "lithos-io", 5, "0.1", "T17", ["IC-IO"], "The single writer of every file: derived/, .view, lithos.lock, release records, store blobs (R-c).")
_node("lithos", "magnetite", "magnetite", 5, "0.1", "T18", ["IC-MAGNETITE"], "Manifest grammar lithos.toml, package resolution; read-only resolver, never writes (IP-5, IP-11).")
Q = "quartzite"
_node(Q, "front", "quartzite-front", 6, "0.1", "T21", [], "Keyword table and impl FrontEnd, part and board profile compiler .qzp, stage 0-2 bindings.", group=Q, order=0)
_node(Q, "mid", "quartzite-mid", 6, "0.1", "T22", [], "Stages 3-6: context graph, QMIR, HAIR, LIR.", group=Q, order=1)
_node(Q, "emit", "quartzite-emit", 6, "0.1", "T23", [], "Stages 7-9: emit C, link, binary verifier, sim image, LoweringManifest@1, Register@1, RegisterSet@1.", group=Q, order=2)
_node(Q, "qz", "qz", 6, "0.1", "T21, T22, T23", [], "The qz binary: check, build, test, flash, lsp (0.3).", group=Q, order=3)
C = "cuprite"
_node(C, "front", "cuprite-front", 6, "0.1", "T20", [], "Keyword table, stage 0-2 bindings, facet parsing.", group=C, order=0)
_node(C, "board", "cuprite-board", 6, "0.1", "T20", [], "Board model, netlist, rails, power modes, ERC rows, case space, interface protocols.", group=C, order=1)
_node(C, "obligations", "cuprite-obligations", 6, "0.1", "T20", [], "Sense chains, SenseChain@1, DutyMaxAllowed@1, Obligation@1 rows, dead-time and K37 rows, the plant composer, Plant@1.", group=C, order=2)
_node(C, "interchange", "cuprite-interchange", 6, "0.1", "T45", [], "KiCad export and compare, manufacturing hand-off, views.", group=C, order=3)
_node(C, "cup", "cup", 6, "0.1", "T20, T45", [], "The cup binary: check, export.", group=C, order=4)
_node("galena", "product", None, 6, "0.2", "T26, T44", [], "The galena group: gln binary, galena-front, galena-ir, galena-emit (not detailed before 0.2).", group="galena", glob="crates/galena/**")
_node("hematite", "product", None, 6, "0.2", "T27", [], "The hematite group: hem binary and hematite-* crates (hematite 18; not detailed before 0.2).", group="hematite", glob="crates/hematite/**")
_node("fluorite", "product", None, 6, "0.2", "T28", [], "The fluorite group: flu binary and fluorite-* crates (fluorite 11.1; not detailed before 0.2).", group="fluorite", glob="crates/fluorite/**")
_node("sim", "sim", "lithos-sim", 6, "0.1", "T24", [], "Event kernel, cosim master, shrinker, host backend, TestResult@2, Trace@1.")
_node("sim", "verilator", "lithos-sim-verilator", 6, "0.1", "T25", [], "Verilator process adapter.")
_node("sim", "renode", "lithos-sim-renode", 6, "0.2", "T25", [], "Renode process adapter.")
_node("feldspar", "stats", "feldspar-stats", 6, "0.1", "T29", [], "Producer pack feldspar.stats.fit (Fit@1).")
_node("feldspar", "net", "feldspar-net", 6, "0.1", "T29, T36", [], "Producer pack feldspar.network.dc_op, ac_result, op_point, sim.transient.")
LATER = ["cad", "mech", "fea", "tol", "alloc", "media", "trace", "lti", "linalg", "sym", "cfd"]
_node("feldspar", "later", None, 6, "0.2", "T35, T36, T38", [], "Producer packs after 0.1: feldspar-" + ", feldspar-".join(LATER) + " (14.1.5).", group="feldspar_later",
     glob="crates/feldspar/feldspar-{" + ",".join(LATER) + "}/**")
_node("lithos", "cli", "lithos-cli", 7, "0.1", "T19", [], "The lithos binary: core and evidence verbs, the workspace join, release record, key management.")
_node("lithos", "conformance", "lithos-conformance", 7, "0.1", "T30", [], "The case runner: runs lithos check per case workspace against expect.toml.")

AREA = {"regolith": "regolith", "lithos": "lithos", "quartzite": "quartzite", "cuprite": "cuprite",
        "sim": "sim", "feldspar": "feldspar"}
BY = {}
for n in N:
    n["ref"] = n["ns"] + "." + n["name"]
    if n["glob"] is None:
        n["dir"] = "crates/%s/%s" % (AREA[n["ns"]], n["crate"])
        n["glob"] = n["dir"] + "/**"
        n["src"] = n["dir"] + "/src/**"
    else:
        n["src"] = n["glob"]
    BY[n["ref"]] = n

def _k(short):
    for pre in ("regolith.", "lithos.", "sim.", "feldspar."):
        if pre + short in BY:
            return pre + short
    raise KeyError(short)

# 14.2.2 edges: dependent <- dependencies
DEPS = {
    "units": ["num"], "hash": ["num"], "time": ["num"],
    "uncertain": ["num", "units"], "syntax": ["units", "diag"], "records": ["units", "diag"],
    "store": ["hash"], "proto": ["units", "time"], "profile": ["num", "uncertain"],
    "sym": ["num", "units", "uncertain"], "structured": ["num", "units", "uncertain"],
    "carry": ["hash", "store", "diag"], "lti": ["sym", "profile", "structured", "uncertain"],
    "network": ["profile", "uncertain", "units"], "checkers": ["profile", "uncertain", "carry"],
    "tir": ["syntax", "units", "uncertain", "carry", "records", "structured"],
    "sched": ["time", "uncertain"], "query": ["records", "units"],
    "scenario": ["time", "rng", "uncertain", "syntax"],
    "obligation": ["carry", "uncertain", "diag", "syntax", "tir", "checkers"],
    "lsp": ["syntax", "tir", "diag"], "io": ["carry", "store", "hash"], "magnetite": ["hash", "diag"],
    "cli": ["obligation", "magnetite", "io", "protocol", "diag", "carry", "store"],
    "conformance": ["protocol", "diag"],
}
SIM_DEPS = ["scenario", "rng", "uncertain", "time", "lti", "network", "carry", "protocol"]
FELD_DEPS = ["num", "units", "uncertain", "profile", "protocol"]
# Product inbound sets from the 14.4.1 consumer column ("products", "every product", named products).
COMMON = ["units", "uncertain", "carry", "diag", "syntax", "tir", "profile", "checkers", "obligation",
          "records", "proto", "scenario", "rng", "protocol", "magnetite", "io", "lsp"]
PROD_EXTRA = {
    "quartzite": ["sym", "lti", "network", "time", "structured", "sched", "query"],
    "cuprite": ["sym", "lti", "network", "sched", "query"],
    "galena": ["lti"],
    "hematite": ["sym", "time", "structured"],
    "fluorite": ["sym", "network"],
}
# Where an inbound kernel edge lands inside a detailed 0.1 group: the entry crate, except
# the writer (the build or export crate, 14.2.3 R-c) and lsp (the binary embeds it, IP-9).
ENTRY = {"quartzite": "quartzite.front", "cuprite": "cuprite.front"}
LAND = {"quartzite": {"io": "quartzite.emit", "lsp": "quartzite.qz"},
        "cuprite": {"io": "cuprite.interchange", "lsp": "cuprite.cup"}}
INTRA = [("quartzite.front", "quartzite.mid"), ("quartzite.mid", "quartzite.emit"),
         ("quartzite.front", "quartzite.qz"), ("quartzite.mid", "quartzite.qz"), ("quartzite.emit", "quartzite.qz"),
         ("cuprite.front", "cuprite.board"), ("cuprite.board", "cuprite.obligations"),
         ("cuprite.board", "cuprite.interchange"), ("cuprite.obligations", "cuprite.interchange"),
         ("cuprite.front", "cuprite.cup"), ("cuprite.board", "cuprite.cup"),
         ("cuprite.obligations", "cuprite.cup"), ("cuprite.interchange", "cuprite.cup")]

def _contract_for(src, dst):
    s = BY[src]["name"] if BY[src]["ns"] in ("regolith", "lithos") else None
    d = BY[dst]
    if s == "syntax":
        return "ic_frontend" if d["layer"] == 6 else "ic_ast"
    if s == "protocol":
        if dst.startswith("feldspar.") or dst.startswith("sim."):
            return None  # IC-PRODUCER / IC-COSIM: no type in lithos-protocol yet
        return "ic_records"
    ics = BY[src]["ics"]
    return ics[0].lower().replace("-", "_") if ics else None

E = []  # (src, dst, why)
for dep_of, deps in DEPS.items():
    for d in deps:
        E.append((_k(d), _k(dep_of), "14.2.2"))
for s in ("sim.sim", "sim.verilator", "sim.renode"):
    for d in SIM_DEPS:
        E.append((_k(d), s, "14.2.2"))
for s in ("feldspar.stats", "feldspar.net", "feldspar.later"):
    for d in FELD_DEPS:
        E.append((_k(d), s, "14.2.2"))
for prod, extra in PROD_EXTRA.items():
    for d in COMMON + extra:
        if prod in ENTRY:
            dst = LAND[prod].get(d, ENTRY[prod])
        else:
            dst = prod + ".product"
        E.append((_k(d), dst, "14.4.1"))
for a, b in INTRA:
    E.append((a, b, "14.1.4"))

# Bind only to crates that exist under ROOT (the scaffold of ~V69TR2Y); the rest are listed as deferred.
ARGS = sys.argv[1:]
REPO = Path(__file__).resolve().parent.parent
ROOT = REPO
if "--root" in ARGS:
    ROOT = Path(ARGS[ARGS.index("--root") + 1])
OUT = ARGS[0] if ARGS and not ARGS[0].startswith("--") else REPO / "design" / "model.grmb"
DEFERRED = []
if ROOT is not None:
    def _present(n):
        if n["crate"]:
            return (ROOT / n["dir"] / "src").is_dir()
        base = n["glob"].split("/**")[0]
        if "{" in base:
            pre = base[:base.index("{")]
            opts = base[base.index("{") + 1:base.index("}")].split(",")
            return any((ROOT / (pre + o)).is_dir() for o in opts)
        return (ROOT / base).is_dir()
    gone = [r for r in BY if not _present(BY[r])]
    for r in gone:
        DEFERRED.append(BY[r]["crate"] or r)
        del BY[r]
    N[:] = [n for n in N if n["ref"] in BY]
    E[:] = [e for e in E if e[0] in BY and e[1] in BY]

def _forbidden(x, y):
    X, Y = BY[x], BY[y]
    if x == y:
        return False
    if X["layer"] != Y["layer"]:
        return X["layer"] > Y["layer"]
    if X["group"] is None or X["group"] != Y["group"]:
        return True
    return X["order"] >= Y["order"]

for a, b, _ in E:
    assert not _forbidden(a, b), (a, b)
assert len(set((a, b) for a, b, _ in E)) == len(E), "duplicate edge"

succ = {r: set() for r in BY}
for a, b, _ in E:
    succ[a].add(b)
def _reach(a):
    seen, st = {a}, [a]
    while st:
        for m in succ[st.pop()]:
            if m not in seen:
                seen.add(m); st.append(m)
    return seen
REACH = {r: _reach(r) for r in BY}

# Minimal claim cover: a forbidden edge X -> Y is witnessed by `noflow A -> Y` whenever A reaches X
# legitimately and (A, Y) is forbidden. For each Y the minimal elements of F(Y) are needed and enough.
CLAIMS = []
for y in BY:
    F = [a for a in BY if _forbidden(a, y)]
    for a in F:
        if not any(b != a and a in REACH[b] for b in F):
            CLAIMS.append((a, y))
# Soundness of the cover: every forbidden pair is reached from some claimed source.
for y in BY:
    srcs = [a for a, yy in CLAIMS if yy == y]
    for x in BY:
        if _forbidden(x, y):
            assert any(x in REACH[a] for a in srcs), (x, y)
    for a in srcs:
        assert y not in REACH[a]

def _q(s):
    return '"' + s + '"'

out = []
w = out.append
w('grimble = "2";')
w("module lithos;")
w("")
w('use "caps/*.grmb";')
w('use "requirements.grmb";')
w('use "usecases/*.grmb";')
w("")
w("// The lithos code model (ticket ~T5KXVE3): components, crates, interfaces and layers of")
w("// docs/spec/lithos/14_implementation_plan 14.1 (crates), 14.2 (layers, edges) and 14.4 (IC blocks).")
w("// One node per crate of toolchain 0.1 and of the 0.2/0.3 crates whose edges 14.2.2 fixes; galena,")
w("// hematite, fluorite and the later feldspar packs are one node per group until their tier.")
w("// Flow direction is data direction, as in the frob model: a flow runs from a dependency to the crate")
w("// that uses it (producer = the library, consumer = its caller). Every flow below is an edge of 14.2.2,")
w("// a product edge from the 14.4.1 consumer column, or a product-internal edge in 14.1.4 build order.")
w("// Layers: `attr layer` per node (14.2.1). grimble has no layer construct, so R-a (strictly lower")
w("// layers), R-b (no product-to-product edge), R-d (regolith never depends on a product, lithos-io or")
w("// magnetite), R-e (sim and feldspar never link a compiler or the CLI) and IP-11 are enforced by the")
w("// generated `layer_<a>__<y>` claims: `noflow A -> Y` for every crate Y and every minimal A among the")
w("// crates that may not feed Y (a higher layer, the same layer outside Y's product group, or a later")
w("// crate of Y's group), so a flow that breaks a layer rule closes a path some claim forbids and")
w("// CLAIM001 names it. Generated by tools/arch_to_grmb.py (~T5KXVE3); regenerate when a crate or")
w("// an edge changes. SYS013 makes every cross-crate code edge need one of these")
w("// flows, and CYCLE001 judges cycles in the code. R-c (one writer) is default-deny: no node is granted")
w("// fs.write yet; lithos-io gets the one grant when T17 lands its writer.")
w("// Contracts deferred until lithos-protocol holds their types: IC-PRODUCER, IC-COSIM.")
w("// Capability grants live in caps/*.grmb.")
if DEFERRED:
    w("// Deferred until their directory exists (rerun the generator; edges and claims follow): " + ", ".join(sorted(DEFERRED)) + ".")
w("// Vocabulary (14.7.6 item 4): lithos carry/record -> grimble flow, IC block -> grimble contract.")
w("")
for ns in ["regolith", "lithos", "quartzite", "cuprite", "galena", "hematite", "fluorite", "sim", "feldspar"]:
    w("namespace %s {" % ns)
    for n in [n for n in N if n["ns"] == ns]:
        w("  /// %s%s" % (n["crate"] + ": " if n["crate"] else "", n["doc"]))
        w("  node %s : trusted {" % n["name"])
        w("    kind component;")
        w("    clearance Internal;")
        w("    owns %s;" % _q(n["glob"]))
        w("    attr layer = %d;" % n["layer"])
        w("    attr ships = %s;" % _q(n["ships"]))
        w("    attr task = %s;" % _q(n["task"]))
        if n["ics"]:
            w("    attr ic = [%s];" % ", ".join(_q(i) for i in n["ics"]))
        w("  }")
    w("}")
    w("")

w("/// Everything that is not a crate: root metadata, docs and the spec, design models, the conformance")
w("/// corpus, changelog, mailbox and agent settings (and tools/, examples/, packages/, .github/ once they")
w("/// exist). Crate nodes are more specific, so they win their own paths (grmb 6.5).")
w("node repo_support : trusted {")
w("  kind component;")
w("  clearance Internal;")
w('  owns "*";')
w('  owns ".*";')
w('  owns "{.github,COMMS,board_study,changelog.d,conformance,design,docs,examples,packages,spec,test-only,tools}/**";')
w("}")
w("")

# Shapes: one identity each (SYS003), relative to the crate src/; an IC with code names one item;
# an IC with no type in code yet is deferred, with no contract entity until the owning task lands it.
SHAPE = {
    "IC-DIAG": "lib.rs::Code",
    "IC-RECORDS": "lib.rs::Diagnostic",
    "IC-HASH": "k8.rs::k8_hash",
    "IC-NUM": "exact.rs::Exact",
    "IC-UNITS": "table.rs::UnitTable",
    "IC-LEX": "lexer.rs::Token",
    "IC-CST": "cst.rs::Node",
    "IC-AST": "parser.rs::Parse",
    "IC-FRONTEND": "parser.rs::parse_with",
}
DEFER_IC = {"IC-PRODUCER", "IC-COSIM"}
IC_SPEC = "docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md"
ICS = []
for n in N:
    for ic in n["ics"]:
        ICS.append((ic, n))
ICS = [(ic, n) for ic, n in ICS if ic not in DEFER_IC]
for ic, n in ICS:
    name = ic.lower().replace("-", "_")
    w("/// %s: the frozen public shape of %s (14.4.3; IC-x bumps per 14.4.2)." % (ic, n["crate"]))
    w("contract %s {" % name)
    w("  shape %s;" % _q(n["dir"] + "/src/" + SHAPE.get(ic, "lib.rs")))
    w("  attr spec = %s;" % _q(IC_SPEC))
    w("  attr owner_task = %s;" % _q(n["task"]))
    w("}")
    w("")

for a, b, why in sorted(E):
    fa, fb = BY[a], BY[b]
    nm = (a + "_to_" + b).replace(".", "_")
    c = _contract_for(a, b)
    w("/// %s -> %s (%s)." % (fa["crate"] or a, fb["crate"] or b, why))
    w("flow %s : %s -> %s {" % (nm, a, b))
    w("  label Internal;")
    w("  producer %s;" % _q(fa["src"]))
    w("  consumer %s;" % _q(fb["src"]))
    if c:
        w("  contract %s;" % c)
    w("}")
    w("")

for a, y in CLAIMS:
    nm = "layer_" + (a + "__" + y).replace(".", "_")
    w("claim %s {" % nm)
    w("  noflow %s -> %s;" % (a, y))
    w("}")
w("")

Path(OUT).write_text("\n".join(out), encoding="ascii", newline="\n")
print("deferred", sorted(DEFERRED)); print("nodes", len(N), "flows", len(E), "contracts", len(ICS), "claims", len(CLAIMS))

if "--stub" in ARGS:
    root = Path(ARGS[ARGS.index("--stub") + 1])
    for n in N:
        if n["crate"]:
            p = root / n["dir"] / "src" / "lib.rs"
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text("//! stub\n", newline="\n")
    for g in ("galena/gln", "hematite/hem", "fluorite/flu"):
        p = root / "crates" / g / "src" / "lib.rs"
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text("//! stub\n", newline="\n")
    for l in LATER:
        p = root / "crates/feldspar" / ("feldspar-" + l) / "src" / "lib.rs"
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text("//! stub\n", newline="\n")
