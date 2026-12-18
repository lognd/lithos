# Using lithos

Status: current

This page describes the binaries built from your checkout: rebuild after `git pull` ([Building lithos](build.md#build-the-compiler)). A transcript is shown as it was observed on a fresh build.

`lithos` is the umbrella command of the toolchain: the specification gives it the core verbs, the
simulation test run, `identify`, the workspace join and the release record
([the lithos command](spec/lithos/10_tools/10_1_lithos_cli.md)).

**In this tree it is a stub.** The binary is built by `cargo build --workspace` or `cargo build -p lithos-cli`
(`crates/lithos/lithos-cli`). It has no verb and no flag, reads no argument, prints nothing and
always exits 3, the status of something this toolchain has not built. If you run it and see
nothing, the install is not broken: there is nothing to see.

```sh
lithos
lithos check
```

Both print nothing and exit 3 (on Windows the binary is `lithos.exe`; check the status with
`echo $?` or `$LASTEXITCODE`).

Use the product tools instead:

| To | Run | Read |
|---|---|---|
| form a board's netlist | `cup check` | [Using cup](using_cup.md) |
| check and build a firmware program | `qz check`, `qz build` | [Using qz](using_qz.md) |

A plain `cargo build -p cup -p qz` does not build `lithos`.
