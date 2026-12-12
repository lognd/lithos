# frob / grimble friction log (newest at bottom)
Version: frob 0.533.4-dev+2f912b87c, grimble 0.533.4+2f912b87c, Windows 11 ARM64 running x86_64 binaries.
No channel to the frob session yet (Remote Control is off here).

- 2026-12-12: no aarch64-pc-windows-msvc release asset (x86_64 runs under emulation).
- 2026-12-12: `[check] exclude = [... "docs/spec/**"]` shows in `config show`, but DOC003/DOC007 still report 694 errors under docs/spec (expected: no rule inspects excluded paths). Under investigation by ticket "scaffold".
- 2026-12-12: `frob init --agent --text | head` logs "WARN writing stdout failed (broken pipe)" (cosmetic).
