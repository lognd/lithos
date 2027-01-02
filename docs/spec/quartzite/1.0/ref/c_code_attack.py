#!/usr/bin/env python3
"""The attack on c_code.py: a disassembler that has never heard of it (llvm-objdump, version 14 or later) names every instruction.
Python 3, standard library only.

usage: python3 -I c_code_attack.py --names            every instruction of 2 bytes, and each first half of 4 bytes with 40 second halves:
                                                      is each name that the disassembler prints in one of the two lists below?
       python3 -I c_code_attack.py --halves <a> <b>   every second half behind the first halves from a to b, in hex
       python3 -I c_code_attack.py --random <seed> <n>       n random pieces of code and data
       python3 -I c_code_attack.py --wrong <vectors> <n>     the wrong versions, on the vectors and on n random pieces
"""
import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import c_code

REFUSED = {"cpsid": "cps", "cpsie": "cps", "msr": "msr", "wfi": "wfi", "wfe": "wfe", "svc": "svc", "bkpt": "bkpt", "vmsr": "vmsr"}
HARMLESS = set("""adc adcs add adds addw adr and ands asr asrs b beq bne bhs blo bmi bpl bvs bvc bhi bls bge blt bgt ble bfc bfi bic bics bl blx bx cbnz cbz
clrex clz cmn cmp eor eors it itt ite ittt itte itet itee itttt ittte ittet ittee itett itete iteet iteee ldm ldmdb ldr ldrb ldrbt ldrd ldrex ldrexb
ldrexh ldrh ldrht ldrsb ldrsbt ldrsh ldrsht ldrt lsl lsls lsr lsrs mla mls mov movs movt movw mrs mul muls mvn mvns nop orn orns orr orrs pkhbt pkhtb pop
push qadd qadd16 qadd8 qasx qdadd qdsub qsax qsub qsub16 qsub8 rbit rev rev16 revsh ror rors rrx rrxs rsb rsbs sadd16 sadd8 sasx sbc sbcs sbfx sdiv sel sev
shadd16 shadd8 shasx shsax shsub16 shsub8 smlabb smlabt smlad smladx smlal smlalbb smlalbt smlald smlaldx smlaltb smlaltt smlatb smlatt smlawb smlawt smlsd
smlsdx smlsld smlsldx smmla smmlar smmls smmlsr smmul smmulr smuad smuadx smulbb smulbt smull smultb smultt smulwb smulwt smusd smusdx ssat ssat16 ssax
ssub16 ssub8 stm stmdb str strb strbt strd strex strexb strexh strh strht strt sub subs subw sxtab sxtab16 sxtah sxtb sxtb16 sxth tbb tbh teq tst uadd16
uadd8 uasx ubfx udf udiv uhadd16 uhadd8 uhasx uhsax uhsub16 uhsub8 umaal umlal umull uqadd16 uqadd8 uqasx uqsax uqsub16 uqsub8 usad8 usada8 usat usat16
usax usub16 usub8 uxtab uxtab16 uxtah uxtb uxtb16 uxth yield dmb dsb isb dbg pld pldw pli trap hint csdb pssbb ssbb esb sevl cdp cdp2 ldc ldc2 ldc2l ldcl
mcr mcr2 mcrr mcrr2 mrc mrc2 mrrc mrrc2 stc stc2 stc2l stcl vabs vadd vcmp vcmpe vcvt vcvtb vcvtr vcvtt vdiv vfma vfms vfnma vfnms vldmdb vldmia vldr vmla
vmls vmov vmrs vmul vneg vnmla vnmls vnmul vpop vpush vsqrt vstmdb vstmia vstr vsub vlldm vlstm fldmdbx fldmiax fstmdbx fstmiax __brkdiv0 pacbti pac aut bti""".split())
UNKNOWN = "<unknown>"                 # no instruction of this processor: c_code.py may refuse it or not
# a coprocessor other than the unit does not exist on these chips: cdp, mcr, ldc and their like are a fault of the processor


LOOKED_AT = set(REFUSED) | {UNKNOWN}


def tool(name):
    return shutil.which(name) or next(p for p in ("/usr/lib/llvm-%d/bin/%s" % (v, name) for v in range(22, 13, -1)) if os.path.exists(p))


