Up: [13. Compiler architecture](README.md) | Prev: [13.11 Diagnostics: format and where codes come from](13_11_diagnostics.md) | Next: [14. Implementation plan](../14_implementation_plan/README.md)

# 13.12 Decisions applied

Status: current

The compiler architecture has no undecided item. The decisions this chapter applies are listed below with their register ids ([DECISIONS](../../DECISIONS.md)); the CANON rows they rest on are cited where they apply.

| id | decision | rationale |
|---|---|---|
| Q24, U-D13 | compiler caches are in-memory only in v0; an on-disk cache is a later-tier item, admitted only output-invisible and keyed on all eight inputs (13.10) | a cache that can change an output byte breaks the bit-identity gate; memory caches cover watch and editor sessions |
| Q25, U-D15 | no language server in v0; v0.5 ships `regolith-lsp`, embedded by each product binary as `<prod> lsp` (13.11) | `fmt` plus JSON diagnostics with fix-its cover editors in v0; a server needs the caching rules right first |
| Q26 | no product publishes a domain IR excerpt as a carry kind; view records cover display (13.6) | a domain IR carry would be a second, unchecked interface between products |
| Q51 | `module` is not a G word in quartzite (a source file is an implicit module); in galena and cuprite it is an R item head (13.11) | quartzite has no `module` item |
| Q153 | a construct outside the compiler's tier is refused at stage 1 with the product's tier code, never ignored (13.4) | one visible refusal per construct |
| Q160 | a clean run prints the summary record with zero counts (13.11, The format) | a silent run is indistinguishable from a crash |
| Q286 | a value in the wrong dimension is the type spine's ordinary refusal: `R25301 kind_mismatch` (13.5) | every kind fixes its dimension, so a dimension mismatch is a missing kind-table row; one error mode, one code (CANON K30 rule 8) |
| Q420 | `R00810 signature_invalid` covers every signed section (13.3) | one signature rule |
| U-D3 | no product crate depends on another; `lithos-io` is the one writer crate, linked by `lithos` and by every product binary (13.1, 13.8) | makes "compilers write nothing" implementable without a daemon and keeps products independently buildable |
| U-D8, U-D46 | one semantic normaliser, `regolith_syntax::semantic_hash`, versioned in the numeric profile header; identifiers fully qualified before hashing (13.4) | one hash function for `body_hash`, `term_hash`, `expr_hash` and `bounds.when` across products |
| U-D9 | equations-of-motion derivation and linearisation in `regolith-sym` are total and run inline in the owning compiler; heuristic symbolic search is a producer (13.6) | the inline/producer rule of lithos 4.7 holds |
| U-D12 | the compiler-to-CLI protocol is a subprocess with `--format records` emitting NDJSON with `"v": 1`, one schema, one printer (13.8) | the process boundary is the parallelism boundary; every product is testable by diffing a record stream |
| U-D14 | the diagnostic text and JSON formats of 13.11; severity `off`, `report`, `error`; machine-applicable fix-its | one printer for every code |
| U-D16 | a product registers through `impl FrontEnd` at kernel build time; a keyword collision is a build failure (13.1) | registration errors surface before any user program runs |
| U-D18 | the join lives in `lithos check` as `regolith_obligation::join`, the same function the compilers link (13.8) | no second implementation of a join |
| U-D22 | exit classes 0 to 5, ordered `5 > 4 > 3 > 2 > 1 > 0` (13.8) | a design refusal never hides a tamper signal |
| U-D23 | a producer reads only its request JSON, in a cleared environment, and returns records (13.8) | producer output is a function of its request |
| U-D47 | a `Proof@1` request records `unit_source_hash`, `facet_set_hash` and `lock_hash` as named fields (13.6, 13.10) | a stale proof names the input that moved |
| U-D51 | the gated host is x86_64-linux and the determinism test runs there (13.10); aarch64-macos is supported, not a gate (decision N14-M237, which amends U-D51's two gated hosts) | bit identity is claimed only where it is tested |
| U-D62 | conformance cards are installed with the toolchain and printed by `lithos explain` (13.11) | the explanation of a code travels with the code |
| U-D67 | `lithos fmt` drops a trailing `;` after a `}` body (13.4) | one canonical layout |
| CH13-D1 | a release build refuses a missing, stale, refused or older release record as `R26341 ledger_not_released` (13.5, 13.8) | `R26310 proof_stale` is the staleness code under CANON K32; the release-record refusal needs its own number, and `R26341 ledger_not_released` is the next free `R263nn` (CANON K30 rule 4) |
