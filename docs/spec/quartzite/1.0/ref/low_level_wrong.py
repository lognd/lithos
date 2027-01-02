#!/usr/bin/env python3
"""Puts one plausible mistake after the other into low_level_sums.py, low_level.py and low_level_run.py. Each has to be found by
low_level_attack.py, and to be seen by at least five entries of the three files of vectors.
usage: python3 -I low_level_wrong.py [<first> <last>]"""
import os
import re
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SUMS, READ, TEXT, RUN = "low_level_sums.py", "low_level_text.py", "low_level.py", "low_level_run.py"
WRONG = [                                                            # name, file, what stands there, the mistake, the part that finds it, its size
    ("a division by 0 gives all ones", SUMS, "return 0 if b == 0 else", "return -1 if b == 0 else", "sums", 600),
    ("the remainder of a division by 0 is 0", SUMS, '"urem": lambda w, a, b: a - divide(a, b) * b', '"urem": lambda w, a, b: b and a - divide(a, b) * b', "sums", 2000),
    ("a signed division rounds down", SUMS, "abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1)", "a // b", "sums", 600),
    ("the count of a shift is taken modulo the width", SUMS, "a << min(b, w)", "a << b % w", "sums", 600),
    ("shifting by the width or more gives 0 for ashr too", SUMS, "signed(a, w) >> min(b, w)", "b < w and signed(a, w) >> b", "sums", 600),
    ("half way is always rounded up", SUMS, "(2 * rest == q << up and n & 1)", "2 * rest == q << up", "sums", 600),
    ("small results become 0", SUMS, "min((up << 23) + n, INFINITE)", "(min((up << 23) + n, INFINITE) if up or n >> 23 else 0)", "sums", 600),
    ("a NaN keeps its bits", SUMS, "    if x is None or y is None:\n        return NAN\n", "    if x is None or y is None:\n        return a if x is None else b\n", "sums", 600),
    ("the sum of -0 and -0 is +0", SUMS, "else a & b & 1 << 31", "else 0", "sums", 2000),
    ("+0 and -0 are not equal", SUMS, '"fcmp.oeq": x == y', '"fcmp.oeq": a == b', "sums", 2000),
    ("a number out of range keeps its low bits", SUMS, "r = max(low, min(high, abs(n) >> 149 if n > 0 else -(abs(n) >> 149)))", "r = abs(n) >> 149 if n > 0 else -(abs(n) >> 149)", "sums", 600),
    ("a shift looks at the low byte of its count only", SUMS, "a << min(b, w), \"lshr\": lambda w, a, b: a >> min(b, w)", "a << min(b & 255, w), \"lshr\": lambda w, a, b: a >> min(b & 255, w)", "sums", 2000),
    ("volatile accesses of others make no race", RUN, 'if how != "const":\n            self.touch', 'if how in ("plain", "transfer"):\n            self.touch', "orders", 600),
    ("no race with what came before the plain line", RUN, "for s, w in (c.others if own else c.plain))", "for s, w in ([] if own else c.plain))", "orders", 600),
    ("no race with what comes behind the plain line", RUN, "for s, w in (c.others if own else c.plain))", "for s, w in (c.others if own else []))", "orders", 600),
    ("two reads are a race", RUN, "(writes or w)", "True", "orders", 600),
    ("two writes are no race", RUN, "(writes or w)", "writes != w", "orders", 600),
    ("a transfer makes no race", RUN, '            if own and how != "plain":', '            if how == "transfer" or own and how != "plain":', "orders", 600),
    ("the first byte only is looked at", RUN, "set(range(at, at + n))", "{at}", "orders", 2000),
    ("mask lines are no borders", RUN, "        if border:\n", '        if border and l.op[:4] != "mask":\n', "orders", 600),
    ("a volatile line is no border", RUN, ' or l.more == "volatile"\n', "\n", "orders", 600),
    ("a second mask lowers the first", RUN, "min(int(l.more), self.level or 256)", "int(l.more)", "levels", 1500),
    ("a mask holds back only what is less urgent than its number", RUN, "p.number < self.level)", "p.number <= self.level)", "levels", 1500),
    ("a mask holds a fault back", RUN, "p.number < 0 or (asleep or not self.all) and", "(asleep or not self.all) and", "levels", 1500),
    ("an equal level interrupts", RUN, "(p.number < top or self.b.avr)", "(p.number <= top or self.b.avr)", "levels", 1500),
    ("a handler of an AVR can be interrupted", RUN, "self.all = self.all or f.closed", "self.all = self.all", "levels", 1500),
    ("a value given on one way is enough", TEXT, "(old[0] & have,", "(old[0] | have,", "walk", 1500),
    ("the masks of two ways are not compared", TEXT, 'masks if masks == old[2] else "other",', "old[2],", "walk", 1500),
    ("masks are restored in any order", TEXT, "(not masks or masks[-1][0] != l.args[0])", "not masks", "walk", 5000),
    ("nobody looks into a call for a wait", TEXT, "        return any(l.op in (\"wait\", \"wait_open\", \"mask_open\") or", "        return False and any(l.op in (\"wait\", \"wait_open\", \"mask_open\") or", "walk", 4000),
    ("a loop may have two ways in", TEXT, "(k in reach(rest, k),", "(False,", "walk", 3000),
    ("a loop needs no bound", TEXT, "(head and b.bound is None,", "(False,", "walk", 3000),
    ("a sum hides the address of a slot", TEXT, 'l.op in ("add", "sub", "select") and set(l.args) & held', 'l.op == "select" and set(l.args) & held', "walk", 6000),
    ("the address of a slot may be stored", TEXT, 'l.args[:1] if l.more == "plain" else []', 'l.args if l.more == "plain" else []', "walk", 2000),
    ("a handler of an AVR begins with nothing up", TEXT, '((None, "all"),) if f.closed else ()', "()", "walk", 2000),
    ("a function may return with a mask up", TEXT, ' or l.op == "ret" and words != end or \\\n', " or \\\n", "walk", 1500),
    ("a wait under a level is accepted", TEXT, '(self.avr or words != ["all"])', "self.avr", "walk", 2000),
    ("a sleep under a mask does not end", RUN, "not self.comes(True)", "not self.comes()", "levels", 1500),
    ("a value lives on behind a moved stack", TEXT, 'new, kept = {l.res}, set() if l.op == "sp_set" else kept', "new = {l.res}", "walk", 6000),
    ("a function that does not return is called like any other", TEXT, 'self.all[l.above.more].noreturn and l.op != "trap"', "False", "walk", 6000),
    ("large decimal numbers are accepted", READ, 'self.need(op != "iconst" or (int(got["m"], 0) > 65535) == (got["m"][:2] == "0x"))', "pass", "plant", 150),
    ("a place may be said twice", READ, 'self.need(not semi or place != self.place, "this is the place of the line above")', "pass", "plant", 150),
    ("a number need not fit its type", TEXT, 'return l.op != "iconst" or int(l.more, 0) < 1 << BITS[l.ty]', "return True", "plant", 150),
    ("an address may lie past the end of its item", TEXT, "and int(off or 0) <= self.size(x)", "", "plant", 150),
    ("an access may lie across two items", RUN, "in [(m.low, m.low + len(m.bytes), None, 16)] if whole else m.parts:", "in [(m.low, m.low + len(m.bytes), None, 16)]:", "memory", 1500),
    ("only the context just interrupted can be in a race", RUN, "        for c in self.contexts:\n            own", "        for c in self.contexts[-2:]:\n            own", "memory", 4000),
    ("a transfer races with the running context only", RUN, '            own = c is self.contexts[-1] and how != "transfer"',
     '            if how == "transfer" and c is not self.contexts[-1]:\n                continue\n            own = c is self.contexts[-1] and how != "transfer"', "memory", 4000),
    ("the ends of an area are no multiple of a word", RUN, "at + word - 1 & -word", "at", "areas", 600),
    ("a bound by an area is rounded up", RUN, '- self.at[f"__lk.{area}.lo"]) // step', '- self.at[f"__lk.{area}.lo"] + step - 1) // step', "areas", 600),
    ("an interrupt that ends a sleep makes no race", RUN, '            self.out.append(f"leave @{frame.f.name}")\n',
     '            self.out.append(f"leave @{frame.f.name}")\n            f = self.contexts[-1].frames[-1]\n'
     '            if f.f.sort == "fn" and f.f.blocks[f.k].lines[f.i - 1].op in ("wait", "wait_open"):\n                self.contexts[-1].others = []\n', "memory", 4000),
    ("retained memory is lost at a reset", RUN, 'if m.kind in ("data", "bss") else', 'if m.kind in ("data", "bss", "retained") else', "memory", 4000),
    ("a plain store into retained memory is no race", RUN, 'if hit.kind == "retained" and writes and how == "plain":', "if False:", "memory", 1500),
    ("what comes in the middle of a C function is no race", RUN, 'self.access("plain", Address(at', 'self.access("set", Address(at', "memory", 4000),
    ("the return of a C function is no border", RUN, "            c.plain, c.others = [], []\n            return self.leave", "            return self.leave", "memory", 4000),
    ("a plain load finds the flash of an AVR", RUN, '(m.kind == "rodata") == (how == "const")', '(m.kind == "rodata" or how != "const")', "memory", 1500),
    ("a C function takes a byte", TEXT, 'if f.sort == "extern" and set(f.takes + [f.gives]) - {"i32", "i64", "f32", "void"}:', "if False:", "plant", 400),
    ("a C function may stand twice in a unit", TEXT, "old.unit is not u and ", "", "plant", 400),
    ("a C function on an AVR", TEXT, '(f.sort == "extern" if self.avr else f.trap) or', "not self.avr and f.trap or", "plant", 400),
    ("a level that the chip does not have", TEXT, "int(l.more) not in range(self.level, 256, self.level)", "not 1 <= int(l.more) <= 255", "plant", 400),
    ("every chip has four bits of priority", TEXT, "1 << 8 - int(bits or 0)", "16 if bits else 256", "plant", 700),
    ("a timed store on an Arm", TEXT, '(l.op == "entry_sp" if self.avr else l.within)', '(l.op == "entry_sp" and self.avr)', "plant", 400),
    ("a timed store below any store", TEXT, '(l.above.op, l.above.more) == ("store", "volatile")', 'l.above.op == "store"', "plant", 700),
    ("a wait is looked for in the called function only", TEXT, ' or l.op == "call" and self.opens(self.all[l.more]) for b', " for b", "walk", 6000),
    ("two tables of interrupts", TEXT, ' and not any(y.vectors for y in self.sort("item") if y is not x)', "", "table", 600),
    ("the handler of a fault may return", TEXT, "(self.avr or k > 5 or f.noreturn)", "True", "table", 600),
    ("nothing stands where a trap arrives", TEXT, ' and entries[3:] and entries[3][:4] == "addr"', "", "table", 600),
    ("a trap of an AVR goes nowhere", TEXT, 'any(f.trap for f in self.sort("fn")) if self.avr', "True if self.avr", "table", 600),
    ("a table that is not aligned", TEXT, " and x.align >= max(128, self.size(x))", "", "table", 600),
    ("entry_sp stands anywhere in a handler", TEXT, "l is f.blocks[0].lines[0]", "True", "walk", 4000),
    ("a timed store needs nothing above it", TEXT, "if l.within is not None and not", "if False and not", "plant", 400),
    ("an address reaches the item behind its own", RUN, "or of not in (None, -low if whole else low) ", "", "memory", 1500),
    ("a volatile access behind the end of an item is one of a register", RUN, " or of is not None", "", "memory", 1500),
    ("a slot outlives its call", RUN, "        self.memory = [m for m in self.memory if m not in frame.slots]\n", "", "slots", 1500),
    ("slots outlive a moved stack", RUN, '            self.memory = [m for m in self.memory if m.kind != "slot"]', "            pass", "slots", 1500),
    ("a handler reaches the slots of the context below", RUN, " or m.context is not self.contexts[-1])", ")", "slots", 3000),
    ("a volatile line reaches a slot", RUN, '(how != "plain" or m.context', "(m.context", "slots", 1500),
    ("a slot begins with zeros", RUN, "bytes=bytearray(size), known=bytearray(size)", "bytes=bytearray(size), known=bytearray(b'\\1' * size)", "slots", 1500),
    ("a volatile access to a slot that is gone is one of a register", RUN, " or self.first_slot <= at < self.next_slot", "", "slots", 3000),
    ("an item that lies well by chance is good enough", RUN, "(at % n or hit and odd)", "at % n", "memory", 1500),
    ("the start of an AVR begins with interrupts open", TEXT, "self.avr and (f.handler or f in self.places(0, 0))", "self.avr and f.handler", "start", 600),
    ("a unit startup without a table", TEXT, 'if u.name == "startup" and not any(', "if False and not any(", "start", 600),
    ("a trap in the panic path", TEXT, 'if l.op == "trap" and f.name in panic', 'if False and f.name in panic', "start", 600),
    ("a trap in what the panic path calls", TEXT, "panic += [c for c in calls.get(n, []) if c not in panic]", "pass", "start", 600),
    ("a trap below a call is a trap in the panic path too", TEXT, " and not (l.above and l.above.op == \"call\" and self.all[l.above.more].noreturn):\n                yield where, f\"line {l.no}: `trap` in", ":\n                yield where, f\"line {l.no}: `trap` in", "start", 600),
    ("the handler of a fault may use the stack", TEXT, "f in self.places(2, 6) and not self.avr or", "False or", "start", 600),
    ("a handler may call above its sp_set", TEXT, 'f.slots or l.op == "call" or max(', "f.slots or max(", "start", 1500),
    ("a fifth value above an sp_set", TEXT, "(l.before, l.after)) > 4", "(l.before, l.after)) > 5", "start", 1500),
    ("an i64 is one value above an sp_set", TEXT, "1 + (f.types[v] == \"i64\")", "1", "start", 3000),
    ("the stack of an Arm ends anywhere", RUN, 'if l.op == "sp_set" and not self.b.avr and a[0] % 8:', "if False:", "slots", 3000),
    ("in the start an address leads from item to item", RUN, "-low if whole else low)", "-low if whole else low) and self.contexts[-1].frames[-1].f.unit.name != 'startup'", "areas", 600),
    ("two functions that a trap enters", TEXT, ' or f.trap and [g.trap for g in self.sort("fn")].count(True) > 1', "", "plant", 700),
    ("a start that wants a number", TEXT, "not (f.handler or f.takes)", "not f.handler", "table", 600),
    ("a timed store within 0 cycles", READ, "within (?P<n>[1-9][0-9]*)", "within (?P<n>[0-9]+)", "plant", 700),
]


