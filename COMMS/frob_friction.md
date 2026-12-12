# frob / grimble friction log (newest at bottom)
Version: frob 0.533.4-dev+2f912b87c, grimble 0.533.4+2f912b87c, Windows 11 ARM64 running x86_64 binaries.
No channel to the frob session yet (Remote Control is off here).

- 2026-12-12: no aarch64-pc-windows-msvc release asset (x86_64 runs under emulation).
- 2026-12-12: `[check] exclude = [... "docs/spec/**"]` shows in `config show`, but DOC003/DOC007 still report 694 errors under docs/spec (expected: no rule inspects excluded paths). Under investigation by ticket "scaffold".
- 2026-12-12: `frob init --agent --text | head` logs "WARN writing stdout failed (broken pipe)" (cosmetic).
- 2026-12-12: `frob land` of a docs/corpus-only ticket in a repo with no code fails E-LAND-CHECK-RED on `DUP004 examined zero subjects` (must_measure). Workaround: fail_on_unresolved = "never" until crates have code.
- 2026-12-12: `[evidence] allowed_tools` default lacks `python` (Windows has `python`, not `python3`).
- 2026-12-12: DOC007 message says "waive with `frob:waive DOC007`" but that yields `DSL001 unknown directive`; `frob:accept DOC007 because=..` then yields `EXC005 unattested` (needs `frob ack`).
- 2026-12-12: `frob land` prints WARN log lines as JSON before the envelope on stdout (breaks JSON parsing).
- 2026-12-12: `frob ticket label` is `E-USAGE unrecognized subcommand` (check the docs/help that suggest it).
