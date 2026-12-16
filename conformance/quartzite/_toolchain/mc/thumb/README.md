# Thumb vectors (`mc/thumb/vectors.tsv`)
Status: current

Up: [toolchain corpus](../../README.md). Read by `crates/quartzite/quartzite-mc/tests/thumb.rs` (test plan
rows 10 to 12; quartzite 29.5.4 MC1, MC2; 29.5.7 Thumb rows). Ticket ~ST200V7.

- 100 vectors over the 45 rows of 29.5.7 (the last eighteen, muls, sdiv, udiv, adcs, sbcs, smull, smlal, mrs and msr, assembled for thumbv7em only; the multiplies and divides are no ARMv6-M rows, D9; adcs and sbcs are, and are added by hand to the vectors with the same assembler): two to five per row with operands (field extremes included),
  one for each of the four rows without operands (`wfi`, `cpsid_i`, `cpsie_i`, `nop`). The operand convention is quartzite 29.5.7 "Operand values"
  (decision N14-Q237): encoding field values, unscaled; branch fields in halfwords from the address plus 4.
- Source of the words: the LLVM 22.1.8 integrated assembler of rustc 1.98.0, test-only, for `thumbv7em` and
  `thumbv6m` (bytes equal on both targets; no relocation in any object). `gen_vectors.py` regenerates them
  (a `no_core` crate holding `global_asm!`, `RUSTC_BOOTSTRAP=1`, no target std needed); `gen_tsv.py` adds
  the citation. The bytes of a rerun were compared equal to this file.
- Source of the row, field and encoding: Arm ARMv7-M Architecture Reference Manual, ARM DDI 0403C_errata_v3
  (2010), section and encoding cited on every line; the field layouts of the cited encodings were read
  from that PDF and agree with the assembled words where checked (CMP T1, PUSH T1).
- Kept open: the manual has no `UDF` section (only A5.2.6 Table A5-8, opcode `1110` permanently UNDEFINED); the
  `udf` imm8 field rests on the assembler alone. The current ARMv7-M manual (DDI 0403E) was not reachable
  (404); revision C was used.
- Not an MC3 run: MC3 (an independent disassembler in the test-only workspace) is still owed.
