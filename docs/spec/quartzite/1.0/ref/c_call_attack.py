#!/usr/bin/env python3
"""The attack on the reference of chapter 19: a C compiler that has never heard of it (clang with llc, version 14 or later) compiles random
functions, and this program reads from its output where each argument lies and who fills the word around a small value.
Python 3, standard library only.

usage: python3 -I c_call_attack.py [--seed s] [--headers n] [--other <module.py>]      n is rounded up to whole files of 500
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
import c_call

C = {"u8": "uint8_t", "i8": "int8_t", "u16": "uint16_t", "i16": "int16_t", "u32": "uint32_t", "i32": "int32_t", "u64": "uint64_t", "i64": "int64_t",
     "bool": "_Bool", "f32": "float"}
CORE = {"m4f": ["--target=thumbv7em-none-eabihf", "-mcpu=cortex-m4", "-mfpu=fpv4-sp-d16", "-mfloat-abi=hard"], "m0": ["--target=thumbv6m-none-eabi", "-mcpu=cortex-m0plus"]}
LLC = {"m4f": ["-mtriple=thumbv7em-none-eabihf", "-mcpu=cortex-m4", "-mattr=+vfp4d16sp", "-float-abi=hard"], "m0": ["-mtriple=thumbv6m-none-eabi", "-mcpu=cortex-m0plus"]}
LLC_PATH = shutil.which("llc") or next((p for p in ("/usr/lib/llvm-%d/bin/llc" % v for v in range(22, 13, -1)) if os.path.exists(p)), None)


def random_header(r, core):
    kinds = [t for t in C if core == "m4f" or t != "f32"]
    if core == "m4f" and r.random() < 0.15:
        kinds = ["f32"] * 9 + [r.choice(kinds)]                        # more floats than the unit has registers
        args = [r.choice(kinds) for _ in range(r.randint(5, 24))]
        return "m4f fn f(%s) -> %s" % (", ".join(args), kinds[-1])
    if r.random() < 0.3:
        kinds = [r.choice(kinds) for _ in range(2)] + ["u32"]          # few kinds, so that long rows of one kind come
    behind = [t for t in kinds if t != "bool"]
    one = lambda: r.choice(["&", "&mut "]) + r.choice(["[]", "[]", "[8]", ""]) + r.choice(behind) if r.random() < 0.2 else r.choice(kinds)
    args = [one() for _ in range(r.choice([0, 1, 2, 3, 3, 4, 4, 5, 5, 6, 8, 12, 20]))]
    back = r.choice([None] + kinds)
    return "%s fn f(%s)%s" % (core, ", ".join(args), " -> " + back if back else "")


def in_c(k, header):
    """the function in C: it stores every argument into a place of its own"""
    _, args, back = c_call.parse(header)
    names, stores, n = [], [], 0
    for t in args:
        if t in C:
            names.append("%s a%d" % (C[t], n))
            stores.append("g_%s_%d = a%d;" % (t, n, n))
        else:
            m = re.fullmatch(r"&(mut )?(\[\d*\])?(\w+)", t)
            names.append("%s%s %sa%d%s" % ("" if m.group(1) else "const ", C[m.group(3)], "" if m.group(2) == "[8]" else "*", n, "[8]" if m.group(2) == "[8]" else ""))
            stores.append("p%d = a%d;" % (n, n))
            if m.group(2) == "[]":
                n += 1
                names.append("uint32_t a%d" % n)
                stores.append("g_u32_%d = a%d;" % (n, n))
        n += 1
    return "%s f%d(%s) { %s %s }" % (C[back] if back else "void", k, ", ".join(names) or "void", " ".join(stores), "return g_%s_0;" % back if back else "")


def compiled(headers, core):
    """what the compiler does with each header, in the words of c_call.py"""
    text = "#include <stdint.h>\n" + "".join("volatile %s %s;\n" % (C[t], ", ".join("g_%s_%d" % (t, i) for i in range(40))) for t in C)
    text += "const volatile void * volatile %s;\n" % ", * volatile ".join("p%d" % i for i in range(40))
    text += "\n".join(in_c(k, h) for k, h in enumerate(headers)) + "\n"
    with tempfile.TemporaryDirectory() as d:
        open(d + "/x.c", "w").write(text)
        subprocess.run(["clang"] + CORE[core] + ["-O1", "-ffreestanding", "-w", "-S", "-emit-llvm", "-o", d + "/x.ll", d + "/x.c"], check=True)
        subprocess.run([LLC_PATH, "-O1", "-stop-after=finalize-isel", "-o", d + "/x.mir", d + "/x.ll"] + LLC[core], check=True)
        ll, mir = open(d + "/x.ll").read(), open(d + "/x.mir").read()
    signs = {}
    for back, k, args in re.findall(r"^define [^\n]*?((?:signext |zeroext )?)\w+ @f(\d+)\((.*?)\)", ll, re.M):
        fill = lambda s: "s" if "signext" in s else "u" if "zeroext" in s else ""
        signs[int(k)] = ([fill(a) for a in args.split(",") if a.strip()], fill(back))
    out = {}
    for doc in mir.split("\n---\n"):
        m = re.search(r"^name:\s+f(\d+)$", doc, re.M)
        if not m:
            continue
        k, body = int(m.group(1)), doc[doc.index("body:"):]
        frame = {int(i): int(o) for i, o in re.findall(r"- \{ id: (\d+), type: default, offset: (-?\d+)", doc[doc.index("fixedStack:"):doc.index("stack:", doc.index("fixedStack:") + 12)])}
        comes = {v: r for v, r in re.findall(r"(%\d+):\w+(?:\([^)]*\))? = COPY \$(\w+)", body)}
        for v, i, more in re.findall(r"(%\d+):\w+ = \S*LDR\S* %fixed-stack\.(\d+), (\d+)", body):
            comes[v] = "sp+%d" % (frame[int(i)] + int(more) * (4 if core == "m0" else 1))
        for v, w, i in re.findall(r"(%\d+):\w+, (%\d+):\w+ = t2LDRD\w* %fixed-stack\.(\d+), 0", body):
            comes[v], comes[w] = "sp+%d" % frame[int(i)], "sp+%d" % (frame[int(i)] + 4)
        for v, src in re.findall(r"(%\d+):\w+ = COPY (?:killed )?(%\d+)", body):
            if src in comes:
                comes[v] = comes[src]
        found = {}
        for op, v, w, name, more in re.findall(r"(\w*STR\w*) (?:killed )?(%\d+)(?::\w+)?, (?:killed )?(%\d+)?.*?into @(\w+)( \+ 4)?", body):
            place = found.setdefault(int(re.sub(r"\D", "", name.rsplit("_", 1)[-1])), {})
            place[bool(more)] = comes.get(v, "?")
            if "STRD" in op:
                place[True] = comes.get(w, "?")
        args = []
        for n, fill in enumerate(signs[k][0]):
            low, high = found[n].get(False, "?"), found[n].get(True)
            if high and low[:2] == "sp" and high == "sp+%d" % (int(low[3:]) + 4):
                high = None                                     # the two halves lie beside each other
            args.append(low + ":" + high if high else low + fill)
        end = re.search(r"tBX_RET[^\n]*", body).group(0)
        regs = re.findall(r"implicit (?:killed )?\$(\w+)", end)
        out[k] = (" ".join(args) or "nothing") + (" -> " + ":".join(regs) + signs[k][1] if regs else "")
    return [out[k] for k in range(len(headers))]


def load(source):
    module = types.ModuleType("other")
    exec(compile(source, "other", "exec"), module.__dict__)
    return module


def main():
    args = dict(zip(sys.argv[1::2], sys.argv[2::2]))
    if set(args) - {"--seed", "--headers", "--other"} or len(sys.argv) % 2 == 0:
        sys.exit(__doc__)
    r = random.Random(int(args.get("--seed", 1)))
    module = load(open(args["--other"]).read()) if "--other" in args else c_call
    left, bad, total = int(args.get("--headers", 500)), 0, 0
    while left > 0:
        core = r.choice(["m4f", "m4f", "m0"])
        headers = [random_header(r, core) for _ in range(500)]
        left, total = left - 500, total + 500
        for h, two in zip(headers, compiled(headers, core)):
            one = module.answer(h)
            if one != two:
                bad += 1
                if bad < 6:
                    print("%s\n  c_call:   %s\n  compiler: %s" % (h, one, two))
    print("%d headers, %d differ" % (total, bad))
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
