# 14.7 Licensing and documentation

Up: [14 Implementation plan](README.md) | Prev: [14.6 Release plan and versioning](14_6_release_plan_and_versioning.md) | Next: [14.8 Implementation risks and mitigations](14_8_implementation_risks_and_mitigations.md)

## 14.7.1 Licence per artifact (U-D5, decision Q815)

| Artifact | Licence | Rule |
|---|---|---|
| every crate under `crates/` (regolith, workspace crates, products, lithos-sim and adapters, feldspar packs) | MIT | `license = "MIT"` in each `Cargo.toml`; SPDX header `// SPDX-License-Identifier: MIT` in every source file (IP-12) |
| conformance cases and fixtures (`conformance/**`, including each case's `card.md`), example workspaces, `tools/` | MIT | the case test data is software; `LICENSE-DOCS` excludes `conformance/` and `tools/` by path |
| std data packages (`packages/**`) | MIT for the schema and lithos-authored rows | every imported row carries its own `source`; the package README lists third-party data terms; no NEC, IEC or IPC table text ships (decision Q6) |
| specification text, book text and keyword cards (every `*.md` outside `conformance/` and `tools/`; `docs/spec/` and this handoff) | CC BY 4.0 | `LICENSE-DOCS`; attribution line `Copyright (c) 2026 Logan Dapp` |
| `test-only/lithos-sim-simavr` | GPL-3.0-or-later | its own workspace, own `LICENSE` (the GNU GPL v3 text from https://www.gnu.org/licenses/gpl-3.0.txt), built only by `ci-avr`, never published, never in a release archive, never linked into MIT code (14.7.3) |
| external engines (Verilator, Yosys, nextpnr, ecppack, Renode, SymbiYosys, eqy, ngspice, iverilog, CalculiX, Code_Aster, OpenModelica) | their own | invoked as processes only; the pinned engine ids among them (lithos 10.2, Engines: Verilator, Yosys, nextpnr, ecppack, Renode, SymbiYosys, eqy) are pinned by hash in `[engines]` of `lithos.lock` (CANON K20), the parity oracles (ngspice, iverilog, OpenModelica, CalculiX; lithos 11.12) in `conformance/parity/engines.toml`, and a process a pinned engine starts (CalculiX or Code_Aster under `feldspar-fea`) is not pinned; never vendored, never linked, never shipped in a lithos archive; GPL tools among them are used by parity suites or by the user's own install only |
| libraries linked by a producer binary | as stated | `feldspar-cad` and `feldspar-mech` dynamically link OCCT (LGPL-2.1); `feldspar-media` links CoolProp (MIT); no compiler, kernel crate or CLI links either |

No trademark policy in v0: no mark is claimed. The copyright holder line names the individual; changing it to another holder is a one-line edit of `LICENSE` and `LICENSE-DOCS` and changes no code.

**End-product rule (owner decision N14-L345).** Everything shipped is MIT. No shipped artifact (a crate under `crates/`, a release archive, a std package) depends on, links, bundles or needs at run time a dependency under a less permissive licence; such a dependency is used for testing only, in a separate workspace that nothing shipped depends on, and every shipped function works without it. CI checks: (1) `cargo deny check licenses` on the root workspace against the allow-list of 14.7.3; (2) no crate name of `test-only/` appears in the root `Cargo.lock`; (3) the SPDX scan of every release archive finds only allow-listed identifiers; (4) every dynamic library a shipped binary loads and every engine id a shipped verdict needs is allow-listed: `[engines]` ids are classed `product` or `test_only`, and a `product` verdict never needs a `test_only` engine. Rows of the table above that do not meet the rule yet, left open for the owner: `feldspar-cad` and `feldspar-mech` dynamically link OCCT (LGPL-2.1); Verilator (LGPL-3.0 or Artistic-2.0) is the only executing engine of galena `sim` and `twin(impl)` until toolchain 0.3; the GPL harness is the product-visible engine id `simavr`.

## 14.7.2 Final licence texts

`LICENSE` (repository root and handoff root), verbatim:

```text
MIT License

Copyright (c) 2026 Logan Dapp

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Source of the text: [B] https://opensource.org/license/mit (the MIT License as published by the Open Source Initiative).

`LICENSE-DOCS` (repository root and handoff root), verbatim:

```text
The specification text, book text and keyword cards in this directory tree (every *.md file outside conformance/ and tools/) are licensed under the Creative Commons Attribution 4.0 International License (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/legalcode.
Copyright (c) 2026 Logan Dapp.
Software, including conformance fixtures and test harness code, is licensed under the MIT License in LICENSE; the simavr-derived test harness is a separate artifact under the GNU GPL and is never linked into MIT code.
```

The `## Licence` section of the top-level README, verbatim:

```text
Specification and book text, and the keyword cards: CC BY 4.0 (LICENSE-DOCS). Software, conformance fixtures, tools: MIT (LICENSE). simavr-derived test harness: GPL, separate artifact, never linked into MIT code.
```

## 14.7.3 GPL isolation mechanics

(U-D28.) Each mechanism is a CI check, not a convention:

1. `test-only/lithos-sim-simavr` has its own `Cargo.toml` and `Cargo.lock`; the root `Cargo.toml` lists `exclude = ["test-only"]` and no member path under it.
2. `deny.toml` on the root workspace allows only MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode licences and MPL-2.0 (file-level copyleft, used unmodified only); any other licence in the dependency graph fails gate 1.
3. Gate 1 greps the root `Cargo.lock` for the adapter's crate name and fails on a match.
4. The adapter speaks only the IC-COSIM wire (length-prefixed JSON frames over stdio) to `lithos-sim`; it shares no Rust crate with the root workspace except by source copy of the frame schema, which is MIT and may be copied into a GPL work.
5. Only the `ci-avr` job builds it; the release job's archive list is generated from the root workspace and cannot name it; a release-archive scan for the SPDX identifier `GPL` fails the release.
6. The adapter is never published to a crate registry (`publish = false`).

## 14.7.4 Documentation set (U-D41)

| Document | Audience | Source of truth | Generated |
|---|---|---|---|
| top-level README: what lithos is, the product table, status, licences | everyone | `handoff/README.md` | no |
| orientation and chapters of the umbrella | implementers, advanced users | [handoff/lithos/](../00_README.md) (chapters 1-4, 10, 11, 13, 14) and [CANON](../registry/CANON.md) | no |
| product references | implementers, users | `handoff/{quartzite,galena,cuprite,hematite,fluorite}/` | no |
| cards (bug-class cards in the six-part form, three-line cards) | users asking "how do I use this", conformance authors | `handoff/<product>/cards/CARDS.md`, installed with the toolchain so `lithos explain` prints them (U-D62) | stamped by `tools/cards.py` |
| glossary: every keyword and shared word, the four hashes, retired spellings (old -> new) | everyone | [GLOSSARY.md](../../GLOSSARY.md) | keyword list checked against the registered keyword tables |
| decision register | reviewers, implementers | [DECISIONS.md](../../DECISIONS.md) | no |
| error-code index: code, slug, template, fix-it, owner, emitter, stage, card, case, since, renumbered-from | users hitting an error | [CODES.md](../../CODES.md), regenerated in the repo by `tools/codes_index.py` from the registry TOML and the conformance tree | yes |
| interface contracts | implementers | [14.4](14_4_interface_contracts.md) | no |
| design models (`design/*.grmb`) | implementers | authored; crate nodes and edges checked against the 14.2.2 fence (14.7.6) | no |
| conformance README: case format, parity suites, how to add a code | contributors | `conformance/README.md` (content: [14.1.7](14_1_repo_and_crates.md#1417-conformance-tree-ip-4) and [11 Testing](../11_testing/README.md)) | no |

`docs/spec/` is the one normative copy; the shipped handoff is kept unchanged under `archive/` (decision N14-L215).

## 14.7.5 Documentation rules (U-D42), lint-enforced

- No bare code: `tools/codes_lint.py` fails on any match of `\b[RQGCHFTMPA]\d{5}\b` not followed by a space and its registered slug, in every `.md` under `docs/spec/`, `conformance/` and `examples/`, and in every diagnostic template. Two machine fields are exempt because their slug sits in the adjacent field: the `code = ".."` field of an `expect.toml` (its `slug = ` field is the next line) and the `refused(..)` value of a release record's `verdict` field (the stream that wrote it carries the slug). The printer cannot emit a bare code by construction (IC-DIAG).
- No pointer outside the tree for a normative fact: external citations appear only as evidence lines with a URL or a commit.
- Tier words only (`v0`, `v0.5`, `v1`, a toolchain number); no unresolved marker of any kind.
- The glossary is the only place a retired spelling appears, as `old -> new`; `lithos fmt` rewrites retired spellings in sources.
- ASCII only, `--` for an aside, snake_case identifiers, CamelCase kind schema names.

## 14.7.6 frob and grimble

(U-D39, U-D40, N14-L311.) The lithos system design is held in authored grimble models, with the crate graph of 14.2.2 as the one source of crate nodes and edges.

1. The design models are authored grimble files under `design/` (use cases, requirements, V-model, code model; decision N14-L311). Nodes of the code model are crates and binaries (14.1); flows are carries and records between them (the IC wire contracts and the CANON K4 edge table); contracts are the IC blocks (14.4); claims are the CI gates (14.6.5) and the eight slice outputs (14.5). The crate nodes and their edges have one source, the `crate-graph` fence of [14.2.2](14_2_dependency_dag_and_layers.md#1422-direct-dependencies-the-edges), which is the only input of `tools/layer_lint.py`; `tools/layer_lint.py --model` refuses a code model whose crate nodes or edges differ from the fence, so a model is never a second source of edges.
2. There is no `design/lithos.arch.md` and no generated mirror. `tools/arch_to_grmb.py` was a one-time bootstrap of the code model and is not a gate. No lithos binary or verb builds, links or runs grimble; the repository gates run `grimble check` against the pinned frob release.
3. Working rule: a change to a crate's public interface changes its IC block first (markdown), then the code; a ticket implementing a node or contract cites `arch:<name>`; the V-model pairing (requirement, design, test) is the triple (CANON K-rule or spec section, IC block, conformance case), printed for every IC block by `tools/trace_lint.py`.
4. Vocabulary guard: lithos and grimble share the words `claim`, `contract`, `flow`, `scenario`, `fidelity`, `rung`, `evidence` with different senses. A model maps lithos carry to grimble flow, IC block to grimble contract, CI gate or slice output to grimble claim, and says so in its header.
5. Out of scope: any dependency of a lithos verb on frob or grimble, and any lithos keyword taken from grimble. The lithos `contract` grade, `todo` bodies and `unproved` reasons already cover the same ground. (The repository itself works in frob tickets and checks its models with grimble; that is tooling of this repository, not of the product.)
