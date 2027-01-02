#!/usr/bin/env python3
"""Reference for pages 23 and 23b of quartzite 1.0: reads the low-level form and refuses what breaks a rule. Python 3, standard library only; needs
low_level_text.py and low_level_sums.py beside it. What an accepted text does when it runs is in low_level_run.py.

usage: python3 -I low_level.py [--long] <file>  prints the answer for every case of the file, --long with block and reason
       python3 -I low_level.py --check <file>   compares the answers with those in the file

A case is a line `case <name>`, the text of all units of a build, and the answer. A remark begins with `#`.
  = accepted
  = refused <name> @<function or item>      the first rule in the table of 23.8 that is broken, and the first place in the text that
                                            breaks it; for `text` it is line_<n>, for units with one name, two first lines or no table unit_<name>
"""
import importlib.util
import os
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("low_level_text", os.path.join(os.path.dirname(os.path.abspath(__file__)), "low_level_text.py"))
text = importlib.util.module_from_spec(spec)
spec.loader.exec_module(text)
sums, Record, BITS, LETTERS, Reader, Refused = text.sums, text.Record, text.BITS, text.LETTERS, text.Reader, text.Refused


# ---- 23.8: what is refused, in the order of its table

class Build:
    def __init__(self, lines):
        self.units, self.all = Reader(lines).units, {}
        self.core, _, bits = self.units[0].core.partition(" priority_bits ")
        self.level = 1 << 8 - int(bits or 0)                              # a core has as many levels as its bits can tell apart
        self.avr, self.address = self.core == "avr", "i16" if self.core == "avr" else "i32"
        order = {x.name: i for i, x in enumerate(x for u in reversed(self.units) for x in reversed(u.all))}
        for rule in "name item flow value type core call slot mask stack window".split():
            broken = list(getattr(self, "no_" + rule)())
            if broken:                                                   # the first one in the order of the text
                raise Refused(rule, *max(broken, key=lambda b: order.get(b[0].split(" ")[0][1:], len(order))))

    def sort(self, sort):
        return [x for x in self.all.values() if x.sort == sort]

    def lines(self):
        for f in self.sort("fn"):
            for k, b in enumerate(f.blocks):
                for l in b.lines:
                    yield f, l, f"@{f.name} b{k}"

    def no_name(self):
        for u in self.units:
            if [x.name for x in self.units].count(u.name) > 1:
                yield "unit_" + u.name, "two units have this name"
            for x in u.all:
                old = self.all.get(x.name)
                same = old and old.sort == x.sort == "extern" and old.unit is not u and (old.takes, old.gives) == (x.takes, x.gives)
                if x.name[:5] == "__lk." or old and not same:
                    yield "@" + x.name, "the name is given twice, or belongs to the linker"
                self.all[x.name] = x
        yield from (("@" + x.name, f"nothing has the name in `{i}`") for x in self.sort("item") for i in x.init
                    if i[:4] == "addr" and not self.known(i[6:], x.unit))
        for f, l, where in self.lines():
            if l.op in ("addr", "call") and not self.known(l.more, f.unit):
                yield where, f"nothing has the name @{l.more}"
        yield from (("@" + f.name, f"there is no area {b.bound[0]}") for f in self.sort("fn") for b in f.blocks
                    if isinstance(b.bound, tuple) and not self.known(f"__lk.{b.bound[0]}.lo", self.units[0], True))

    def known(self, name, unit, start=False):
        """is something given under this name; the linker gives the ends of the areas that items lie in, to the unit `startup` alone"""
        areas = {area(x) + "." + x.kind for x in self.sort("item")} | {"stack"}
        name, end = name.split(" + ")[0], re.fullmatch(r"__lk\.(.+)\.(lo|hi|load)", name.split(" + ")[0])
        return name in self.all or (start or unit.name == "startup") and end and end[1] in areas and (end[2] != "load" or end[1][-5:] == ".data")

    def size(self, x):
        """in bytes; an address has the size of an address, a jump in the table of an AVR has 4"""
        return sum((4 if x.vectors else BITS[self.address] // 8) if i[:4] == "addr" else int(i[5:]) if i[:4] == "zero" else len(i) // 2 for i in x.init)

    def inside(self, text):
        name, _, off = text.partition(" + ")
        x = self.all.get(name)
        return x is None or x.sort == "item" and int(off or 0) <= self.size(x)

    def entries(self, x):
        return [i for i in x.init for _ in range(int(i[5:]) // 4 if i[:4] == "zero" else 1)]

    def places(self, first, last):
        """the functions at these places of the table; on an Arm the start is at 1 and the faults are at 2 to 6, on an AVR the start is at 0"""
        found = [self.all.get(i[6:]) for x in self.sort("item") if x.vectors for i in self.entries(x)[first:last + 1]]
        return [f for f in found if f and f.sort == "fn"]

    def table(self, x):
        """behind the start lie five places for faults; a `trap` goes to the second of them, on an AVR to the function with this mark"""
        entries = self.entries(x)
        good = (x.kind, x.unit.name) == ("rodata", "startup") and not any(y.vectors for y in self.sort("item") if y is not x) and \
            all(i[:4] == "addr" or i[:4] == "zero" and int(i[5:]) % 4 == 0 for i in x.init) and (any(f.trap for f in self.sort("fn")) if self.avr else
            entries[0] == "addr @__lk.stack.hi" and entries[3:] and entries[3][:4] == "addr" and x.align >= max(128, self.size(x)))
        for k, (i, f) in enumerate((i, self.all.get(i[6:])) for i in entries[not self.avr:]):
            f = f if f and f.sort == "fn" else Record(noreturn=None, handler=False)
            good = good and (f.noreturn and not (f.handler or f.takes) if k == 0 else f.handler and (self.avr or k > 5 or f.noreturn) or not self.avr and i[:4] == "zero")
        return good

    def no_item(self):
        yield from (("unit_" + u.name, "it has no table of interrupts") for u in self.units if u.name == "startup" and not any(x.vectors for x in self.sort("item")))
        for x in self.sort("item"):
            if x.align & x.align - 1 or x.align == 0:
                yield "@" + x.name, "the alignment is no power of two"
            if x.kind in ("bss", "retained") and (len(x.init) > 1 or x.init[0][:4] != "zero"):
                yield "@" + x.name, f"{x.kind} is one `zero`"
            if x.vectors and not self.table(x):
                yield "@" + x.name, "this is no table of interrupts"
            for i in x.init:
                if i[:4] == "addr" and not x.vectors and not self.inside(i[6:]):
                    yield "@" + x.name, f"`{i}` is no byte of an item"
        for _, l, where in self.lines():
            if l.op == "addr" and not self.inside(l.more):
                yield where, f"@{l.more} is no byte of an item"

    def no_flow(self):
        for f in self.sort("fn"):
            n, ways = range(len(f.blocks)), [[t for t, _ in b.lines[-1].to if t < len(f.blocks)] for b in f.blocks]
            seen, dom = reach(ways, 0) | {0}, [{0}] + [set(n)] * len(n[1:])      # dom[k]: the blocks that every way from b0 to b<k> passes
            for _ in n:
                for k in n[1:]:
                    dom[k] = {k} | set(n).intersection(*[dom[u] for u in seen if k in ways[u]])
            f.back = {(u, t) for u in seen for t in ways[u] if t in dom[u]}
            rest = [[t for t in ways[u] if (u, t) not in f.back] for u in n]
            for k, b in enumerate(f.blocks):
                head = any(t == k for _, t in f.back)
                for bad, why in ((k not in seen, "nothing reaches it"), (k == 0 and b.params, "b0 has parameters"), (0 in ways[k], "it jumps to b0"),
                                 (len(ways[k]) < len(b.lines[-1].to), "it jumps to a block that is not there"),
                                 (k in reach(rest, k), "it is in a loop with two ways in"), (head and b.bound is None, "a loop without a bound"),
                                 (b.bound is not None and not head, "a bound, and no loop goes back to it"),
                                 (b.bound == "unbounded" and not f.noreturn, "`unbounded` in a function that returns"),
                                 (isinstance(b.bound, tuple) and f.unit.name != "startup", "the size of an area outside of `startup`")):
                    if bad:
                        yield f"@{f.name} b{k}", why

    def states(self, f):
        """into each line what holds before it on every way there: the values given, those given since the last `sp_set`, the list of masks, and
        whether there was an `sp_set`; then from below the values that are needed before and after it"""
        first = {v for v, _ in f.params}
        start, work = {0: (first, first, ((None, "all"),) if f.closed else (), False)}, [0]
        while work:
            k = work.pop()
            have, kept, masks, moved = start[k]
            new = {v for v, _ in f.blocks[k].params}
            for l in f.blocks[k].lines:
                have, kept = have | new, kept | new
                l.have, l.kept, l.masks, l.moved, moved = have, kept, masks, moved, moved or l.op == "sp_set"
                new, kept = {l.res}, set() if l.op == "sp_set" else kept
                if masks != "other" and l.op in ("mask_raise", "mask_restore", "mask_open", "wait_open"):
                    masks = masks + ((l.res, l.more),) if l.op == "mask_raise" else masks[:-1] if l.op == "mask_restore" else ()
            for t, _ in f.blocks[k].lines[-1].to:
                old = start.get(t)
                now = (old[0] & have, old[1] & kept, masks if masks == old[2] else "other", old[3] and moved) if old else (have, kept, masks, moved)
                if now != old:
                    start[t] = now
                    work.append(t)
        need, old = [set() for _ in f.blocks], None
        while need != old:
            old = list(need)
            for k, b in enumerate(f.blocks):
                live = set().union(*[need[t] - {v for v, _ in f.blocks[t].params} for t, _ in b.lines[-1].to])
                for l in reversed(b.lines):
                    l.after, live = live | {l.res} - {None}, live - {l.res} | set(l.uses)
                    l.before = live
                need[k] = live

    def no_value(self):
        for f in self.sort("fn"):
            f.closed = self.avr and (f.handler or f in self.places(0, 0))      # the core has raised `all` when it begins
            self.states(f)
        for f, l, where in self.lines():
            for v in l.uses:
                if v not in l.have:
                    yield where, f"v{v} is not given on every way to line {l.no}"

    def no_type(self):
        for f in self.sort("extern") + self.sort("fn"):
            params = [p for b in f.blocks for p in b.params]
            f.types = dict(f.params + params + [(l.res, l.ty) for b in f.blocks for l in b.lines])
            if "mask" in f.takes + [f.gives] + [t for _, t in params]:
                yield "@" + f.name, "a mask is no parameter and no result"
            if f.sort == "extern" and set(f.takes + [f.gives]) - {"i32", "i64", "f32", "void"}:
                yield "@" + f.name, "a C function takes and gives `i32`, `i64` and `f32`"
            if (f.handler or f.trap) and (f.takes, f.gives) != (["i16"] * f.trap, "void") or f.trap and not f.noreturn:
                yield "@" + f.name, "a handler takes and gives nothing; a `trap` function takes an `i16` and is `noreturn`"
        for f, l, where in self.lines():
            if not self.fits(f, l):
                yield where, f"line {l.no}: `{l.op}` does not have these types"

    def fits(self, f, l):
        got = [f.types[v] for v in l.args]
        if l.types == ["last"]:
            good = {"jump": True, "br": got == ["i1"], "ret": (got or ["void"]) == [f.gives], "trap": int(l.more or 0) < 65536}[l.op]
            return good and all([t for _, t in f.blocks[b].params] == [f.types[v] for v in a] for b, a in l.to)
        if l.types == ["call"]:
            g = self.all.get(l.more)
            return g is not None and g.sort != "item" and (got, l.ty or "void") == (g.takes, g.gives)
        got += [l.ty] * (l.ty is not None)
        if not any(len(got) == len(t.replace(" ", "")) and self.same(t.replace(" ", ""), got) for t in l.types):
            return False
        if l.op in ("zext", "sext", "trunc"):
            return BITS[got[0]] > BITS[got[1]] if l.op == "trunc" else BITS[got[0]] < BITS[got[1]]
        return l.op != "iconst" or int(l.more, 0) < 1 << BITS[l.ty]

    def same(self, letters, types):
        """every type is one of those that its letter stands for, and equal letters stand for one type"""
        one = {}
        return all(t in {**LETTERS, "p": [self.address]}[c] and one.setdefault(c, t) == t for c, t in zip(letters, types))

    def no_core(self):
        yield from (("unit_" + u.name, "another core than the first unit") for u in self.units if u.core != self.units[0].core)
        for f in self.sort("extern") + self.sort("fn"):
            if "f32" in f.takes + [f.gives] + list(f.types.values()) and self.core != "thumbv7em":
                yield "@" + f.name, "`f32` on a core without a floating point unit"
            if (f.sort == "extern" if self.avr else f.trap) or f.trap and [g.trap for g in self.sort("fn")].count(True) > 1:
                yield "@" + f.name, "a C function on an AVR; a `trap` function on an Arm, or two of them"
            if any(a not in ((1,) if self.avr else (1, 2, 4, 8)) for _, a in f.slots):
                yield "@" + f.name, "the alignment of a slot"
        for f, l, where in self.lines():
            if l.more == "volatile" and self.avr and (l.ty or f.types[l.args[-1]]) != "i8" or l.op == "core" and (self.core, l.more) != ("avr", "wdr") or \
                    l.op == "mask_raise" and l.more != "all" and int(l.more) not in range(self.level, 256, self.level) or \
                    (l.op == "entry_sp" if self.avr else l.within):
                yield where, f"line {l.no}: {self.core} has no instruction for this"

    def no_call(self):
        calls = {f.name: [l.more for b in f.blocks for l in b.lines if l.op == "call"] for f in self.sort("fn")}
        names = list(calls)
        for f in self.sort("fn"):
            ways = [[names.index(c) for c in calls[n] if c in calls] for n in names]
            if names.index(f.name) in reach(ways, names.index(f.name)):
                yield "@" + f.name, "it calls itself, or something that it calls does"
        panic = [f.name for f in self.places(2, 6) * (not self.avr) + [f for f in self.sort("fn") if f.trap]]
        for n in panic:                                                  # with all that they call
            panic += [c for c in calls.get(n, []) if c not in panic]
        for f, l, where in self.lines():
            g = self.all.get(l.more) if l.op == "call" else None
            if g and (g.handler or g.trap):
                yield where, f"line {l.no}: a call of a handler, or of the function that `trap` enters"
            if l.above and l.above.op == "call" and self.all[l.above.more].noreturn and l.op != "trap":
                yield where, f"line {l.no}: no `trap` below the call of a `noreturn` function"
            if l.op == "ret" and f.noreturn:
                yield where, "`ret` in a `noreturn` function"
            if l.op == "trap" and f.name in panic and not (l.above and l.above.op == "call" and self.all[l.above.more].noreturn):
                yield where, f"line {l.no}: `trap` in the panic path"

    def no_slot(self):
        for f in self.sort("fn"):
            held, old = {l.res for b in f.blocks for l in b.lines if l.op == "slot_addr"}, None      # the values that hold an address of a slot
            while held != old:
                old = set(held)
                for l in (l for b in f.blocks for l in b.lines):
                    held |= {l.res} if l.op in ("add", "sub", "select") and set(l.args) & held else set()
                    held |= {v for b, a in l.to for (v, _), given in zip(f.blocks[b].params, a) if given in held}
            f.held = held
        for f, l, where in self.lines():
            free = l.args if l.op in ("add", "sub", "call") else l.args[1:] if l.op == "select" else l.args[:1] if l.more == "plain" else []
            if l.op == "slot_addr" and int(l.more) >= len(f.slots):
                yield where, f"line {l.no}: no slot s{l.more}"
            if len([v for v in l.args if v in f.held]) > len([v for v in free if v in f.held]):
                yield where, f"line {l.no}: the address of a slot"

    def opens(self, f):
        return any(l.op in ("wait", "wait_open", "mask_open") or l.op == "call" and self.opens(self.all[l.more]) for b in f.blocks for l in b.lines)

    def no_mask(self):
        for f, l, where in self.lines():
            masks = l.masks
            words, end = [w for _, w in masks] if masks != "other" else None, ["all"] if f.closed else []
            up = " and ".join(f"v{v}" if v is not None else "the mask of the core" for v, _ in masks) + " is still up" if words else "no mask is up"
            if masks == "other":
                yield where, f"other masks are up on other ways to line {l.no}"
            elif l.op == "mask_restore" and (not masks or masks[-1][0] != l.args[0]):
                yield where, f"v{l.args[0]} is not the last mask that is up at line {l.no}"
            elif l.op in ("mask_open", "wait_open") and words != ["all"] or l.op == "ret" and words != end or \
                    l.op == "wait" and words and (self.avr or words != ["all"]):
                yield where, f"{up} at the `{l.op}`"
            elif l.op == "call" and words and self.opens(self.all[l.more]):
                yield where, f"{up} at the call of @{l.more}, which opens the mask or waits"

    def no_stack(self):
        for f, l, where in self.lines():
            if f.handler and (f in self.places(2, 6) and not self.avr or any(k.op == "sp_set" for b in f.blocks for k in b.lines)) and not l.moved:
                if f.slots or l.op == "call" or max(sum(1 + (f.types[v] == "i64") for v in live) for live in (l.before, l.after)) > 4:
                    yield where, f"line {l.no}: a slot, a call or a fifth value above the `sp_set` of this handler"
        for f, l, where in self.lines():
            if l.op == "sp_set" and (f.slots or not f.noreturn):
                yield where, f"line {l.no}: `sp_set` in a function that has slots or returns"
            if l.op == "entry_sp" and not (f.handler and l is f.blocks[0].lines[0]):
                yield where, f"line {l.no}: `entry_sp` is not the first line of a handler"
            for v in l.uses:
                if v not in l.kept:
                    yield where, f"line {l.no}: v{v} is from above a `sp_set`"

    def no_window(self):
        for f, l, where in self.lines():
            if l.within is not None and not (l.above and (l.above.op, l.above.more) == ("store", "volatile") and "all" in [w for _, w in l.masks]):
                yield where, f"line {l.no}: `within` without a volatile store above it, or without `all`"


def area(x):
    """the name of the area of an item in the names of the linker"""
    return x.area if x.area != "default" else "flash" if x.kind == "rodata" else "ram"


def reach(ways, k):
    """the numbers that some way of one step or more leads to"""
    seen, new = set(), [k]
    while new:
        for t in set(ways[new.pop()]) - seen:
            seen.add(t)
            new.append(t)
    return seen


def answer(lines, long=False):
    try:
        return Build(lines) and "accepted"
    except Refused as r:
        return r.long if long else r.short


def main():
    sums.report([(name, [answer(units, "--long" in sys.argv)], want) for name, units, _, want in sums.cases(sums.text(__doc__))])


if __name__ == "__main__":
    main()
