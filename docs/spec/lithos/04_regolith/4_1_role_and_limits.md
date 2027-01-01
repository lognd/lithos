Up: [4. regolith](README.md) | Prev: [4. regolith](README.md) | Next: [4.2 Number model](4_2_number_model.md)

# 4.1 Role and limits

Status: current

| regolith owns | regolith never |
|---|---|
| number model, literal grammar, lexer, unit table (`regolith::units`, CANON K22) | holds a domain data row (a material, a medium, a part facet) |
| dimension and kind lattice, type spine checks | ships a front end, a `main`, or a file extension other than the carry format `.lart` |
| affine engine (`uncertain`), `time`, `structured`, `lti`, `network<kind>`, `sched`, `sym` | runs a producer, a solver without a pinned profile entry, or a search without a total tie-break |
| obligation spine and ledger functions (the join `lithos check` runs, CANON K3, K32, K33, K36) | contains a default number (no default ambient, derating, region cap, seed or fuel) |
| carry format, the four hash names and `canonical_body` (CANON K8), kind registry, store (K21), checker library | emits anything: products emit carries, regolith only defines them; every file is written by the `lithos-io` crate ([10. Tools](../10_tools/README.md)) |
| numeric profile and its CI gate, RNG specification | grows a feature for one product that no second product could call |
| record schemas (material, medium, boundary, part-identity header, capability row), scenario core grammar | depends on a product crate, on `lithos-io` or on any process |
| the query engine (`select`, `any_of`), the `life` axis and `drift`, the `proto` and `wave` records | |
| the diagnostic registry, its printer and the JSON object | |
| the `std.control` specification (4.12, CANON K28) | |

"Never ships a front end" means regolith has no `main`, no product grammar and no file extension of its own: the shared pipeline crates of 4.10 (`regolith-syntax`, `regolith-tir`, the claim IR in `regolith-obligation`) are libraries, and each product binary links them and is the front end for its one extension ([13. Compiler](../13_compiler/README.md)).

A product extends regolith in exactly three ways, all registered at kernel build time through `impl FrontEnd` (4.10, `regolith-syntax`):

1. **Kind and unit tables.** Rows of a `units.toml` fragment, one file per product at `crates/regolith/regolith-units/data/fragments/<letter>.toml` (owned by the product, kept in the kernel crate so its `build.rs` reads no product crate; decision N14-L216), merged into the one table; products add rows, never rules.
2. **Its own front end.** It registers its keywords and item grammars with the shared `syntax` module, each keyword with its word class: an R item head, or a C clause word with its introducer. The 14 G words and the five expression words `orelse`, `catch`, `try`, `else`, `within` are the kernel's reserved words (4.11, `R10102 reserved_word_as_name`); a product keyword that collides with a G word or with another product's item head is a kernel build failure. It also registers its check-kind rows, its relation restrictions (CANON K34), its registry TOML (4.11) and its producer and checker signatures.
3. **Solver packs.** Producers (out-of-process binaries under the producer protocol of 4.7) and checkers (kernel functions that re-prove a producer's result on every build, 4.9).

Anything else is a kernel change.

A registered diagnostic code (4.11) is itself an obligation: a closed-form check proves it at compile time, and its result is a row in the same ledger as a `require`.

**What regolith never does, as implementer tests.** Each line is a CI lint or a review rule of the kernel repository ([implementation plan](../14_implementation_plan/README.md)):

- no `fn main` in any `regolith-*` crate;
- no file extension constant other than `.lart`;
- no numeric literal in kernel code that is a physical default (the unit table is meaning, not a datum; std data lives in packages, 4.9 Record schemas);
- no `std::process::Command` and no network call in any `regolith-*` crate;
- no dependency from a `regolith-*` crate on a product crate, `lithos-io`, `lithos-cli`, `lithos-sim` or a `feldspar-*` crate (the layer lint of 4.10);
- a pull request that adds a public kernel function names two calling products, or it is a product change.