def main():
    first, last = (int(x) for x in sys.argv[1:3]) if len(sys.argv) > 2 else (1, len(WRONG))
    names, missed = {SUMS: "low_level_sums.txt", TEXT: "low_level.txt", RUN: "low_level_run.txt"}, 0
    checked = names
    names = {**names, READ: None}
    for k, (name, file, old, new, part, size) in list(enumerate(WRONG, 1))[first - 1:last]:
        with tempfile.TemporaryDirectory() as d:
            for f in names:
                shutil.copy(os.path.join(HERE, f), d)
            source = open(os.path.join(HERE, file), encoding="utf-8").read()
            assert source.count(old) == 1, (name, source.count(old))
            open(os.path.join(d, file), "w", encoding="utf-8").write(source.replace(old, new))
            out = subprocess.run([sys.executable, "-I", os.path.join(HERE, "low_level_attack.py"), str(100 + k), str(size), part, "--in", d], capture_output=True, text=True)
            found = re.findall(r"(\d+) differ", out.stdout)
            seen = 0
            for f in checked:
                check = subprocess.run([sys.executable, "-I", os.path.join(d, f), "--check", os.path.join(HERE, names[f])], capture_output=True, text=True).stdout
                seen += int((re.findall(r"(\d+) differ", check) or [0])[-1])
        good = found and int(found[-1]) > 0 and seen >= 5
        missed += not good
        print(f"{k:2} {name}: {part} {found[-1] if found else out.stderr[-300:]}, vectors {seen}{'' if good else '   <--- NOT ENOUGH'}", flush=True)
    print(f"{last - first + 1} wrong versions, {missed} not found or not seen five times")
    sys.exit(missed > 0)


if __name__ == "__main__":
    main()
