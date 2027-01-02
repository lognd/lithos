#!/usr/bin/env python3
"""Puts one plausible mistake after the other into image_sums.py. Each has to be found by image_sums_attack.py, and to be seen by at least
five images of image_sums.txt. usage: python3 -I image_sums_wrong.py [first last]"""
import importlib.util
import os
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
PUSH, WAITS = "(104 if floats else 32)", "((b.at + b.size - 1) // m.line - b.at // m.line + 1 + b.reads)"
WRONG = [
    ("a byte with two owners is not seen", "if inside and owners != 1", "if inside and owners < 1"),
    ("a byte without an owner is not seen", "if inside and owners != 1", "if inside and owners > 1"),
    ("a row that lies outside is not seen", "if owners and not inside", "if False"),
    ("nobody looks into the rows of functions", 'if r.kind == "code" else None', "if False else None"),
    ("what is free counts as used", " and r.kind != 'free'", ""),
    ("a gap does not count as used", "r.kind != 'free'", "r.kind not in ('free', 'gap')"),
    ("contexts of one level are added up", "key=lambda w: w[0])\n        if m.core", "key=lambda w: w[0])\n        n = sum(low[c.name] + deepest(m, m.fns[c.entry])[0] for c in here)\n        if m.core"),
    ("only the deepest level counts", "return sum(n for _, n in rows), rows", "return max(n for _, n in rows), rows"),
    ("what lies under a started context is forgotten", "(low[c.name] + n, way)", "(n, way)"),
    ("what the handler has below the runtime is forgotten", "walk(m.fns[b.calls], depth + b.depth + back, own)", "walk(m.fns[b.calls], 0, own)"),
    ("a start on an AVR pushes nothing", "max(out[b.starts], depth + b.depth + back)", "max(out[b.starts], depth + b.depth)"),
    ("the last start of a context counts, not the deepest", "max(out[b.starts], depth + b.depth + back)", "depth + b.depth + back"),
    ("what a lower context has that signals counts twice", "if b.starts and level[b.starts] <= own:", "if b.starts:"),
    ("a started context counts for the one that starts it too", "        if b.calls:\n            n, way = deepest(m, m.fns[b.calls])",
     "        if b.calls or b.starts:\n            n, way = deepest(m, m.fns[b.calls or next(c.entry for c in m.contexts if c.name == b.starts)])"),
    ("a start takes the time of what it starts", "(time(m, m.fns[b.calls], most) if b.calls else 0)",
     "(time(m, m.fns[b.calls or next(c.entry for c in m.contexts if c.name == b.starts)], most) if b.calls or b.starts else 0)"),
    ("what the core pushes is forgotten", PUSH, "0"),
    ("the stack is not aligned", "-(-n // 8) * 8 + ", "n + "),
    ("four bytes for the alignment, needed or not", "-(-n // 8) * 8 + ", "n + 4 + "),
    ("the registers of the floats are forgotten", PUSH, "32"),
    ("only the function that a context enters can use floats", "for f in reached(m, m.fns[c.entry]))    #", "for f in [c.entry])    #"),
    ("each context pushes floats for itself alone", "for c in here for f in reached", "for c in here if c.entry == way[0] for f in reached"),
    ("the floats of the one that comes are pushed", "for c in here for f in reached", "for c in m.contexts if c.level > level for f in reached"),
    ("nothing interrupts the highest level of an Arm", PUSH, "(0 if level == levels[-1] else 104 if floats else 32)"),
    ("something interrupts the highest level of an AVR", "n += 2 if level != levels[-1] else 0", "n += 2"),
    ("a call on an AVR pushes nothing", '2 if m.core == "avr" else 0, [(', "0, [("),
    ("a call on an Arm pushes the way back", '2 if m.core == "avr" else 0, [(', '2 if m.core == "avr" else 4, [('),
    ("a call begins at the deepest point of its caller", "(b.depth + back + n,", "(f.frame + back + n,"),
    ("a called function needs no stack", "(b.depth + back + n,", "(b.depth + back,"),
    ("a call replaces what the caller has", "[(f.frame, [f.name])]", "[(0 if any(b.calls for b in f.blocks) else f.frame, [f.name])]"),
    ("a loop goes back once less than its bound", "f.blocks[u].bound * back if", "max(0, f.blocks[u].bound - 1) * back if"),
    ("a loop goes back once more than its bound", "f.blocks[u].bound * back if", "(f.blocks[u].bound + 1) * back if"),
    ("the turns count only where a loop is left at its head", "{e: n + turns for e", "{e: n + turns * (e[0] == u) for e"),
    ("the last way back counts, not the longest", "turn = max(turn, n)", "turn = n"),
    ("the last way in counts, not the longest", "dist[w] = max(dist.get(w, NEVER), n)", "dist[w] = n"),
    ("a block waits for one line of the flash", WAITS, "(1 + b.reads)"),
    ("the lines of a block are counted from its size", WAITS, "(-(-b.size // m.line) + b.reads)"),
    ("a read of the flash does not wait", "+ 1 + b.reads)", "+ 1)"),
    ("the upper end takes the least cycles", "here = b.most + m.waits", "here = b.least + m.waits"),
    ("a way that ends the program counts", 'if b.end == "ret"}', "if b.end}"),
    ("a wait ends the way", 'if b.end == "ret"}', 'if b.end == "ret" or b.wait}'),
    ("behind a wait nothing is entered again", "if f.blocks[u].wait and u not in stops", "if False"),
    ("the entry behind a wait counts into the section before it", "if f.blocks[u].wait and u not in stops", "if f.blocks[u].wait"),
    ("a called function takes no time", "+ (time(m, m.fns[b.calls], most) if b.calls else 0)", ""),
    ("a called function takes its least time", "time(m, m.fns[b.calls], most) if", "time(m, m.fns[b.calls], False) if"),
    ("a section goes on behind its end", "[] if u in downs else f.blocks[u].to", "f.blocks[u].to"),
    ("the first restore ends every section", "if b.down == up.split()[0]}", "if b.down}"),
]


def seen_by(path):
    """how many images of image_sums.txt get another answer, or none"""
    spec = importlib.util.spec_from_file_location("wrong_sums", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    seen = 0
    for image in open(os.path.join(HERE, "image_sums.txt"), encoding="utf-8").read().split("\nimage ")[1:]:
        lines = image.rstrip("\n").split("\n")[1:]
        try:
            seen += m.answer([l for l in lines if l[0] != "="]) != [l[2:] for l in lines if l[0] == "="]
        except Exception:
            seen += 1
    return seen


def main():
    first, last = [int(a) for a in sys.argv[1:3]] if len(sys.argv) > 2 else (1, len(WRONG))
    missed, source = 0, open(os.path.join(HERE, "image_sums.py"), encoding="utf-8").read()
    for k, (name, old, new) in enumerate(WRONG[first - 1:last], first):
        assert source.count(old) == 1, (name, source.count(old))
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "image_sums.py")
            open(path, "w", encoding="utf-8").write(source.replace(old, new))
            out = subprocess.run([sys.executable, "-I", os.path.join(HERE, "image_sums_attack.py"), str(100 + k), "400", path], capture_output=True, text=True).stdout
            found = sum(int(re.findall(rf"(\d+) {what}", out)[-1]) for what in ("differ", "with wrong calls", "without an answer"))
            seen = seen_by(path)
        good = found > 0 and seen >= 5
        missed += not good
        print(f"{k:2} {name}: found {found}, vectors {seen}{'' if good else '   <--- NOT ENOUGH'}", flush=True)
    print(f"{last - first + 1} wrong versions, {missed} not found or not seen five times")
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
