import json, logging, sys
log = logging.getLogger(__name__)
S, out = sys.argv[1], sys.argv[2]
SRC = {
 "mov_r": "A6.7.76 MOV (register) T1", "movs_i8": "A6.7.75 MOV (immediate) T1",
 "adds_i8": "A6.7.3 ADD (immediate) T2", "subs_i8": "A6.7.132 SUB (immediate) T2",
 "adds_r": "A6.7.4 ADD (register) T1", "subs_r": "A6.7.133 SUB (register) T1",
 "cmp_i8": "A6.7.27 CMP (immediate) T1", "cmp_r": "A6.7.28 CMP (register) T1",
 "ands": "A6.7.9 AND (register) T1", "orrs": "A6.7.91 ORR (register) T1",
 "eors": "A6.7.35 EOR (register) T1", "mvns": "A6.7.85 MVN (register) T1",
 "lsls_i5": "A6.7.67 LSL (immediate) T1", "lsrs_i5": "A6.7.69 LSR (immediate) T1 and A6.4.3 DecodeImmShift",
 "asrs_i5": "A6.7.10 ASR (immediate) T1 and A6.4.3 DecodeImmShift", "ldr_pc": "A6.7.43 LDR (literal) T1",
 "ldr_i5": "A6.7.42 LDR (immediate) T1", "str_i5": "A6.7.119 STR (immediate) T1",
 "ldrb_i5": "A6.7.45 LDRB (immediate) T1", "strb_i5": "A6.7.121 STRB (immediate) T1",
 "ldr_sp": "A6.7.42 LDR (immediate) T2", "str_sp": "A6.7.119 STR (immediate) T2",
 "add_sp_i7": "A6.7.5 ADD (SP plus immediate) T2", "sub_sp_i7": "A6.7.134 SUB (SP minus immediate) T1",
 "push": "A6.7.98 PUSH T1", "pop": "A6.7.97 POP T1", "b": "A6.7.12 B T2",
 "b_cond": "A6.7.12 B T1 and Table A6-1 Condition codes", "bl": "A6.7.18 BL T1",
 "bx": "A6.7.20 BX T1", "blx_r": "A6.7.19 BLX (register) T1", "wfi": "A6.7.152 WFI T1",
 "cpsid_i": "A6.7.29 CPS T1", "cpsie_i": "A6.7.29 CPS T1", "nop": "A6.7.87 NOP T1",
 "udf": "A5.2.6 Table A5-8 opcode 1110 permanently UNDEFINED (no UDF section in DDI0403C; imm8 field per assembler only)",
}
rows = json.load(open(S + "/vectors.json"))
with open(out, "w", newline="\n", encoding="ascii") as f:
    for row, ops, text, words in rows:
        src = "ARMv7-M ARM DDI0403C_errata_v3 %s; words from LLVM 22.1.8 asm (rustc 1.98.0) on thumbv7em and thumbv6m: %s" % (SRC[row], text)
        f.write("%s\t%s\t%s\t%s\n" % (" ".join("%04x" % w for w in words), row, ops, src))
log.info("%d vectors over %d rows", len(rows), len(set(r[0] for r in rows)))
