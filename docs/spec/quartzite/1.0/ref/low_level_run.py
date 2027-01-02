#!/usr/bin/env python3
"""Reference for pages 23, 23a and 23b of quartzite 1.0: what a program in the low-level form does when it runs. Python 3, standard library
only; needs low_level.py, low_level_text.py and low_level_sums.py beside it.

usage: python3 -I low_level_run.py <file>           prints what every case of the file gives
       python3 -I low_level_run.py --check <file>   compares that with the results in the file

A case is a line `case <name>`, the text of all units, the lines of a run and its results:
  > run @f(1, 2)              the context below all others: a function and its arguments
  > answer 1, 2               what the next loads of registers and the next calls of C functions give
  > set @x+4 i16 7            memory before the run; without it `data` has its bytes, `bss` and `retained` are 0
  > reset                     `data` and `bss` hold nothing before the run
  > at 3 interrupt @h 64      before line 3 of the run, from 0 and over all contexts, this handler wants to run; its number is the one
                              that the core has in a register (23b.2), on an AVR the place in the table
  > at 3 fault @h             or a fault comes, whose handler never returns
  > at 3 store @x+4 i16 7     a transfer writes; `load @x+4 i16`: it reads
  > c store 0+4 i32 7, load 1 i16    what the next call of a C function does, one access for each line of the run, before it returns: here a
                              store 4 bytes behind the address in its argument 0, then a load where argument 1 points. Without it: nothing
  = store @x i32 7            a border, in the order of the run; calls of functions of the program are not shown
  = enter @h                  a handler begins; `leave @h`: it has ended; `transfer load @x i16 7`: a transfer has read this
  = end ret 7                 or `end trap #7`, `end broken <promise>`, `end no answer`, `end asleep` when nothing is left that could wake it,
                              `end too long` after 100,000 lines
Numbers are written like those of `iconst`, an `f32` by its bits; a remark begins with `#`. The linker takes other addresses than this. What
waited behind a mask comes at once when the mask goes; a chip may let it in some lines later (23.6).
"""
import importlib.util
import os
import re
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("low_level", os.path.join(os.path.dirname(os.path.abspath(__file__)), "low_level.py"))
low_level = importlib.util.module_from_spec(spec)
spec.loader.exec_module(low_level)
sums, Record, BITS = low_level.sums, low_level.Record, low_level.BITS
show, value = sums.show, sums.value


# ---- 23.5 to 23.8: a run

BORDERS = ("call", "ret", "trap", "mask_raise", "mask_restore", "mask_open", "wait", "wait_open", "barrier", "sp_set", "core")


class End(Exception):
    pass


class Address(int):
    """a number that was made from the address of an item or a slot: it reaches this one only. `of` is where this one begins"""

    def __new__(cls, number, of):
        self = int.__new__(cls, number)
        self.of = of
        return self


