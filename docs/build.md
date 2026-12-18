# Building lithos

Status: current for the binaries built from the checkout you read; rebuild after `git pull` (see [Building lithos](build.md#build-the-compiler)). A transcript is shown as it was observed; lines marked as varying differ per build.

How to build the toolchain from source and run the repository checks. To use the compiler once it
is built, read [Using qz](using_qz.md).

## Prerequisites

- `git`.
- [rustup](https://rustup.rs). `rust-toolchain.toml` pins the compiler (1.98.0); rustup installs
  it on the first `cargo` command in the checkout.
- A C linker for your host, as for any Rust program.

There is no release and no package: building from this repository is the only way to get `qz`.
CI builds and gates x86_64 Linux. arm64 macOS is supported and is not a gate: the `macos` workflow,
run by hand, builds, tests and uploads its binaries. A Windows job is informational.

On Windows:

- Clone with `git clone -c core.longpaths=true`: some paths in the specification are longer than
  Windows allows by default, and the checkout fails without it.
- The MSVC target (the rustup default on Windows) needs the Visual Studio C++ build tools for your architecture. A GNU-host rustup works with its own linker. In Git Bash,
  its own `link` program can hide the MSVC linker; use PowerShell.
- The commands in these pages use forward slashes (`../../target/debug/cup`): run them in PowerShell
  or Git Bash; cmd.exe needs backslashes.

## Build the compiler

```sh
git clone https://github.com/lognd/lithos
cd lithos
cargo build -p cup -p qz
```

The binaries are `target/debug/cup` and `target/debug/qz` (`.exe` on Windows). `lithos`
(`cargo build --workspace`) is a stub that prints nothing and exits 3 ([Using lithos](using_lithos.md)). On a machine with little
memory, limit the parallel jobs with `cargo build -p cup -p qz -j 2`.

After `git pull`, run `cargo build -p cup -p qz` again: a stale binary reads the examples with an
old grammar and refuses package files with `R10201 syntax_unexpected`.

Check the build on the example workspace:

```sh
cd examples/blinky
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

`cup check`, `qz check` and `qz build` finish with `0 error, 0 report; exit 0`. `qz test` ends
exit 3 by design: it executes no test yet. Run it from `examples/blinky` to see the line
`tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 1`, then `qz: not built:`
for `blinky/tests/blink_toggles.qz` ([Using qz](using_qz.md)).

If `CARGO_TARGET_DIR` is set, the binaries are under it instead of `target/`.

## Run the tests

```sh
cargo test --workspace
```

CI uses `cargo nextest run --profile ci --workspace --locked` (below). The first full run builds every crate and is
long; its time was not measured.

## Repository checks

CI (`.github/workflows/ci.yml`) also needs `cargo-nextest`, `cargo-deny` and `cargo-shear`
(`cargo install --locked cargo-nextest cargo-deny cargo-shear`), and runs:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --profile ci --workspace --locked
cargo deny --locked check
cargo shear
```

The conformance case runner:

```sh
cargo run -p lithos-conformance -- lint conformance/
```

The specification gates and repository scripts are described in
[tools/README.md](../tools/README.md).

CI also runs `cargo doc --workspace --no-deps --locked`, the spelling check (`typos`), a lint of
the workflow files and the Python specification gates, so a green local run of the commands
above can still fail there.

## Making a change

frob (https://github.com/lognd/frob) is the ticket tool this repository uses; contributing needs it. To only build and run the
examples you do not need it. Work is tracked in frob tickets: `frob work ~ID` creates a worktree, `frob check` runs the
repository rules, `frob ticket fragment ~ID` writes the changelog fragment and `frob land ~ID`
lands it. A change to the specification goes through a numbered row in the
[decision register](spec/DECISIONS.md).
