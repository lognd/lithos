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
- 2026-12-12 grimble gaps (sent to frob):
1. `grimble fmt` rewrites `verified_by manual because=` on a goal/scenario into a form that fails to parse (MDL000).
2. `sorry` on a whole impl gives PLAN004 + PLAN005, never PLAN015 (contradicts grmb 15.3).
3. Placeholder on a whole scenario still gives PLAN005.
4. `grimble status --sorry` does not exist; PLAN015 is Error though docs say Warn.
5. Unwritten V-model test is MDL005 error, not `planned` as grmb 8.3 says.
6. V-model link to a goal or scenario is MDL006, so requirement rows and goals can only be paired via a shared test.
7. PLAN006 (uncovered outcome arm) never fired.
8. A scenario cannot chain steps of different systems.

## 2026-12-12 batch 3 (scaffold, model, spec work)
1. DOC003/DOC007 ignore `[check] exclude` (unity::tracked_paths lists git files directly).
2. `frob work` after `ticket new` fails E-PM-NOT-IN-CYCLE until `cycle assign`; cycle showed `state: planned` right after assign.
3. `frob land --wait` without a value errors; a default would help.
4. `land` prints hundreds of lines for baselined findings.
5. `crates/*/*` workspace members trigger REL002.
6. `evidence --statement` works only with the attestation provider.
7. grimble: `noflow` cannot target a namespace (MDL006); contract `shape` on a whole file goes SYS003 ambiguous-singleton once the file has items; `fmt` moves a trailing comment block away from its items; `may net.connect` needs a host and a host grant on shell `scp` stays unresolved.

## 2026-12-12 batch 4
1. `frob check` advises `frob:waive DOC007`, then rejects it: DSL001 unknown directive.
2. BASE002 (baseline names a closed ticket) cannot be fixed: re-adopting under a live ticket is refused by BASE001 "changed its ticket against the base tip". Deadlock.
3. File evidence on a CRLF working copy fails E-EVIDENCE-FILE-UNCOMMITTED.
4. `--accepts` fails unless the ticket already has acceptance criteria.
5. `cycle assign` needs `--over-commit` at 100 points; printed `planned` for an active cycle.
6. `land` flagged a file under an excluded path (conformance/** prep.py).

## 2026-12-12 batch 5 (frob 0.533.4-dev+2f912b87c)
1. `frob check` SIB001 cannot parse grimble's large JSON ("malformed ... line 1 column 60446"), so grimble findings go unevaluated.
2. Two tickets with overlapping scope globs wait on each other's leases and both `--wait` time out (mutual wait, broken only by requeue). Lease narrowing is refused while another ticket holds the parent glob.
3. A blocked `land` did not name the blocking finding.

## Batch 6 (2026-12-12, from read-only model audits)
1. SIB001: grimble check --json emits about 8.8 MB of valid JSON; frob's read of it is cut
   short at a varying point, reports the sibling as malformed, and `frob check` still exits 0
   (fail_on_unresolved = "never"). No grimble finding gates anything. Highest priority.
2. grimble trace prints [verified] for requirements whose verified_by selectors resolve to
   no test (89 of 89 unresolved here); `manual because=` on a need counts as a manual test.
3. VMOD002 ignores the system_spec level.
4. SYS013 misses type-only imports, so an illegal crate edge passes.
5. Use cases: no check for per-outcome tests, missing test files outside requirements, or
   whether cited evidence is a test.

## Batch 7 (2026-12-12)
1. A lease on a directory that exists only on the ticket branch warns it locks nothing;
   `frob ticket update <id> --label creates:<dir>` then refuses with only a usage line.
2. A broad lease (docs/spec_review) from one paused ticket blocks landing another (SCOPE001).

## Batch 8 (2026-12-12), grimble
1. False positives: DEAD001 on functions called via getattr; DUP002 on enum string tables and Display impls;
   COH002 on pure calls; LOG002 on the logging module itself.
2. A sorry impl raises both PLAN004 and PLAN005; verified_by has no planned form. Want one warning-level debt per item.
3. MDL005 fires only in requirements files.
4. Nondeterminism: one grimble check run gave 95 SYS015, repeats gave 29.

## Batch 9 (2026-12-12): things `grimble check` did NOT flag
Found by hand in ticket ~QG50J2N. `grimble check` reported no error for any of these.
1. design/*.grmb file (repo_support.grmb) not in `grimble fmt` form. Want: check reports it.
2. `verified_by` evidence that does not cover its arm: a case for an unknown manifest key was accepted as
   evidence for why/explain steps; a case that runs `check` was accepted as evidence for `update`.
   Want: evidence bound to the verb/step it exercises, and a mismatch reported.
3. 8 `// planned:` markers had gone stale (evidence now existed, rightly or wrongly). Planned evidence is only a
   comment to grimble. Want: first-class `planned` on verified_by that errors once the target exists.
Earlier, still relevant (batch 6): false [verified] in grimble trace; VMOD002 ignores system_spec;
SYS013 misses type-only imports; use-case check gaps.

## Batch 10 (2026-12-13), grimble timeout and memory (frob 0.533.4-dev+2f912b87c, grimble 0.533.4+2f912b87c)
Machine: low-memory Windows 11 laptop; agents run one cargo/frob command at a time, `cargo -j 2`.
1. `frob land ~RKT54G3` took 6 min 53 s. Two grimble sibling runs were killed at
   `sibling_timeout_secs = 120` (`gob_exec::runner: timeout; killing process group`, twice), then
   `frob_ledger::design: grimble graph failed status=TimedOut`. The land went on (SIB001 is
   Unresolved, `fail_on_unresolved = "never"`), so no grimble finding was evaluated and the
   timeout shows only as a WARN log line, not in the land result. Want: the timeout in the result,
   and an incremental or cached grimble run so a one-ticket diff does not re-check the whole model.
2. Memory: grimble's check of this repo builds the whole ~8.8 MB JSON (batch 6 item 1) on a machine
   where `cargo -j 2` already uses most of the RAM, so every grimble, frob and cargo command is
   serialized by hand and a land blocks all cargo work for minutes. Want: a stated memory bound, a
   `--jobs` or low-memory knob, and streamed JSON.
3. A timed-out sibling leaves no partial output or log path, so there is no way to tell which model
   or rule was slow. Want: the sibling's stderr tail and elapsed time per phase.
4. A red land (here one DOC007) is found only after the 2+ minute sibling timeouts; the cheap
   doc and scope rules could run first and fail fast.