class Run:
    def __init__(self, build, script):
        self.b, self.out, self.contexts, self.pending, self.answers, self.script, self.foreign = build, [], [], [], [], [], []
        self.now, self.all, self.level = 0, False, 0
        self.first_slot = self.next_slot = 0x8000 if build.avr else 0x10000000
        self.link()
        for line in script:
            word, _, rest = line.partition(" ")
            if word == "run":
                name, args = re.fullmatch(r"@(\S+)\((.*)\)", rest).groups()
                first = build.all[name], [value(a, t) for a, t in zip(args.split(", "), build.all[name].takes)], 256
            elif word == "answer":
                self.answers += [value(a) for a in rest.split(", ")]
            elif word == "c":
                self.foreign.append([a.split(" ") for a in rest.split(", ")])
            elif word == "set":
                at, ty, v = rest.split(" ")
                self.access("set", self.address(at), ty, value(v, ty))
            elif word == "reset":
                for m in self.memory:
                    m.known = bytearray(len(m.bytes)) if m.kind in ("data", "bss") else m.known
            else:
                when, what, *more = rest.split(" ")
                self.script.append((int(when), what, more))
        self.script.sort(key=lambda s: s[0])
        self.enter(*first)

    def go(self):
        try:
            for _ in range(100000):
                self.arrive()
                while p := self.comes():
                    self.pending.remove(p)
                    self.out.append(f"enter @{p.f.name}")
                    self.enter(p.f, [], p.number)
                self.step()
                self.now += 1
            raise End("too long")
        except End as e:
            return self.out + [f"end {e}"]

    # -- memory: areas, and in them the items. `how` is plain, const, volatile, transfer, or set for what stands there before the run

    def link(self):
        """rodata lies in flash, all else in RAM; what has one kind and one area lies together, in the order of the text. On an AVR no number is
        an address in both"""
        free, word = ({"flash": 0x4000, "ram": 0x300}, 2) if self.b.avr else ({"flash": 0x08000000, "ram": 0x20001000}, 4)
        self.at, self.memory, groups = {"__lk.stack.lo": free["ram"] - 0x200, "__lk.stack.hi": free["ram"]}, [], {}
        for x in self.b.sort("item"):
            groups.setdefault((low_level.area(x), x.kind), []).append(x)
        for (area, kind), items in groups.items():
            lies, name = "flash" if kind == "rodata" else "ram", f"__lk.{area}.{kind}."
            at = self.at[name + "lo"] = free[lies] + 15 & -16
            for x in items:
                self.at[x.name] = at + x.align - 1 & -x.align
                at = self.at[x.name] + self.b.size(x)
            free[lies] = self.at[name + "hi"] = at + word - 1 & -word
            if kind == "data":                                           # flash holds a copy, for the start
                self.at[name + "load"] = free["flash"] + 15 & -16
                free["flash"] = self.at[name + "load"] + self.at[name + "hi"] - self.at[name + "lo"]
        for (area, kind), items in groups.items():
            low, high = (self.at[f"__lk.{area}.{kind}.{end}"] for end in ("lo", "hi"))
            m = Record(low=low, bytes=bytearray(high - low), known=bytearray(b"\1") * (high - low), kind=kind, parts=[])
            for x in items:
                at = self.at[x.name]
                m.bytes[at - low:at - low + self.b.size(x)] = b"".join(self.piece(i, 4 if x.vectors else word) for i in x.init)
                m.parts.append((at, at + self.b.size(x), x.name, x.align))
            self.memory.append(m)
            if kind == "data":
                load = self.at[f"__lk.{area}.data.load"]
                self.memory.append(Record(low=load, bytes=m.bytes[:], known=m.known[:], kind="rodata", parts=[(load, load + high - low, None, word)]))

    def piece(self, i, word):
        f = self.b.all.get(i[6:])
        if i[:4] == "addr":                                              # the address of a function is no more than a mark here
            return (self.address(i[6:]) if not f or f.sort != "fn" else 16 * self.b.sort("fn").index(f) + 1).to_bytes(word, "little")
        return bytes(int(i[5:])) if i[:4] == "zero" else bytes.fromhex(i)

    def address(self, text):
        name, _, off = text.lstrip("@").replace(" ", "").partition("+")
        return self.at[name] + int(off or 0)

    def origin(self, name):
        """where the item of this name begins; for a name of the linker the beginning of its area, less than 0; for the stack nothing"""
        if name[:5] != "__lk.":
            return self.at[name]
        return None if name[:11] == "__lk.stack." else -self.at[name if name[-5:] == ".load" else name.rsplit(".", 1)[0] + ".lo"]

    def text(self, at):
        for low, high, name, _ in (part for m in self.memory for part in m.parts if not (self.b.avr and m.kind == "rodata")):
            if name and low <= at < high:
                return f"@{name}" + (f"+{at - low}" if at > low else "")
        return hex(at)

    def place(self, how, at, ty, writes):
        """where an access goes: an area and the offset in it, or None for a register"""
        n, hit = BITS[ty] // 8, None
        of = getattr(at, "of", None)
        whole = of is not None and of < 0                                # made from a name of the linker: it reaches one whole area
        for m in self.memory:
            for low, high, _, align in [(m.low, m.low + len(m.bytes), None, 16)] if whole else m.parts:
                if low < at + n and at < high and (not self.b.avr or (m.kind == "rodata") == (how == "const")):       # an AVR has two spaces
                    if low > at or at + n > high or of not in (None, -low if whole else low) or m.kind == "rodata" and writes or m.kind != "rodata" and how == "const" or \
                            m.kind == "slot" and (how != "plain" or m.context is not self.contexts[-1]):
                        raise End("broken inside")
                    hit, odd = m, align % n
        if hit is None and (how != "volatile" or of is not None or self.first_slot <= at < self.next_slot):
            raise End("broken inside")
        if (at % n or hit and odd) and not self.b.avr:                 # the linker may take any address that the alignment allows
            raise End("broken aligned")
        if hit is None:
            return None, 0
        off = at - hit.low
        if writes:
            hit.known[off:off + n] = b"\1" * n
        elif not all(hit.known[off:off + n]):
            raise End("broken written")
        if hit.kind == "retained" and writes and how == "plain":         # a reset can come at any moment, and the next run reads this
            raise End("broken race")
        if how != "const":
            self.touch(how, set(range(at, at + n)), writes)
        return hit, off

    def touch(self, how, span, writes):
        """a race: these bytes and a plain line of a stretch in which another context stands, or a plain line and what came in its stretch"""
        for c in self.contexts:
            own = c is self.contexts[-1] and how != "transfer"
            if own and how != "plain":
                continue
            if any(span & s and (writes or w) for s, w in (c.others if own else c.plain)):
                raise End("broken race")
            (c.plain if own else c.others).append((span, writes))

    def access(self, how, at, ty, v=None):
        """a load, or a store of v"""
        m, off, n, word = *self.place(how, at, ty, v is not None), BITS[ty] // 8, "load" if v is None else "store"
        if word == "load":
            v = int.from_bytes(m.bytes[off:off + n], "little") if m else self.answer(ty)
        elif m:
            m.bytes[off:off + n] = v.to_bytes(n, "little")
        if how in ("volatile", "transfer"):
            self.out.append(f"{'transfer ' * (how == 'transfer')}{word} {self.text(at)} {ty} {show(v, ty)}")
        return v

    def answer(self, ty):
        if not self.answers:
            raise End("no answer")
        return self.answers.pop(0) & (1 << BITS[ty]) - 1

    # -- contexts, and what comes between two lines

    def enter(self, f, args, number):
        self.contexts.append(Record(number=number, frames=[], plain=[], others=[]))
        self.all = self.all or f.closed
        self.begin(f, args, None)

    def begin(self, f, args, res):
        slots = []
        for size, align in f.slots:                                          # each call has new addresses, so an old one is never good again
            slots.append(Record(low=self.next_slot, bytes=bytearray(size), known=bytearray(size), kind="slot", context=self.contexts[-1],
                                parts=[(self.next_slot, self.next_slot + size, None, align)]))
            self.next_slot += size + 15 & -8                             # and nobody gets from one into the next
        self.memory += slots
        self.contexts[-1].frames.append(Record(f=f, k=0, i=0, v=dict(zip([v for v, _ in f.params], args)), slots=slots, turns={}, res=res))

    def leave(self, c, frame, result):
        c.frames.pop()
        self.memory = [m for m in self.memory if m not in frame.slots]
        if c.frames:
            c.frames[-1].v[frame.res] = result
        elif len(self.contexts) == 1:
            raise End("ret" + ("" if result is None else " " + show(result, frame.f.gives)))
        else:
            self.contexts.pop()
            self.out.append(f"leave @{frame.f.name}")
            self.all = self.all and not self.b.avr

    def arrive(self):
        while self.script and self.script[0][0] <= self.now:
            _, what, more = self.script.pop(0)
            if what in ("interrupt", "fault"):
                if what == "fault" and not self.b.all[more[0][1:]].noreturn:
                    sys.exit(f"{more[0]} returns, so it is no handler of a fault")
                self.pending.append(Record(f=self.b.all[more[0][1:]], number=int(more[1]) if what == "interrupt" else -1))
            else:
                self.access("transfer", self.address(more[0]), more[1], value(more[2], more[1]) if what == "store" else None)

    def comes(self, asleep=False):
        """the interrupt or fault that the core takes now, or that ends its sleep; a fault has the number -1 and comes through every mask"""
        top = self.contexts[-1].number
        for p in sorted(self.pending, key=lambda p: p.number):
            if (p.number < top or self.b.avr) and (p.number < 0 or (asleep or not self.all) and (self.level == 0 or p.number < self.level)):
                return p

    def step(self):
        c, frame = self.contexts[-1], self.contexts[-1].frames[-1]
        if frame.f.sort == "extern":
            return self.c_line(c, frame)
        l = frame.f.blocks[frame.k].lines[frame.i]
        frame.i += 1
        a, r, border = [frame.v[v] for v in l.args], None, l.op in BORDERS or l.more == "volatile"
        if border:
            c.plain, c.others = [], []
        if l.op in ("load", "store"):
            r = self.access(l.more, a[0], l.ty or frame.f.types[l.args[1]], *a[1:])
        elif l.op in ("addr", "slot_addr", "iconst", "fconst"):
            of = self.origin(l.more.split(" ")[0]) if l.op == "addr" else frame.slots[int(l.more)].low if l.op == "slot_addr" else None
            r = self.address(l.more) if l.op == "addr" else of if of is not None else value(l.more, l.ty)
            r = r if of is None else Address(r, of)
        elif l.op == "entry_sp":
            r = self.at["__lk.stack.hi"] - 64
        elif l.op in ("jump", "br"):
            self.jump(frame, *l.to[0 if l.op == "jump" or a[0] else 1])
        elif l.op == "trap":
            raise End(f"trap #{l.more}")
        elif l.op == "ret":
            self.leave(c, frame, a[0] if a else None)
        elif l.op == "call":
            g = self.b.all[l.more]
            if g.sort == "fn":
                return self.begin(g, a, l.res)
            self.out.append(f"call @{l.more}({', '.join(show(v, t) for v, t in zip(a, g.takes))})")
            if self.foreign:
                return c.frames.append(Record(f=g, todo=self.foreign.pop(0), args=a, slots=[], res=l.res))
            r = self.answer(l.ty) if l.ty else None
        elif border:
            r = self.mask(l, a)
        else:
            r = sums.calc(l.op, frame.f.types[l.args[-1]], l.ty, a)
            made = [x.of for x in {"add": a, "sub": a, "select": a[1:2] if a[0] else a[2:]}.get(l.op, []) if isinstance(x, Address)]
            r = Address(r, made[0]) if len(made) == 1 else r
        frame.v[l.res] = r

    def c_line(self, c, frame):
        """a C function: plain lines, on what its arguments point to; its return is a border"""
        if not frame.todo:
            c.plain, c.others = [], []
            return self.leave(c, frame, None if frame.f.gives == "void" else self.answer(frame.f.gives))
        word, place, ty, *v = frame.todo.pop(0)
        k, _, off = place.partition("+")
        at = frame.args[int(k)]
        self.access("plain", Address(at + int(off or 0), getattr(at, "of", None)), ty, *[value(x, ty) for x in v])

    def jump(self, frame, k, args):
        b, back = frame.f.blocks[k], (frame.k, k) in frame.f.back
        area, step = b.bound if isinstance(b.bound, tuple) else (None, 1)
        most = b.bound if area is None else (self.at[f"__lk.{area}.hi"] - self.at[f"__lk.{area}.lo"]) // step
        frame.turns[k] = frame.turns.get(k, 0) + 1 if back else 0
        if back and most != "unbounded" and frame.turns[k] > most:
            raise End("broken bound")
        frame.v.update(zip([v for v, _ in b.params], [frame.v[v] for v in args]))
        frame.k, frame.i = k, 0

    def mask(self, l, a):
        if l.op == "sp_set" and not self.b.avr and a[0] % 8:
            raise End("broken aligned")
        self.out.append(l.op + (f" {l.more}" if l.more else f" {show(a[0])}" if l.op == "sp_set" else ""))
        old = self.all, self.level
        if l.op == "mask_raise":
            self.all, self.level = (True, self.level) if l.more == "all" else (self.all, min(int(l.more), self.level or 256))
        elif l.op == "mask_restore":
            self.all, self.level = a[0]
        elif l.op in ("mask_open", "wait_open"):
            self.all = False
        elif l.op == "sp_set":                                           # what lay on the stack is gone
            self.memory = [m for m in self.memory if m.kind != "slot"]
        while l.op in ("wait", "wait_open") and not self.comes(True):
            if not self.script:
                raise End("asleep")
            self.now = max(self.now, self.script[0][0])
            self.arrive()
            self.contexts[-1].others = []                                  # it came while the context slept, not in a stretch
        return old


def answer(units, script):
    try:
        build = low_level.Build(units)
    except low_level.Refused as r:
        return [r.short]
    return Run(build, script).go() if script else ["accepted"]


def main():
    sums.report([(name, answer(units, script), want) for name, units, script, want in sums.cases(sums.text(__doc__))])


if __name__ == "__main__":
    main()
