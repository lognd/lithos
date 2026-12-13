# lithos
Status: current

lithos is a family of engineering languages and their toolchain: the regolith kernel and the
products quartzite (`qz`, firmware), galena (`gln`, FPGA), cuprite (`cup`, boards), hematite
(`hem`, mechanics) and fluorite (`flu`, fluids and thermal). The normative specification is
[docs/spec/](docs/spec/README.md); the docs index is [docs/README.md](docs/README.md).

State: specification, corpus and models come first. The Rust workspace holds the toolchain 0.1
crates of the first vertical slice (lithos 14.5). Kernel crates with code: `regolith-syntax`,
`-carry`, `-uncertain`, `-sym`, `-num`, `-profile`, `-diag`, `-hash`, `-units`, `-time`, `-store`,
`-rng`; also `lithos-protocol` and `lithos-conformance` (the case runner of lithos 11.11). The
other crates, the product crates and `lithos-cli` among them, are scaffolds. No product verb
works yet and no toolchain has been released.

## Layout (lithos 14.1.2)

| Path | Contents |
|---|---|
| `crates/regolith/` | kernel crates `regolith-<module>` |
| `crates/lithos/` | `lithos-protocol`, `lithos-io`, `magnetite`, `lithos-cli` (binary `lithos`), `lithos-conformance` |
| `crates/quartzite/`, `crates/cuprite/` | product binaries `qz`, `cup` and their internal crates |
| `crates/sim/`, `crates/feldspar/` | `lithos-sim` and the producer pack `feldspar-stats` |
| `conformance/` | conformance cases (lithos 11.11, 14.1.7; [conformance/README.md](conformance/README.md)) |
| `design/` | grimble models (`.grmb`) |
| `examples/` | example workspaces (`blinky`, `bldc_esc`); none can be checked until a verb exists |
| `board_study/` | re-implementations of published boards in lithos |
| `tools/` | repository scripts (gates, link, ASCII, keyword and code checks; [tools/README.md](tools/README.md)) |
| `COMMS/` | mailbox between work sessions |
| `docs/` | spec, notes, spec reviews ([index](docs/README.md)) |

galena, hematite, fluorite, `regolith-lsp`, the Renode and Verilator backends and the other
producer packs are toolchain 0.2 or later (lithos 14.6.2) and have no crate yet.

## Build and test

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --workspace
cargo deny check
typos
frob check
```

Prerequisites beside the Rust toolchain: `cargo-nextest`, `cargo-deny`, `typos` and `frob` on
`PATH`. The toolchain is pinned in `rust-toolchain.toml`. CI (`.github/workflows/ci.yml`) runs the same
steps on x86_64-linux and aarch64-macos, the two gated hosts (lithos 14.1.1, U-D51). The case
runner: `cargo run -p lithos-conformance -- lint conformance/` and
`cargo run -p lithos-conformance -- run --lithos <path to lithos> conformance/`.

Work happens in frob tickets (`frob work ~ID`); every ticket with a user-visible change carries a
changelog fragment under `changelog.d/` (`frob ticket fragment ~ID`).

## Licence

Specification and book text, and the keyword cards: CC BY 4.0 (LICENSE-DOCS). Software, conformance fixtures, tools: MIT (LICENSE). The `std` packages and first-party code that lands in a user image: MIT-0 (lithos 14.7.1, decision N14-L394; the file `LICENSE-MIT-0` is not in the repository yet). Generated output carries no licence condition. simavr-derived test harness: GPL, separate artifact, never linked into MIT code.
