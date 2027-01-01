# 14.7 Licensing and documentation

Status: current

Up: [14 Implementation plan](README.md) | Prev: [14.6 Release plan and versioning](14_6_release_plan_and_versioning.md) | Next: [14.8 Implementation risks and mitigations](14_8_implementation_risks_and_mitigations.md)

## 14.7.1 Licence per artifact (U-D5, decision Q815)

| Artifact | Licence | Rule |
|---|---|---|
| every crate under `crates/` (regolith, workspace crates, products, lithos-sim and adapters, feldspar packs) | MIT | `license = "MIT"` in each `Cargo.toml`; SPDX header `// SPDX-License-Identifier: MIT` in every source file (IP-12) |
| conformance cases and fixtures (`conformance/**`, including each case's `card.md`), example workspaces, `tools/` | MIT | the case test data is software; `LICENSE-DOCS` excludes `conformance/` and `tools/` by path |
| std packages (`packages/**`) | MIT-0 for the schema, the law source and lithos-authored rows (decision N14-L394) | laws compile into user firmware, so the package carries no notice condition; no third-party source in any `std` package; every imported data row carries its own `source`; the package README lists third-party data terms; no NEC, IEC or IPC table text ships (decision Q6) |
| image-bound first-party code: generated runtime, startup code, vector table, soft-float and integer helper routines, HDL templates | MIT-0 (decision N14-L394) | SPDX header `MIT-0`; `LICENSE-MIT-0` (14.7.2) |
| specification text, book text and keyword cards (every `*.md` outside `conformance/` and `tools/`; `docs/spec/` and this handoff) | CC BY 4.0 | `LICENSE-DOCS`; attribution line `Copyright (c) 2026 Logan Dapp` |
| `test-only/lithos-sim-simavr` | GPL-3.0-or-later | its own workspace, own `LICENSE` (the GNU GPL v3 text from https://www.gnu.org/licenses/gpl-3.0.txt), built only by `ci-avr`, never published, never in a release archive, never linked into MIT code (14.7.3) |
| external engines (Verilator, Yosys, nextpnr, ecppack, Renode, SymbiYosys, eqy, ngspice, iverilog, CalculiX, Code_Aster, OpenModelica) | their own | invoked as processes only; the pinned engine ids among them (lithos 10.2, Engines: Verilator, Yosys, nextpnr, ecppack, Renode, SymbiYosys, eqy) are pinned by hash in `[engines]` of `lithos.lock` (CANON K20), the parity oracles (ngspice, iverilog, OpenModelica, CalculiX; lithos 11.12) in `conformance/parity/engines.toml`, and a process a pinned engine starts (CalculiX or Code_Aster under `feldspar-fea`) is not pinned; never vendored, never linked, never shipped in a lithos archive; GPL tools among them are used by parity suites or by the user's own install only |
| libraries linked by a producer binary | on the shipped list below only | `feldspar-media` links CoolProp (MIT). OCCT (LGPL-2.1) may not be linked into or shipped with any pack, so `feldspar-cad` and `feldspar-mech` have no geometry kernel in this edition (open, below); Manifold (Apache-2.0 only) is excluded by the same rule |
| generated output (images, `LIR@1` text, HDL, runtime snippets, constraint files, any file a product writes into a user's build; a firmware build writes no C and no link script, decision N14-Q221) | no licence condition at all | lithos claims nothing over output; anything of ours copied into output is MIT-0 (below) |

No trademark policy in v0: no mark is claimed. The copyright holder line names the individual; changing it to another holder is a one-line edit of `LICENSE` and `LICENSE-DOCS` and changes no code.

**End-product rule (owner decisions N14-L345 and, tightening it, N14-L383 to N14-L385 of 2026-12-12; N14-L345 amended for image-bound code by N14-L394, and item 4 by N14-L395).**

1. **Shipped things (N14-L383).** Every library linked into, or copied into, anything shipped or generated is under a licence that is MIT-compatible and adds no obligation beyond MIT's: `MIT`, a dual licence with an MIT arm (`MIT OR <x>`, taken under MIT), `MIT-0`, `0BSD`, `Unlicense`. This is the shipped list. "Shipped" is every crate under `crates/`, every release archive and every std package.
2. **Test harnesses only.** A dependency that is Apache-2.0 only, BSD (2- or 3-clause), MPL-2.0 or LGPL is allowed only in a test harness that no shipped binary needs: a separate workspace that nothing shipped depends on, and every shipped function works without it. GPL stays as 14.7.3 isolates it.
3. **Generated code (N14-L384).** Output carries no licence condition at all. lithos claims no right over anything a product generates from a user's sources (images, `LIR@1` text, HDL, constraint files, bitstreams). Everything of ours that can land in a user image or fabric (the `std.*` law source, the generated runtime, startup code, vector table, soft-float and integer helpers, HDL templates) is licensed MIT-0, as a file in the repository and as copied into output, so the output needs no notice and no attribution (N14-L394: this overrides "everything shipped is MIT" of N14-L345 for image-bound code only; compiler and kernel crates stay MIT, since they are not in the image). There is one such licence: not `0BSD`, not MIT with an exception text. Consequence: lithos supplies nothing to user firmware or fabric that requires a notice or imposes any other condition. A C library whose licence requires notices (newlib and its like) is therefore never supplied by lithos; `qz` links one only inside a foreign object the user names in a quartzite 41.10a block (its `lib` list), which item 4a counts and reports; device elementary functions and runtime support come from first-party laws and snippets.
4. **One unavoidable exception, stated.** The Rust toolchain's own runtime: the standard library and compiler runtime that every shipped binary contains are MIT OR Apache-2.0, and their LLVM-derived parts are Apache-2.0 with the LLVM exception; they ship inside our binaries, never inside generated output. It is not a precedent for any other dependency.
4a. **No toolchain library in the image (decision N14-L395; replaces the `libgcc` exception this item carried).** Firmware links freestanding with no default libraries: no target C library, no `libgcc` or `compiler-rt` member, and lithos supplies no CMSIS header, no CMSIS-DSP and no vendor HAL. First-party integer and soft-float helpers (MIT-0) replace the toolchain's. Quartzite stage 9 maps every section and symbol of the linked image to an object this build lowered (`Obj@1`, `provenance: first_party`; on a `native` build that holds by construction) or to an object a 41.10a block names; anything else, a toolchain archive member included, fails the build (`Q94421 image_object_unprovenanced`, quartzite 27.4, decisions N14-Q219, N14-Q221). The one admitted third-party object is one the user brought in by the foreign-code path (quartzite s41, graded `assumed`): it is counted, the report line reads `image provenance: n objects, first-party; third-party: m` and, for `m > 0`, `output carries third-party terms (foreign, 41.10a)` (quartzite 27.4). Such an object (a vendor library, CMSIS-DSP, a C library in its `lib` list) is not supplied by lithos: its terms are the user's to meet, and lithos reads no licence text, so the line states a fact and clears nothing. Tables and coefficients in the image are generated by lithos tools and proved by the kernel, never copied from a third-party library (4.12). Code already in the chip (a ROM routine, a peripheral) is not shipped by a build.
5. **External tools (N14-L385).** No firmware build needs an external compiler, assembler or linker (decision N14-L399; quartzite 29.5): the path from `LIR@1` to the image is first-party, and on such a build the provenance check of item 4a holds by construction. An optional C compiler (the `cc` pin: read by the foreign-header check of quartzite 41.10a and, in the toolchain's own tests, by the test-oracle `cc` backend; no user build compiles with it), vendor compilers, Yosys, nextpnr, `ecppack`, Verilator, Renode and every other engine are installed by the user or downloaded by the user from their publisher. They run as processes, are pinned by hash in `lithos.lock`, and are never bundled in a lithos archive and never linked.
6. **Consequence for OCCT.** OCCT (LGPL-2.1) cannot be linked into or shipped with the product, dynamically or otherwise. `feldspar-cad` (STEP read) and `feldspar-mech` (mass properties) as specified depended on it; they have no geometry kernel in this edition. Until an owner decision names one (a first-party reader on the shipped list, or an external tool the user installs that answers the producer protocol as a process), hematite `body step(..)` on a STEP file has no producer, and every hematite example that reads a STEP body cannot be derived. This is open and blocks toolchain 0.2 for hematite.

CI checks: (1) `cargo deny check licenses` on the root workspace against the shipped list of item 1 (14.7.3); (2) no crate name of `test-only/` appears in the root `Cargo.lock`; (3) the SPDX scan of every release archive finds only shipped-list identifiers and the exception of item 4; (4) every dynamic library a shipped binary loads is on the shipped list, and every engine id a shipped verdict needs is an external tool of item 5: `[engines]` ids are classed `product` or `test_only`, and a `product` verdict never needs a `test_only` engine; (5) a scan of emitted output for any licence text or SPDX identifier other than `MIT-0` fails the build that produced it; (6) the image provenance map of item 4a. Checks 3 (the exception), 5 and 6 are specified here and exist in no tool yet. Prior art: ideas may come from any source; code enters only under item 1, and third-party math libraries (Clarabel, Cranelift, CMSIS-DSP among the Apache-2.0-only ones) stay test-only oracles under item 2 (decision N14-L396).

Rows that do not meet the rule yet: the root `deny.toml` still allows the wider list of the earlier rule (14.7.3 item 2) and has to be brought to item 1; the GPL harness is the product-visible engine id `simavr`, which item 2 admits only while it stays `test_only`. Open for the owner: whether `ISC`, `Zlib` and `Unicode-3.0` are on the shipped list (the owner's list does not name them; build-time dependencies commonly carry them); and the geometry kernel of item 6. Verilator is settled by item 5: it is an external tool the user installs.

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

`LICENSE-MIT-0` (repository root; decision N14-L394): the MIT No Attribution text, SPDX identifier `MIT-0`, with the same copyright line. Its text is copied from the publisher ([B] https://spdx.org/licenses/MIT-0.html) when the file is created and is not reproduced here; that it carries no notice condition was not checked against the published text in this edition and is checked then.

`LICENSE-DOCS` (repository root and handoff root), verbatim:

```text
The specification text, book text and keyword cards in this directory tree (every *.md file outside conformance/ and tools/) are licensed under the Creative Commons Attribution 4.0 International License (CC BY 4.0), https://creativecommons.org/licenses/by/4.0/legalcode.
Copyright (c) 2026 Logan Dapp.
Software, including conformance fixtures and test harness code, is licensed under the MIT License in LICENSE; the simavr-derived test harness is a separate artifact under the GNU GPL and is never linked into MIT code.
```

The `## Licence` section of the top-level README, verbatim:

```text
Specification and book text, and the keyword cards: CC BY 4.0 (LICENSE-DOCS). Software, conformance fixtures, tools: MIT (LICENSE). std packages and code that lands in a user image: MIT-0 (LICENSE-MIT-0). simavr-derived test harness: GPL, separate artifact, never linked into MIT code.
```

## 14.7.3 GPL isolation mechanics

(U-D28.) Each mechanism is a CI check, not a convention:

1. `test-only/lithos-sim-simavr` has its own `Cargo.toml` and `Cargo.lock`; the root `Cargo.toml` lists `exclude = ["test-only"]` and no member path under it.
2. `deny.toml` on the root workspace allows only the shipped list of 14.7.1 item 1 (`MIT`, `MIT OR <x>`, `MIT-0`, `0BSD`, `Unlicense`; owner decision N14-L383); any other licence in the dependency graph fails gate 1. Apache-2.0 only, BSD-2-Clause, BSD-3-Clause, MPL-2.0 and LGPL appear only in the `test-only/` workspaces. The file in the repository still carries the earlier, wider list (MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode, MPL-2.0) and is to be narrowed; `ISC`, `Zlib` and `Unicode-3.0` wait on the open question of 14.7.1.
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