def disassembled(source, core="cortex-m4", only=None):
    """[(address, name)] for the text of an assembler file"""
    with tempfile.TemporaryDirectory() as d:
        open(d + "/x.s", "w").write(" .syntax unified\n .thumb\n" + source)
        subprocess.run([tool("llvm-mc"), "-triple=thumbv7em-none-eabihf", "-mcpu=cortex-m4", "-filetype=obj", "-o", d + "/x.o", d + "/x.s"], check=True)
        dump = subprocess.Popen([tool("llvm-objdump"), "-d", "--mcpu=" + core, "--no-show-raw-insn", d + "/x.o"], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        out = []
        for line in dump.stdout:
            m = re.match(r"\s*([0-9a-f]+):\s+(<unknown>|[a-z_][a-z0-9_]*)", line)
            if m and (only is None or base(m.group(2)) in only):
                out.append((int(m.group(1), 16), base(m.group(2))))
        dump.wait()
    return out


def base(name):
    """the name without a condition, where it has one"""
    return next((x for x in (name, name[:-2]) if x in REFUSED or x in HARMLESS), name)


def names():
    bad, seen = 0, set()
    for core in ("cortex-m4", "cortex-m0plus"):
        narrow = [h for h in range(0x10000) if not c_code.is_wide(h)]
        found = dict(disassembled("".join(" .inst.n 0x%04x\n .inst.n 0xbf00\n" % h for h in narrow), core))
        r = random.Random(5)
        wide = [(h, r.choice((r.randrange(0x10000), 0x8000 | r.randrange(0x1000), 0x0A00 | r.randrange(0x10000) & 0xF0FF))) for h in range(0xE800, 0x10000) for _ in range(40)]
        pairs = [(4 * k, h, 0, found) for k, h in enumerate(narrow)]
        there = dict(disassembled("".join(" .inst.w 0x%04x%04x\n" % x for x in wide), core))
        for at, h, h2, table in pairs + [(4 * k, h, h2, there) for k, (h, h2) in enumerate(wide)]:
            name = table.get(at, "?")
            seen.add(name)
            ours = c_code.refused(h, h2)
            if name not in REFUSED and name not in HARMLESS and name != UNKNOWN or REFUSED.get(name) != ours and name != UNKNOWN:
                bad += 1
                if bad < 9:
                    print("%s %04x %04x: %s, c_code says %s" % (core, h, h2, name, ours))
        print("%s: %d instructions of 2 bytes, %d of 4 bytes" % (core, len(narrow), len(wide)))
    print("%d names, %d differ; not met: %s" % (len(seen), bad, " ".join(sorted(set(REFUSED) - seen))))
    return bad


def halves(a, b):
    bad = count = 0
    for first in range(a, b + 1):
        found = {at // 4: n for at, n in disassembled("".join(" .inst.w 0x%04x%04x\n" % (first, h) for h in range(0x10000)), only=LOOKED_AT)}
        ours = [c_code.refused(first, h) for h in range(0x10000)]
        count += sum(x is not None for x in ours)
        differ = [h for h in range(0x10000) if found.get(h) != UNKNOWN and REFUSED.get(found.get(h)) != ours[h]]
        if differ:
            bad += 1
            print("%04x differs, first at %04x" % (first, differ[0]))
    print("%04x to %04x: %d instructions, %d refused, %d first halves differ" % (a, b, (b - a + 1) << 16, count, bad), flush=True)
    return bad


def random_piece(r):
    """(the line for c_code.py, the source for the assembler)"""
    line, source, mark = [], [], None
    for _ in range(r.randint(1, 12)):
        x = r.random()
        if x < 0.25:
            now, code = "d", [r.choice([0xB672, 0xBF30, 0xDF00, 0xF380, 0x8810, 0xEEE1, 0x0A10, r.randrange(0x10000)])]
        elif x < 0.6:
            now, code = "t", [r.choice([0xB660 | r.randrange(32), 0xBF00 | r.randrange(8) << 4, r.choice([0xDF00, 0xBE00, 0xDE00, 0xBF00]) | r.randrange(256), r.randrange(0xE800)])]
        else:
            now = "t"
            code = list(r.choice([(0xF380 | r.randrange(64), r.choice([0x8000, 0x8800, 0x8C00, 0x9000, 0xB800]) | r.randrange(256)), (0xF3AF, 0x8000 | r.randrange(8)),
                                  (0xEEE0 | r.randrange(32), 0x0A10 | r.randrange(16) << 12), (0xF3EF, 0x8000 | r.randrange(4096)),
                                  (r.randrange(0xE800, 0x10000), r.choice([0xB672, 0xBF30, 0xDF00, r.randrange(0x10000)]))]))
        if now != mark:
            line.append(now)
        mark = now
        line += ["%04x" % h for h in code]
        source.append(" .short 0x%04x\n" % code[0] if now == "d" else " .inst.n 0x%04x\n" % code[0] if len(code) == 1 else " .inst.w 0x%04x%04x\n" % tuple(code))
    return " ".join(line), "".join(source)


def walked(pieces):
    """what the disassembler finds in each piece; where it knows no instruction, c_code.py may say what it wants"""
    at, starts = 0, []
    for line, _ in pieces:
        starts.append(at)
        at += 2 * sum(len(x) == 4 for x in line.split())
    out, k = [[] for _ in pieces], 0
    halfwords = [int(x, 16) for line, _ in pieces for x in line.split() if len(x) == 4]
    for address, name in disassembled("".join(x for _, x in pieces), only=LOOKED_AT):
        while k + 1 < len(starts) and starts[k + 1] <= address:
            k += 1
        if name == UNKNOWN and halfwords[address // 2] >> 11 > 28:
            name = c_code.refused(halfwords[address // 2], halfwords[address // 2 + 1])
        if name not in (None, UNKNOWN):
            out[k].append("%s+%d" % (REFUSED.get(name, name), address - starts[k]))
    return [" ".join(x) or "nothing" for x in out]


NARROW = "if first in (0xBF20, 0xBF30):"
WRONG = [
    ("only `cpsid i` is refused", "if first & 0xFFE8 == 0xB660:", "if first == 0xB672:"),
    ("only what switches interrupts off, not what switches them on", "if first & 0xFFE8 == 0xB660:", "if first & 0xFFF8 == 0xB670:"),
    ("neighbours of `cps` too", "if first & 0xFFE8 == 0xB660:", "if first & 0xFFE0 == 0xB660:"),
    ("`wfe` is taken for a hint", NARROW, "if first == 0xBF30:"),
    ("`nop` and `yield` wait too", NARROW, "if first & 0xFFCF == 0xBF00:"),
    ("the wide form of `wfi` is missed", "if first == 0xF3AF and second in (0x8002, 0x8003):", "if first == 0xF3AF and second == 0x8002:"),
    ("all wide hints are refused", "if first == 0xF3AF and second in (0x8002, 0x8003):", "if first == 0xF3AF:"),
    ("only `svc 0`", "if first >> 8 in (0xDF, 0xBE):", "if first >> 8 == 0xBE or first == 0xDF00:"),
    ("`udf` is refused", "if first >> 8 in (0xDF, 0xBE):", "if first >> 8 in (0xDF, 0xBE, 0xDE):"),
    ("`bkpt` is let through", "if first >> 8 in (0xDF, 0xBE):", "if first >> 8 == 0xDF:"),
    ("`msr` from r0 only", "if first & 0xFFE0 == 0xF380 and", "if first == 0xF380 and"),
    ("`msr` to PRIMASK only", "second & 0xD000 == 0x8000:", "second & 0xFF == 0x10 and second & 0xD000 == 0x8000:"),
    ("`mrs` is refused too", "if first & 0xFFE0 == 0xF380 and", "if first & 0xFF80 == 0xF380 and first != 0xF3AF and"),
    ("a far jump that looks like `msr`", "second & 0xD000 == 0x8000:", "second & 0xC000 == 0x8000:"),
    ("`vmsr` from r0 only", "second & 0x0F10 == 0x0A10:", "second == 0x0A10:"),
    ("`vmrs` is refused too", "if first & 0xFFF0 == 0xEEE0 and", "if first & 0xFFE0 == 0xEEE0 and"),
    ("data is read as code", 'wide = mark == "t" and', "mark = \"t\"\n        wide = mark == \"t\" and"),
    ("the second half of a wide instruction is read once more", "i, at = i + 1 + wide, at + 2 + 2 * wide", "i, at = i + 1, at + 2"),
    ("the offset counts halfwords", 'found.append("%s+%d" % (name, at))', 'found.append("%s+%d" % (name, at // 2))'),
    ("0xE8.. begins a narrow instruction", "in (0b11101, 0b11110, 0b11111)", "in (0b11110, 0b11111)"),
]


def wrong(vectors, n):
    source = open(os.path.join(HERE, "c_code.py")).read()
    vectors = c_code.read(open(vectors).read())
    r, cases = random.Random(77), []
    for _ in range(0, n, 2000):
        pieces = [random_piece(r) for _ in range(2000)]
        cases += zip((line for line, _ in pieces), walked(pieces))
    print("as it is: %d vectors and %d random pieces differ" % (sum(c_code.answer(a) != b for a, b in vectors), sum(c_code.answer(a) != b for a, b in cases)))
    unseen = 0
    for name, old, new in WRONG:
        assert source.count(old) == 1, name
        module = types.ModuleType("other")
        exec(compile(source.replace(old, new), "other", "exec"), module.__dict__)
        a, b = sum(module.answer(x) != y for x, y in vectors), sum(module.answer(x) != y for x, y in cases)
        unseen += a < 5 or b < 1
        print("%-62s vectors %4d   random %5d%s" % (name, a, b, "" if a >= 5 and b else "   NOT SEEN"))
    print("%d wrong versions, %d not seen" % (len(WRONG), unseen))
    return unseen


def main():
    a = sys.argv[1:]
    if a[:1] == ["--names"]:
        bad = names()
    elif a[:1] == ["--halves"] and len(a) == 3:
        bad = halves(int(a[1], 16), int(a[2], 16))
    elif a[:1] == ["--random"] and len(a) == 3:
        r, bad = random.Random(int(a[1])), 0
        for _ in range(0, int(a[2]), 2000):
            pieces = [random_piece(r) for _ in range(2000)]
            for (line, _), two in zip(pieces, walked(pieces)):
                if c_code.answer(line) != two:
                    bad += 1
                    if bad < 6:
                        print("%s\n  c_code:       %s\n  disassembler: %s" % (line, c_code.answer(line), two))
        print("%s pieces, %d differ" % (a[2], bad))
    elif a[:1] == ["--wrong"] and len(a) == 3:
        bad = wrong(a[1], int(a[2]))
    else:
        sys.exit(__doc__)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
