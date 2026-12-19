# Using lithos

Status: current

`lithos` is the umbrella command of the toolchain: the specification gives it the core verbs, a
simulation test run, `identify` (print what a file or image is), the workspace join (combine the
board and firmware views) and the release record (the file that says what a release contains)
([the lithos command](spec/lithos/10_tools/10_1_lithos_cli.md); terms in the [glossary](spec/GLOSSARY.md)).

**In this tree it is a stub.** Build it as in [Building lithos](build.md): `cargo build -p lithos-cli`
(`crates/lithos/lithos-cli`). The binary is `target/debug/lithos` (`lithos.exe` on Windows), or under
`$CARGO_TARGET_DIR/debug` if you set that variable; it is not on your PATH, so run `./target/debug/lithos`. It has no verb and no flag, reads no argument, prints nothing and
always exits 3 (class 3: not built or a toolchain defect; the full table is in [Using qz](using_qz.md#exit-status)). If you run it and see
nothing, the install is not broken: there is nothing to see.

```sh
./target/debug/lithos
./target/debug/lithos check
echo $?   # 3
```

Both print nothing and exit 3 (on Windows the binary is `lithos.exe`; check the status with
`echo $?` (bash), `$LASTEXITCODE` (PowerShell) or `echo %ERRORLEVEL%` (cmd.exe)).

Use the product tools instead:

| To | Run | Read |
|---|---|---|
| form a board's netlist (run inside a workspace, for example `cd examples/blinky`) | `cup check` | [Using cup](using_cup.md) |
| check and build a firmware program | `qz check`, `qz build` | [Using qz](using_qz.md) |

A plain `cargo build -p cup -p qz` does not build `lithos`.

No test covers this stub: `crates/lithos/lithos-cli` has no `tests/` directory, and the exit 3 is
the one line in its `main.rs`.
