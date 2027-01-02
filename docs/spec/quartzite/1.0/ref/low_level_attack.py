#!/usr/bin/env python3
"""Attacks low_level.py, low_level_sums.py and low_level_run.py, the references of pages 23 and 23a, with programs that come to the answer
another way.

usage: python3 -I low_level_attack.py <seed> <size> [<part> ..] [--in <directory with other versions of the three files>]

parts, all if none is named; `size` is about the number of random cases of each:
  sums     arithmetic against low_level_ops.c: one full adder bit by bit, and the floating point unit of this machine
  orders   runs with an interrupt or a transfer, events and races against the lines of low_level_orders.c
  levels   which interrupt or fault comes between which lines, against a clock that knows contexts as calls inside calls
  memory   accesses of tasks, handlers, C functions and transfers, against an owner for each byte and a log that is searched for races afterwards
  slots    slots whose addresses are handed on, kept and used later, against calls that know which of their slots are alive
  areas    how often a loop may go back that is bounded by an area, against items that are laid down byte by byte
  walk     what is refused, against a walk through every state that some way through a function can reach
  table    tables of interrupts, against a list of what may stand in each place
  start    the start, the handler of a fault or what a trap enters, and what they call, against every way through them
  plant    correct random programs are accepted and run to their end, and one planted mistake is refused by its name
  grammar  texts with one change, against the grammar of page 23 itself, read from the page
  page     the examples and the messages of pages 23 and 23b
The C programs are built into the directory low_level_build beside the other temporary files, each under the sum of its source.
The numbers on the pages come from the seeds 1 to 7 with the size 20000 for sums; 1 to 10 with 10000 for orders, levels, memory and walk, with
1000 for plant and 5000 for grammar; 1 to 4 with 5000 for areas and table; 1 to 40 with 2500 for slots; and 1 to 10 with 200000 programs for low_level_nest.c."""
import hashlib
import importlib.util
import itertools
import os
import random
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
PAGE = os.path.join(HERE, "..", "23_low_level_form.md")
BITS = {"i1": 1, "i8": 8, "i16": 16, "i32": 32, "i64": 64, "f32": 32}


def load(directory):
    spec = importlib.util.spec_from_file_location("run_under_test", os.path.join(directory, "low_level_run.py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def built(name):
    source = os.path.join(HERE, name + ".c")
    out = os.path.join(tempfile.gettempdir(), "low_level_build", name + "_" + hashlib.sha256(open(source, "rb").read()).hexdigest()[:12])
    if not os.path.exists(out):
        os.makedirs(os.path.dirname(out), exist_ok=True)
        subprocess.run(["gcc", "-O2", "-o", f"{out}.{os.getpid()}", source, "-lm"], check=True)
        os.replace(f"{out}.{os.getpid()}", out)
    return out


def table_of(avr):
    """the shortest table with its functions: lines for the data and for the functions of a unit `startup`"""
    last = ["b0():", "    jump b1()", "b1() unbounded:", "    jump b1()", "}"]
    return ["data @t.vec rodata default vectors align 128 = " + ("addr @t.start" if avr else "addr @__lk.stack.hi, addr @t.start, zero 4, addr @t.fault")], \
        ["fn @t.start() -> void noreturn { ; generated(t)", *last, f"fn @t.fault({'v0: i16' * avr}) -> void noreturn {'trap' if avr else 'handler'} {{ ; generated(t)", *last]


def head(core, bits=4):
    """the first line of a unit"""
    return f"lir 1 {core}" + f" priority_bits {bits}" * (core == "thumbv7em")


class Count:
    """counts the cases of one part and shows the first that differ"""

    def __init__(self, part):
        self.part, self.cases, self.bad = part, 0, 0

    def case(self, good, *what):
        self.cases += 1
        self.bad += not good
        if not good and self.bad <= 2:
            print(f"{self.part}:", *what, sep="\n  ")

    def end(self, more=""):
        print(f"{self.part}: {self.cases} cases, {self.bad} differ{more}", flush=True)
        return self.bad


# ---- sums

CORNER = [0, 1, 2, 0x7fffff, 0x800000, 0x800001, 0xffffff, 0x1000000, 0x1f800000, 0x20000000, 0x33800000, 0x34000000, 0x3effffff, 0x3f000000, 0x3f7fffff,
          0x3f800000, 0x3f800001, 0x40000000, 0x4b000000, 0x4b800000, 0x4effffff, 0x4f000000, 0x4f000001, 0x4f7fffff, 0x4f800000, 0x5f000000, 0x7f7ffffe,
          0x7f7fffff, 0x7f800000, 0x7f800001, 0x7fc00000, 0x7fffffff]
CORNER += [c | 1 << 31 for c in CORNER]


def number(r, w):
    k = r.random()
    if k < .3:
        return r.choice([0, 1, 2, w - 1, w, w + 1, 2 * w, 255, 256, 1 << w - 1, (1 << w - 1) - 1, (1 << w - 1) + 1, (1 << w) - 1, (1 << w) - 2]) % (1 << w)
    return r.getrandbits(w) if k < .6 else r.getrandbits(r.randrange(1, w + 1)) if k < .9 else -r.getrandbits(r.randrange(1, max(2, w))) % (1 << w)


def float32(r):
    k = r.random()
    return (r.choice(CORNER) if k < .25 else r.getrandbits(32) if k < .5 else r.getrandbits(1) << 31 | r.randrange(120, 160) << 23 | r.choice([0, 1, 0x7fffff, r.getrandbits(23)])
            if k < .75 else r.getrandbits(1) << 31 | r.randrange(3) << 23 | r.getrandbits(23))


def sums(m, seed, size):
    r, out = random.Random(seed), []

    def put(op, ty, to, *v):
        out.append("%s %d %d %d %d %d %d" % (op, BITS[ty], BITS[to], *v, *[0] * (3 - len(v)), m.sums.calc(op, ty, to, list(v))))
    two = "add sub mul udiv sdiv urem srem shl lshr ashr and or xor icmp.eq icmp.ne icmp.ult icmp.ule icmp.slt icmp.sle".split()
    for op in two:
        to = "i1" if "cmp" in op else None
        if size >= 100000 or seed % 7 == two.index(op) % 7:
            for a, b in itertools.product(range(256), repeat=2):
                put(op, "i8", to or "i8", a, b)
        for ty in ("i8", "i16", "i32", "i64"):
            for _ in range(size // 60):
                a = number(r, BITS[ty])
                put(op, ty, to or ty, a, r.choice([a, a ^ 1, number(r, BITS[ty]), number(r, BITS[ty]), number(r, BITS[ty])]))
    for op, a, b in itertools.product(("and", "or", "xor"), (0, 1), (0, 1)):
        put(op, "i1", "i1", a, b)
    names = list(BITS)[:5]
    for ty in names:
        some = range(1 << BITS[ty]) if BITS[ty] <= 8 else [number(r, BITS[ty]) for _ in range(size // 40)]
        for a in some:
            put("not", ty, ty, a)
            for to in names:
                for op in ("zext", "sext") if BITS[to] > BITS[ty] else ("trunc",) if BITS[to] < BITS[ty] else ():
                    put(op, ty, to, a)
            put("select", ty, ty, a & 1, number(r, BITS[ty]), number(r, BITS[ty]))
    for op in "fadd fsub fmul fdiv fcmp.oeq fcmp.olt fcmp.ole fcmp.uno".split():
        for a, b in itertools.product(CORNER, repeat=2):
            put(op, "f32", "i1" if "cmp" in op else "f32", a, b)
        for _ in range(size // 6):
            a = float32(r)
            put(op, "f32", "i1" if "cmp" in op else "f32", a, a ^ r.choice([0, 1 << 31, 1, 3]) if r.random() < .2 else float32(r))
    for a in CORNER + [float32(r) for _ in range(size // 6)]:
        for op, to in (("fsqrt", "f32"), ("fneg", "f32"), ("fabs", "f32"), ("ftoi.s", "i32"), ("ftoi.u", "i32"), ("bitcast", "i32")):
            put(op, "f32", to, a)
    for a in [number(r, 32) for _ in range(size // 6)] + [((1 << e) + d) % (1 << 32) for e in range(24, 33) for d in range(-70, 70)]:
        for op in ("itof.s", "itof.u", "bitcast"):
            put(op, "i32", "f32", a)
    for line in open(os.path.join(HERE, "low_level_sums.txt"), encoding="utf-8").read().split("\n"):                             # the vectors themselves
        if line[:1] not in ("", "#"):
            op, ty, to, v, want = re.fullmatch(r"(\S+) (\w+)(?: to (\w+))? (.*) = (\S+)", line).groups()
            to = to or ("i1" if "cmp" in op else ty)
            v = [m.sums.value(x, ty) for x in v.split(", ")]
            out.append("%s %d %d %d %d %d %d" % (op, BITS[ty], BITS[to], *v, *[0] * (3 - len(v)), m.sums.value(want, to)))
    got = subprocess.run([built("low_level_ops")], input="\n".join(out), text=True, capture_output=True, check=True).stdout
    print(got, end="", flush=True)
    return int(got.split()[-2])


# ---- orders

def orders(m, seed, size):
    c, races = Count("orders"), 0
    for line in subprocess.run([built("low_level_orders"), "list", str(seed), str(size)], text=True, capture_output=True, check=True).stdout.splitlines():
        units, script, want = one_run(line)
        got = m.answer(units, script)
        races += want is None
        c.case(got[-1] == "end broken race" if want is None else got == want, line, *units, *script, f"gives {got}", f"wanted {want}")
    return c.end(f", {races} of them races")


def one_run(line):
    """a line of low_level_orders.c as units, the lines of the run and the events that have to come, None for a race"""
    _, lines, stranger, g, h, race, a, b, *seen = line.split()
    seen = {k: [int(x) for x in v.split(",")] for k, v in (s.split("=") for s in seen)}
    values, body, trace, first, shows = itertools.count(), [], [], [], []

    def give(ty, what):
        n = next(values)
        body.append(f"    v{n}: {ty} = {what}")
        return f"v{n}"

    def word(k, v):
        return v[0] | v[1] << 8 if k[1] == "X" else v[k[1] == "B"]
    at = {"A": give("i32", "addr @m"), "B": give("i32", "addr @m + 1")}
    at["X"], register, last = at["A"], give("i32", "iconst 0x40000000"), give("i8", "iconst 103")
    for i, k in enumerate(lines.split(",")):
        first.append(len(body))
        trace.append([])
        ty, name = "i16" if k[1] == "X" else "i8", "@m+1" if k[1] == "B" else "@m"
        if k in ("LA", "LB", "LX", "VA", "VB", "VX"):
            v = give(ty, f"load {'plain' if k[0] == 'L' else 'volatile'} {at[k[1]]}")
            if k[0] == "V":
                trace[-1].append(f"load {name} {ty} {word(k, seen[f'v{i}'])}")
            else:
                shows.append((v, ty, word(k, seen[f"v{i}"])))
            last = give("i8", f"trunc {v}") if ty == "i16" else v
        elif k[0] in "SW" and k != "ST":
            n = word(k, [10 + 2 * i, 11 + 2 * i])
            v = give(ty, f"iconst {n}")
            body.append(f"    store {'plain' if k[0] == 'S' else 'volatile'} {at[k[1]]}, {v}")
            trace[-1] += [f"store {name} {ty} {n}"] * (k[0] == "W")
        elif k[0] == "C":
            body.append(f"    store plain {at[k[1]]}, {last}")
        elif k in ("EV", "ST"):
            v = last if k == "EV" else give("i8", "iconst 1")
            body.append(f"    store volatile {register}, {v}")
            trace[-1].append(f"store 0x40000000 i8 {seen[f'e{i}'][0] if k == 'EV' else 1}")
        elif k == "DN":
            give("i8", f"load volatile {register}")
            trace[-1].append("load 0x40000000 i8 1")
        elif k == "MR":
            up = give("mask", "mask_raise all")
            trace[-1].append("mask_raise all")
        else:
            body.append(f"    mask_restore {up}")
            trace[-1].append("mask_restore")
    first.append(len(body))
    trace.append([])
    for v, ty, n in shows:
        body.append(f"    store volatile {register}, {v}")
        trace[-1].append(f"store 0x40000000 {ty} {n}")
    give("i16", f"load volatile {at['A']}")
    trace[-1].append(f"load @m i16 {int(a) | int(b) << 8}")
    handler, events, script = ["    v0: i32 = iconst 0x40000000"], [], ["run @main()", "answer 1", "set @m i8 101", "set @m+1 i8 102"]
    came, n, held = {int(g): [], int(h): []}, 1, []
    for j, f in enumerate(stranger.split(",")):
        ty, name, how = "i16" if f[1] == "X" else "i8", "@m+1" if f[1] == "B" else "@m", "plain" if j else "volatile"
        v = word(f, [50 + 2 * j, 51 + 2 * j]) if f[0] == "w" else word(f, seen[f"f{j}"])
        what = f"{'store' if f[0] == 'w' else 'load'} {name} {ty} {v}"
        if line[0] == "1":
            script.append(f"at {first[int(h if j else g)]} {what if f[0] == 'w' else what.rsplit(' ', 1)[0]}")
            came[int(h if j else g)].append("transfer " + what)
            continue
        handler.append(f"    v{n}: i32 = addr {name.replace('+', ' + ')}")
        handler += [f"    v{n + 1}: {ty} = iconst {v}", f"    store {how} v{n}, v{n + 1}"] if f[0] == "w" else [f"    v{n + 1}: {ty} = load {how} v{n}"]
        events += [what] * (how == "volatile")
        held += [(n + 1, ty, v)] * (f[0] == "r")
        n += 2
    text = [head("thumbv7em"), "unit u context c", "data @m bss default align 2 = zero 2", "fn @main() -> void { ; generated(u)", "b0():", *body, "    ret", "}"]
    if line[0] == "0":
        events += [f"store 0x40000000 {ty} {v}" for _, ty, v in held]
        text += ["fn @h() -> void handler { ; generated(u)", "b0():", *handler, *[f"    store volatile v0, v{v}" for v, _, _ in held], "    ret", "}"]
        script.append(f"at {first[int(g)]} interrupt @h 16")
        came[int(g)] = ["enter @h", *events, "leave @h"]
    want = [e for i, t in enumerate(trace) for e in came.get(i, []) + t] + ["end ret"]
    return text, script, None if race == "1" else want


# ---- levels: masks, interrupts inside interrupts, sleep

def contexts(r):
    """a program of masks and interrupts, its run, and the events that have to come"""
    core = r.choice(["thumbv7em", "thumbv7em", "thumbv6m", "avr"])
    avr, bodies = core == "avr", {}

    def body(top):
        """the lines of one context: (what the text says, what is seen, the new state of the masks or None)"""
        lines, up, wrapped = [], [], not top and avr and r.random() < .4
        for _ in range(r.randrange(1, 9)):
            k = r.random()
            if k < .3:
                n = "all" if core != "thumbv7em" or r.random() < .4 else r.choice(["16", "32", "64", "128", "240"])
                up.append(len(lines))
                lines.append((f"v{{}}: mask = mask_raise {n}", f"mask_raise {n}", ("raise", n)))
            elif k < .5 and up:
                lines.append((f"mask_restore <{up.pop()}>", "mask_restore", ("back", 0)))
            elif k < .58 and [lines[u][2][1] for u in up] == ["all"] and (top or not avr or wrapped):
                up.pop()
                word = r.choice(["mask_open", "wait_open"])
                lines.append((word, word, ("open", word == "wait_open")))
            elif k < .63 and top and (not up or [lines[u][2][1] for u in up] == ["all"] and not avr):
                lines.append(("wait", "wait", ("wait", 0)))
            else:
                lines.append(("barrier", "barrier", None))
        lines += [("mask_restore <%d>" % u, "mask_restore", ("back", 0)) for u in reversed(up)]
        if wrapped:                                                  # it opens the mask of the core, and closes it at its end
            lines = [("mask_open", "mask_open", ("open", False)), *[(re.sub(r"<(\d+)>", lambda x: f"<{int(x[1]) + 1}>", a), b, x) for a, b, x in lines],
                     ("v{}: mask = mask_raise all", "mask_raise all", ("raise", "all"))]
        return lines + [("ret", None, None)]
    for name in ("main", "h1", "h2", "h3"):
        bodies[name] = body(name == "main")
    bodies["fault"] = body(False)[:-1] + [("trap #3", None, ("trap", 0))]
    text = [head(core), "unit u context c"]
    for name, lines in bodies.items():
        given = {i: k for k, i in enumerate(i for i, l in enumerate(lines) if l[0][:2] == "v{")}
        text += [f"fn @{name}() -> void{' noreturn' * (name == 'fault')}{' handler' * (name != 'main')} {{ ; generated(u)", "b0():"]
        text += ["    " + re.sub(r"<(\d+)>", lambda x: f"v{given[int(x[1])]}", l[0].replace("{}", str(given.get(i)))) for i, l in enumerate(lines)] + ["}"]
    coming = sorted(((r.randrange(30), "fault", -1) if r.random() < .06 and not avr else (r.randrange(30), r.choice(["h1", "h2", "h3"]), r.choice([0, 16, 32, 48, 64, 128, 208]))
                     for _ in range(r.randrange(5))), key=lambda x: x[0])
    script = ["run @main()"] + [f"at {t} " + (f"interrupt @{h} {n}" if n >= 0 else f"fault @{h}") for t, h, n in coming]
    clock, mask, seen, waits = [0], [False, 256], [], [(t, n, k, h) for k, (t, h, n) in enumerate(coming)]

    def may_come(number, asleep=False):
        ready = [w for w in waits if w[0] <= clock[0] and (w[1] < 0 or (asleep or not mask[0]) and w[1] < mask[1]) and (avr or w[1] < number)]
        return min(ready, key=lambda w: w[1:3], default=None)

    def context(name, number):
        saved = []
        mask[0] = mask[0] or avr and name != "main"
        for text_, event, change in bodies[name]:
            while w := may_come(number):
                waits.remove(w)
                seen.append(f"enter @{w[3]}")
                context(w[3], w[1])
                seen.append(f"leave @{w[3]}")
                mask[0] = mask[0] and not avr
            seen.extend([event] * (event is not None))
            kind, what = change or (None, None)
            if kind == "trap":
                raise StopIteration("end trap #3")
            if kind == "raise":
                saved.append(tuple(mask))
                mask[:] = [True, mask[1]] if what == "all" else [mask[0], min(mask[1], int(what))]
            elif kind == "back":
                mask[:] = saved.pop()
            elif kind == "open":
                saved[:], mask[0] = [], False
            if kind == "wait" or kind == "open" and what:
                while not may_come(number, True):
                    later = [w[0] for w in waits if w[0] > clock[0]]
                    if not later:
                        raise StopIteration("end asleep")
                    clock[0] = min(later)
            clock[0] += 1
    try:
        context("main", 256)
        seen.append("end ret")
    except StopIteration as end:
        seen.append(str(end))
    return text, script, seen


def levels(m, seed, size):
    r, c = random.Random(seed), Count("levels")
    for _ in range(size):
        text, script, seen = contexts(r)
        got = m.answer(text, script)
        c.case(got == seen, *text, *script, f"gives {got}", f"wanted {seen}")
    return c.end()


# ---- memory: who owns each byte, and what meets what

SIZES = {"i8": 1, "i16": 2, "i32": 4, "i64": 8}


def meetings(r):
    """a program of loads and stores in up to three contexts, a C function and transfers; its run; how the run has to end, and the last events"""
    avr = r.random() < .3
    core, word, items, at = "avr" if avr else "thumbv7em", "i16" if avr else "i32", [], {}
    for k in range(r.randrange(1, 4)):
        items.append((f"x{k}", r.choice(["bss", "bss", "bss", "data", "rodata", "retained"]), 8 * r.choice([1, 1, 2]), r.choice([8, 8, 8, 4, 4, 2, 1])))
    bodies, names = {}, [i[0] for i in items]

    def made(way, item, off):
        """lines that make an address, their values counted from 0"""
        start, far = [f"{word} = addr @{item}"], off if way == "add" else (1 << BITS[word]) - off & (1 << BITS[word]) - 1
        if way == "select":
            return start + [f"{word} = addr @{r.choice(names)}", "i1 = iconst 1", f"{word} = select v2, v0, v1", f"{word} = iconst {off}", f"{word} = add v3, v4"]
        return start + [f"{word} = iconst {spell(far)}", f"{word} = {way} v0, v1"] if way else [start[0] + (f" + {off}" if off else "")]

    def body(name, last):
        """lines: ("plain", store or load, type, item, offset, the lines that make the address), ("border",), ("wait",), ("c", [accesses])"""
        lines = []
        for _ in range(r.randrange(1, 6)):
            k = r.random()
            if k < .6:
                how = r.choice(["plain", "plain", "plain", "volatile", "const"])
                ty = "i8" if avr and how == "volatile" else r.choice(["i8", "i8", "i16", "i32"])
                kinds = [i for i in items if (i[1] == "rodata") == (how == "const")] if avr and how == "volatile" or r.random() < .93 else items
                if kinds:
                    item, off = spot(r, r.choice(kinds), SIZES[ty], avr)
                    way = r.choice(["", "", "", "", "add", "sub", "select"])
                    if way and r.random() < .2:                          # away from the item, perhaps into the next one
                        off += 8 * r.randrange(1, 4)
                    lines.append((how, how != "const" and r.random() < .5, ty, item, off, made(way, item, off)))
            elif k < .7:
                lines.append(("border",))
            elif k < .78 and name == "main":
                lines.append(("wait",))
            elif k < .9 and not avr and [i for i in items if i[1] != "rodata"]:
                own = [i for i in items if i[1] != "rodata"]
                lines.append(("c", [(r.random() < .5, ty, *spot(r, r.choice(own), SIZES[ty], avr)) for ty in r.choices(["i8", "i16", "i32"], k=r.randrange(1, 4))]))
        return lines
    for name in ("main", "h1", "h2"):
        bodies[name] = body(name, name != "main")
    # the text
    text = [head(core), "unit u context c"]
    text += [f"data @{n} {kind} default align {lies} = " + ("zero " + str(size) if kind in ("bss", "retained") else bytes(range(1, size + 1)).hex()) for n, kind, size, lies in items]
    text += ["extern @c(" + ", ".join(["i32"] * len(items)) + ") -> void"] * (not avr)
    foreign = {}
    for name, lines in bodies.items():
        text += [f"fn @{name}() -> void{' handler' * (name != 'main')} {{ ; generated(u)", "b0():"]
        n = 0
        for l in lines:
            if l[0] in ("border", "wait"):
                text.append("    barrier" if l[0] == "border" else "    wait")
            elif l[0] == "c":
                for q, x in enumerate(items):
                    text.append(f"    v{n + q}: i32 = addr @{x[0]}")
                text.append(f"    call @c({', '.join(f'v{n + q}' for q in range(len(items)))})")
                n += len(items)
            else:
                how, store, ty, item, off, way = l
                text += [f"    v{n + q}: " + re.sub(r"v(\d)", lambda x: f"v{n + int(x[1])}", w) for q, w in enumerate(way)]
                n += len(way) - 1
                if store:
                    text += [f"    v{n + 1}: {ty} = iconst 7", f"    store {how} v{n}, v{n + 1}"]
                else:
                    text.append(f"    v{n + 1}: {ty} = load {how} v{n}")
                n += 2
        text += ["    ret", "}"]
    script, cold = ["run @main()"], r.random() < .1
    script += ["reset"] * cold
    coming = sorted([(r.randrange(24), h, num) for h, num in (("h1", 64), ("h2", 32)) if r.random() < .75] + [(r.randrange(24), "transfer", None) for _ in range(r.randrange(3)) if not avr], key=lambda c: c[0])
    moves = []
    for k, (t, what, num) in enumerate(coming):
        if what == "transfer":
            own = [i for i in items if i[1] != "rodata"]
            if not own:
                continue
            ty = r.choice(["i8", "i16"])
            item, off = spot(r, r.choice(own), SIZES[ty], False, True)
            store = r.random() < .5
            script.append(f"at {t} {'store' if store else 'load'} @{item}{f'+{off}' if off else ''} {ty}{' 7' * store}")
            moves.append((t, "transfer", (store, ty, item, off)))
        else:
            script.append(f"at {t} interrupt @{what} {num}")
            moves.append((t, what, num))
    # the machine: every line of the text is one moment; accesses go into a log with the stretch of every context that stands somewhere
    kinds, sizes, lies = ({i[0]: i[q] for i in items} for q in (1, 2, 3))
    log, stands, clock, pending, order, calls = [], [], [0], [], list(moves), []
    nothing = {(n, b) for n, k, z, _ in items for b in range(z) if cold and k in ("data", "bss")}       # bytes that nobody has written

    class Stop(Exception):
        pass

    def access(who, how, store, ty, item, off):
        """one access; `who` is the place in `stands`, or None for a transfer"""
        own = range(off, off + SIZES[ty])
        if any(b >= sizes[item] for b in own) or kinds[item] == "rodata" and (store or avr and how != "const") or kinds[item] != "rodata" and how == "const":
            raise Stop("inside")
        if (off % SIZES[ty] or lies[item] < SIZES[ty]) and not avr:
            raise Stop("aligned")
        if store:
            nothing.difference_update((item, b) for b in own)
        elif any((item, b) in nothing for b in own):
            raise Stop("written")
        if kinds[item] == "retained" and store and how == "plain":
            raise Stop("race")
        if how == "const":
            return
        log.append((who, how, store, {(item, b) for b in own}, [tuple(x) for x in stands]))
        new = log[-1]
        for old in log[:-1]:                                         # does it meet an older one, one of the two in a stretch that is still open
            for a, b in ((old, new), (new, old)):
                if a[1] == "plain" and (a[2] or b[2]) and a[3] & b[3] and a[0] is not None:
                    mine = a[4][a[0]]                                    # the context and stretch of the plain line
                    if a[0] < len(stands) and tuple(stands[a[0]]) == mine and (b[0] is None or b[4][b[0]][0] != mine[0]) and mine in b[4]:
                        raise Stop("race")

    def arrive():
        """what has come up to now: transfers at once, interrupts wait"""
        while order and order[0][0] <= clock[0]:
            _, what, more = order.pop(0)
            if what == "transfer":
                access(None, "transfer", *more)
            else:
                pending.append((more, what))

    def moment(number):
        """what comes before the next line of the running context"""
        arrive()
        while ready := sorted(p for p in pending if p[0] < number and not (avr and len(stands) > 1)):
            pending.remove(ready[0])
            context(ready[0][1], ready[0][0])
            arrive()

    def tick(number):
        moment(number)
        clock[0] += 1

    def context(name, number):
        me = len(stands)
        ids[0] += 1
        stands.append([ids[0], 0])

        def border():
            stands[me][1] += 1
        for l in bodies[name]:
            if l[0] == "border":
                tick(number)
                border()
            elif l[0] == "wait":
                tick(number)
                clock[0] -= 1
                border()
                while not pending:
                    if not order:
                        raise Stop("asleep")
                    clock[0] = max(clock[0], order[0][0])
                    arrive()
                    border()                                           # what a transfer does in the sleep is at the border
                clock[0] += 1
            elif l[0] == "c":
                for _ in items:
                    tick(number)
                tick(number)
                calls.append(l[1])
                border()
                for store, ty, item, off in l[1]:
                    moment(number)
                    access(me, "plain", store, ty, item, off)
                    clock[0] += 1
                moment(number)
                border()
                clock[0] += 1
            else:
                how, store, ty, item, off, way = l
                for _ in way:
                    tick(number)
                if store:
                    tick(number)
                moment(number)
                if how == "volatile":
                    border()
                access(me, how, store, ty, item, off)
                clock[0] += 1
        tick(number)                                                   # the ret
        stands.pop()
    ids = [0]
    try:
        context("main", 256)
        end = "end ret"
    except Stop as why:
        end = "end asleep" if str(why) == "asleep" else f"end broken {why}"
    order_of = {n: k for k, n in enumerate(names)}
    for accesses in calls:                                             # in the order in which the calls were made
        script.append("c " + ", ".join(f"{'store' if store else 'load'} {order_of[item]}{f'+{off}' if off else ''} {ty}{' 7' * store}" for store, ty, item, off in accesses))
    return text, script, end


def spot(r, item, n, avr, whole=False):
    """an item and an offset for n bytes, now and then one that is odd, reaches over the end or lies behind it"""
    name, size = item[0], item[2]
    if whole or r.random() < .93:
        return name, r.randrange(size // n) * n
    return name, r.randrange(size + 1)


def memory(m, seed, size):
    r, c, ends = random.Random(seed), Count("memory"), {}
    for _ in range(size):
        text, script, end = meetings(r)
        got = m.answer(text, script)
        ends[end] = ends.get(end, 0) + 1
        c.case(got[-1] == end, *text, *script, f"gives {got}", f"wanted {end}")
    return c.end(", " + ", ".join(f"{v} {k}" for k, v in sorted(ends.items(), key=lambda x: -x[1])))


# ---- slots: who may reach one, and for how long

def lives(r):
    """functions that hand on the addresses of their slots, keep them in a static and use them later; the run, and how it has to end"""
    names, slots, bodies = ["main", "f1", "f2", "f3", "last", "h"], {}, {}
    wild = r.random() < .3                                               # else most accesses are good ones
    for k, name in enumerate(names):
        slots[name] = [(r.choice([8, 8, 16]), r.choice([1, 2, 4, 8]) if wild else 8) for _ in range(0 if name in ("last", "h") else r.randrange(3))]
        ways = ["kept"] * (name == "h" or r.random() < .3) + ["own"] * 3 * bool(slots[name]) + ["arg", "arg", "keep"] * (name not in ("main", "h"))
        lines = []

        def access(where, own=0):
            ty = r.choice(["i8", "i16", "i32", "i32", "i64"])
            far = r.choice([1, 2, 4, 8, 12]) if r.random() < (.3 if wild else .03) else r.choice([0, 0, 8 - SIZES[ty]])
            return (where, own, far, ty, r.random() < .5, "volatile" if where != "own" and ty != "i64" and r.random() < (.2 if wild else .02) else "plain")
        if not wild:                                                     # fill the slots first
            lines += [("own", own, 0, "i64", True, "plain") for own in range(len(slots[name]))]
        for _ in range(r.randrange(1, 6) * bool(ways)):
            where = r.choice(ways)
            lines.append((where,) if where == "keep" else access(where, r.randrange(len(slots[name])) if slots[name] else 0))
            later = names[k + 1:4]
            if later and r.random() < .4 and (slots[name] or name != "main"):
                lines.append(("call", r.randrange(len(slots[name])) if slots[name] else 0, r.choice(later), slots[name] and (name == "main" or r.random() < .6)))
        if name == "last":                                               # a moved stack: no slot is left, and no value from above
            lines += [("move",)] + [("kept", 0, 0, "i32", r.random() < .5, "plain")] * (r.random() < .4)
        if name == "main" and r.random() < .3:                           # perhaps the slot of a call that is over
            lines.append(access("kept")[:5] + (r.choice(["plain", "volatile"]),))
        if name not in ("last", "h") and r.random() < .3 and (slots[name] or name != "main"):
            lines.append(("call", r.randrange(len(slots[name])) if slots[name] else 0, "last", bool(slots[name])))
        bodies[name] = [l if l[-1] != "volatile" or l[3] != "i64" else (*l[:5], "plain") for l in lines]
    if slots["main"] and slots["f1"] and r.random() < .15:               # f2 keeps the address of a slot of f1, and main uses it when f1 is over
        bodies["main"] = [("call", 0, "f1", True), ("kept", 0, 0, r.choice(["i8", "i16", "i32"]), r.random() < .5, r.choice(["plain", "volatile"]))]
        bodies["f1"], bodies["f2"] = [("call", 0, "f2", True)], [("keep",)]
    text = [head("thumbv7em"), "unit u context c", "data @p bss default align 4 = zero 4"]
    top = r.choice(["0x20000400"] * 6 + ["0x20000404", "0x20000401", "0x20000408"])
    for name in names:
        n = 0 if name in ("main", "h") else 1
        text += [f"fn @{name}({'v0: i32' * n}) -> void{' noreturn' * (name == 'last')}{' handler' * (name == 'h')} {{ ; generated(u)"]
        text += [f"slot s{q} {size} align {align}" for q, (size, align) in enumerate(slots[name])] + ["b0():"]
        end = "ret"
        for l in bodies[name]:
            if l[0] == "move":
                text += [f"    v{n}: i32 = iconst {top}", f"    sp_set v{n}"]
                n, end = n + 1, "trap #1"
            elif l[0] == "call":
                text += [f"    v{n}: i32 = slot_addr s{l[1]}"] * bool(l[3]) + [f"    call @{l[2]}({f'v{n}' if l[3] else 'v0'})"]
                n, end = n + bool(l[3]), "trap #2" if l[2] == "last" else end
            elif l[0] == "keep":
                text += [f"    v{n}: i32 = addr @p", f"    store volatile v{n}, v0"]
                n += 1
            else:
                where, own, far, ty, store, how = l
                text += [f"    v{n}: i32 = slot_addr s{own}"] if where == "own" else [f"    v{n}: i32 = addr @p", f"    v{n + 1}: i32 = load volatile v{n}"] if where == "kept" else []
                n += {"own": 1, "kept": 2}.get(where, 0)
                at = n - 1 if where != "arg" else 0
                if far:
                    text += [f"    v{n}: i32 = iconst {far}", f"    v{n + 1}: i32 = add v{at}, v{n}"]
                    n, at = n + 2, n + 1
                text += [f"    v{n}: {ty} = iconst 1", f"    store {how} v{at}, v{n}"] if store else [f"    v{n}: {ty} = load {how} v{at}"]
                n += 1
        text += [f"    {end}", "}"]
    when = r.randrange(60)
    script = ["run @main()", "answer " + ", ".join(["1"] * 80)] + [f"at {when} interrupt @h 16"] * (r.random() < .25)
    # the machine: each call makes its slots anew; an address is a slot and an offset, or a number
    clock, kept, living, waits = [0], [(None, 0)], set(), [len(script) > 2]

    class Stop(Exception):
        pass

    def tick(context):
        if waits[0] and clock[0] >= when and context == "main":
            waits[0] = False
            call("h", None, "h")
        clock[0] += 1

    def access(address, far, ty, store, how, context):
        slot, off, n = address[0], address[1] + far, SIZES[ty]
        if slot is None:
            if how == "plain":
                raise Stop("broken inside")
        elif slot.number not in living or how != "plain" or slot.context != context or off + n > slot.size:
            raise Stop("broken inside")
        if off % n or slot and slot.align % n:
            raise Stop("broken aligned")
        if slot and not store and not set(range(off, off + n)) <= slot.written:
            raise Stop("broken written")
        if slot and store:
            slot.written |= set(range(off, off + n))

    def call(name, given, context):
        mine = []
        for size, align in slots[name]:
            mine.append(Record(number=len(numbers), size=size, align=align, context=context, written=set()))
            numbers.append(name)
            living.add(mine[-1].number)
        for l in bodies[name]:
            if l[0] == "move":
                tick(context), tick(context)
                if int(top, 16) % 8:
                    raise Stop("broken aligned")
                living.clear()
            elif l[0] == "call":
                for _ in range(1 + bool(l[3])):
                    tick(context)
                call(l[2], (mine[l[1]], 0) if l[3] else given, context)
            elif l[0] == "keep":
                tick(context), tick(context)
                kept[0] = given
            else:
                where, own, far, ty, store, how = l
                for _ in range({"own": 1, "kept": 2}.get(where, 0)):
                    tick(context)
                address = (mine[own], 0) if where == "own" else kept[0] if where == "kept" else given
                for _ in range(2 * bool(far) + store + 1):
                    tick(context)
                access(address, far, ty, store, how, context)
        tick(context)
        if name == "last":
            raise Stop("trap #1")
        living.difference_update(x.number for x in mine)
    numbers = []
    try:
        call("main", None, "main")
        end = "ret"
    except Stop as why:
        end = str(why)
    return text, script, "end " + end


def slots(m, seed, size):
    r, c, ends = random.Random(seed), Count("slots"), {}
    for _ in range(size):
        text, script, end = lives(r)
        got = m.answer(text, script)
        ends[end] = ends.get(end, 0) + 1
        c.case(got[-1] == end, *text, *script, f"gives {got}", f"wanted {end}")
    return c.end(", " + ", ".join(f"{v} {k}" for k, v in sorted(ends.items(), key=lambda x: -x[1])))


# ---- areas: a loop over all items of one kind

def areas(m, seed, size):
    r, c = random.Random(seed), Count("areas")
    for _ in range(size):
        avr, line = r.random() < .3, []
        sizes = [(r.choice([1, 2, 3, 4, 5, 8, 12]), r.choice([1, 2, 4, 8])) for _ in range(r.randrange(1, 4))]
        for k, (n, align) in enumerate(sizes):                       # one byte after the other
            while len(line) % align:
                line.append(None)
            line += [k] * n
        while len(line) % (2 if avr else 4):
            line.append(None)
        step, turns = r.choice([1, 2, 4, 8]), r.randrange(0, 14)
        word = "i16" if avr else "i32"
        text = [head("avr" if avr else "thumbv7em"), "unit startup context c", *[f"data @x{k} bss default align {a} = zero {n}" for k, (n, a) in enumerate(sizes)], *table_of(avr)[0],
                "fn @f() -> void { ; generated(u)", "b0():", "    v0: i32 = iconst 0", f"    v1: {word} = addr @__lk.ram.bss.lo", f"    v2: {word} = addr @__lk.ram.bss.hi",
                f"    v3: {word} = sub v2, v1", "    v4: " + ("i32 = zext v3" if avr else "i32 = or v3, v3"), "    jump b1(v0)", f"b1(v5: i32) bound ram.bss / {step}:",
                "    v6: i32 = iconst 1", "    v7: i32 = add v5, v6", f"    v8: i32 = iconst {turns}", "    v9: i1 = icmp.ult v5, v8", "    br v9, b1(v7), b2()", "b2():",
                "    v10: i16 = trunc v4", "    v11: " + ("i16 = iconst 96" if avr else "i32 = iconst 0x40000000"),
                *(["    v12: i8 = trunc v10", "    store volatile v11, v12"] if avr else ["    store volatile v11, v10"]), "    ret", "}", *table_of(avr)[1]]
        whole = 0
        while (whole + 1) * step <= len(line):                         # how many whole steps the area has
            whole += 1
        want = ["end broken bound"] if turns > whole else [f"store {'0x60 i8' if avr else '0x40000000 i16'} {len(line) % (256 if avr else 65536)}", "end ret"]
        want = [w.replace("0x60", "96") if avr and False else w for w in want]
        got = m.answer(text, ["run @f()"])
        c.case(got == want, *text, f"gives {got}", f"wanted {want}")
        # a byte that an address reaches which was made from an item, or from the beginning of the area
        k, far = r.choice([None, *range(len(sizes))]), r.randrange(len(line) + 2)
        base = 0 if k is None else line.index(k)
        text = [head("avr" if avr else "thumbv7em"), "unit startup context c", *[f"data @x{q} bss default align {a} = zero {n}" for q, (n, a) in enumerate(sizes)], *table_of(avr)[0],
                "fn @f() -> void { ; generated(u)", "b0():", f"    v0: {word} = addr @{'__lk.ram.bss.lo' if k is None else f'x{k}'}", f"    v1: {word} = iconst {far}",
                f"    v2: {word} = add v0, v1", "    v3: i8 = load plain v2", "    ret", "}", *table_of(avr)[1]]
        good = base + far < len(line) and (k is None or line[base + far] == k)
        got = m.answer(text, ["run @f()"])
        c.case(got == ["end ret" if good else "end broken inside"], *text, f"gives {got}", f"wanted {good}")
    return c.end()


# ---- table: the table of the interrupts

def table(m, seed, size):
    r, c, good = random.Random(seed), Count("table"), 0
    kinds = {"start": " noreturn", "h": " handler", "stop": " noreturn handler", "plain": "", "site": " noreturn trap", "asks": " noreturn"}
    for _ in range(size):
        avr = r.random() < .3
        right = (["start"] if avr else ["stack", "start", "stop", "stop"]) + ["stop" if r.random() < .5 or not avr and k < 3 else "h" for k in range(r.randrange(0, 9))]
        if not avr:                                                      # place 3 is where a `trap` arrives, so it is never empty
            right = [("gap" if k > 1 and k != 3 and r.random() < .25 else e) for k, e in enumerate(right)]
        entries, align, kind, unit, second, target = list(right), r.choice([128, 256, 512]), "rodata", "startup", False, True
        if r.random() < .6:                                              # one thing is another one
            k = r.randrange(8)
            if k < 3:
                entries[r.randrange(len(entries))] = r.choice(["start", "h", "stop", "plain", "site", "asks", "stack", "gap", "item", "bytes"])
            elif k == 3:
                align = r.choice([1, 4, 16, 64])
            elif k == 4:
                kind, unit = r.choice([("data", "startup"), ("rodata", "u")])
            elif k == 5:
                second = True
            elif k == 6:                                                 # a `trap` goes nowhere
                entries[3:] = [] if avr or r.random() < .3 else ["gap"] + entries[4:]
                target = False
            else:
                entries = entries[r.randrange(1, len(entries) + 1):] or ["gap"]
        used = [e for e in kinds if e in entries or e == "start" or e == "site" and avr and target]
        if avr is False and "site" in used:
            continue
        fine = kind == "rodata" and unit == "startup" and not second and (avr or align >= 4 * len(entries))
        if not avr and align < 128:
            fine = False
        for k, e in enumerate(entries):                                  # what may stand in each place
            if avr:
                may = {"start"} if k == 0 else {"h", "stop"}
            else:
                may = {"stack"} if k == 0 else {"start"} if k == 1 else {"stop"} if k == 3 else {"stop", "gap"} if k < 7 else {"h", "stop", "gap"}
            fine = fine and e in may
        fine = fine and ("site" in used if avr else len(entries) >= 4)
        if unit != "startup" and "stack" in entries:                     # nobody else may name the end of the stack
            entries = [e if e != "stack" else "gap" for e in entries]
        words = {"stack": "addr @__lk.stack.hi", "gap": "zero 4", "item": "addr @x", "bytes": "00000000"}
        core = "avr" if avr else "thumbv7em"
        text = [head(core), f"unit {unit} context c", "data @x bss default align 4 = zero 4",
                f"data @vec {kind} default vectors align {align} = {', '.join(words.get(e, f'addr @{e}') for e in entries)}"]
        text += [f"data @vec2 rodata default vectors align 128 = {', '.join(words.get(e, f'addr @{e}') for e in right)}"] * second
        for e in dict.fromkeys(used + [x for x in right if x in kinds] * second):
            text += [f"fn @{e}({'v0: i16' if e in ('site', 'asks') else ''}) -> void{kinds[e]} {{ ; generated(u)", "b0():", *(["    jump b1()", "b1() unbounded:", "    jump b1()"] if e in ("stop", "site") else ["    trap #1" if "noreturn" in kinds[e] else "    ret"]), "}"]
        got = m.low_level.answer(text)
        good += fine
        c.case(got == ("accepted" if fine else "refused item @vec"), *text, f"gives {m.low_level.answer(text, True)}", f"wanted {fine}")
    return c.end(f", {good} of them right")


# ---- start: the start, the handler of a fault or what a trap enters, and what they call

def start(m, seed, size):
    r, c, kinds = random.Random(seed), Count("start"), {}
    for _ in range(size):
        avr = r.random() < .4
        word, fns = "i16" if avr else "i32", {}
        for name in ("begin", "stop", "late", "help", "end"):            # late: an interrupt; help returns, end does not
            returns = name in ("late", "help")
            blocks = []
            for _ in range(r.choice([1, 1, 3])):
                lines = []
                for _ in range(r.randrange(0, 6)):
                    w = r.choice("num num num wide add add use use move call_help call_end up open wait".split())
                    if w == "move" and (returns or r.random() < .3) or w == "call_help" and (name in ("help", "end") or r.random() < .5) or \
                            w == "call_end" and name in ("help", "end") or w in ("up", "open", "wait") and (name != "begin" or r.random() < .4):
                        w = "num"
                    lines.append(w)
                    if w == "call_end":
                        break
                blocks.append(lines)
            fns[name] = blocks
        slot = {n: n in ("begin", "stop", "late") and r.random() < .08 for n in fns}
        table = r.random() < .95
        first = ["begin", "late"] if avr else ["__lk.stack.hi", "begin", "zero 4", "stop", "zero 12", "late"]
        sign = {"begin": "() -> void noreturn", "stop": "(v0: i16) -> void noreturn trap" if avr else "() -> void noreturn handler",
                "late": "() -> void handler", "help": "() -> void", "end": "() -> void noreturn"}
        text = [head("avr" if avr else "thumbv7em"), "unit startup context c"] + \
            ["data @vec rodata default vectors align 128 = " + ", ".join(e if e[:4] == "zero" else "addr @" + e for e in first)] * table
        broken = set() if table else {("item", "unit_startup")}
        trapped = {}
        for name, blocks in fns.items():
            returns, n, out, given = name in ("late", "help"), int(name == "stop" and avr), [], []
            shape = []                                                   # for each block: (what it gives, what it uses) line by line, and the word
            common = [0] * n
            for k, lines in enumerate(blocks):
                mine, seen = [], list(common)
                out.append(f"b{k}():")
                for w in lines:
                    have = seen
                    if w in ("add", "use") and not have:
                        w = "num"
                    res, uses = None, []
                    if w in ("num", "wide"):
                        out.append(f"    v{n}: {'i64' if w == 'wide' else word} = iconst 512")
                        res = n
                        if w == "wide":
                            given.append(n)
                    elif w == "add":
                        good = [v for v in have if v not in given] or None
                        if good is None:
                            continue
                        uses = [r.choice(good), r.choice(good)]
                        out.append(f"    v{n}: {word} = add v{uses[0]}, v{uses[1]}")
                        res = n
                    elif w == "use":
                        uses = [r.choice(have)]
                        out.append(f"    v{n}: i1 = icmp.eq v{uses[0]}, v{uses[0]}")
                        res = n
                    elif w == "move":
                        out += [f"    v{n}: {word} = iconst 512", f"    sp_set v{n}"]
                        mine.append((n, [], "num"))
                        mine.append((None, [n], "move"))
                        n += 1
                        seen, common = [], [] if k == 0 else common
                        continue
                    elif w[:4] == "call":
                        out.append(f"    call @{w[5:]}()")
                    elif w == "up":
                        out.append(f"    v{n}: mask = mask_raise all")
                        res = n
                    else:
                        out.append("    mask_open" if w == "open" else "    wait")
                    mine.append((res, uses, w))
                    if res is not None:
                        n += 1
                        if w in ("num", "wide", "add"):
                            seen = seen + [res]
                            common = common + [res] if k == 0 else common
                ends_call = bool(lines) and lines[-1] == "call_end"
                if ends_call or not returns and name != "stop" and r.random() < .3 or name == "stop" and r.random() < .1:
                    out.append("    trap #1")
                    mine.append((None, [], "trap" if not ends_call else "under"))
                elif returns and len(blocks) == 1 or returns and k:
                    out.append("    ret")
                    mine.append((None, [], "ret"))
                elif k == 0 and len(blocks) == 3:
                    out += [f"    v{n}: i1 = iconst 1", f"    br v{n}, b1(), b2()"]
                    mine += [(n, [], "num"), (None, [n], "br")]
                    n += 1
                else:
                    out.append("    jump b<>()")
                    mine.append((None, [], "loop"))
                shape.append(mine)
            if len(shape) == 3 and shape[0][-1][2] != "br":                # nothing leads to the others: leave them out
                cut = next(i for i, l in enumerate(out) if l == "b1():")
                out, shape = out[:cut], shape[:1]
            if "    jump b<>()" in out:
                out = [l.replace("<>", str(len(shape))) for l in out] + [f"b{len(shape)}() unbounded:", f"    jump b{len(shape)}()"]
            text += [f"fn @{name}{sign[name]} {{ ; generated(u)", *["slot s0 4 align 1"] * slot[name], *out, "}"]
            # every way through it, line by line
            ways = [shape[0] + x for x in shape[1:]] or [shape[0]]
            named = table and (name == "stop" and not avr)
            moves = any(l[2] == "move" for w in ways for l in w)
            if moves and slot[name]:
                broken.add(("stack", name))
            ends = set()                                                 # the masks with which the ways come to the loop at the end
            for way in ways:
                up, gone = ["core"] if avr and (name == "late" or name == "begin" and table) else [], False
                for i, (res, uses, w) in enumerate(way):
                    if w == "up":
                        up = up + [res]
                    if w == "open":
                        broken |= {("mask", name)} if len(up) != 1 else set()
                        up = []
                    if w == "wait" and up and (avr or len(up) != 1):
                        broken.add(("mask", name))
                    if w == "trap":
                        trapped[name] = True
                    if (named or moves and "handler" in sign[name]) and not gone:
                        def alive(j):                                    # what is given above line j and used from there on, on some way
                            above = {x[0] for x in way[:j]} | ({0} if name == "stop" and avr else set())
                            later = [q for q in ways if q[:j] == way[:j]] if j <= len(shape[0]) else [way]
                            return {v for q in later for x in q[j:] for v in x[1]} & above
                        for now in (alive(i) , alive(i + 1) | {res} - {None}):
                            if sum(1 + (v in given) for v in now) > 4:
                                broken.add(("stack", name))
                        if slot[name] or w[:4] == "call":
                            broken.add(("stack", name))
                    gone = gone or w == "move"
                    if w == "loop":
                        ends.add(tuple(up))
            if len(ends) > 1:
                broken.add(("mask", name))
        calls = {n: {l.split("@")[1][:-2] for l in "\n".join(text).split(f"fn @{n}(")[1].split("\n}")[0].split("\n") if "call @" in l} for n in fns}
        path = {"stop"} if avr or table else set()
        for _ in fns:
            path |= {x for n in path for x in calls[n]}
        broken |= {("call", n) for n in path if trapped.get(n)}
        rule = min((ORDER.index(x) for x, _ in broken), default=None)
        want = "accepted" if rule is None else f"refused {ORDER[rule]} " + next(("@" + n for n in fns if (ORDER[rule], n) in broken), "unit_startup")
        got = m.low_level.answer(text)
        kinds[want.split(" @")[0]] = kinds.get(want.split(" @")[0], 0) + 1
        c.case(got == want, *text, f"gives {m.low_level.answer(text, True)}", f"wanted {want}")
    return c.end(", " + ", ".join(f"{v} {k}" for k, v in sorted(kinds.items(), key=lambda x: -x[1])))


# ---- walk: functions of a few lines, wild in their jumps, masks and uses of values

ORDER = "text name item flow value type core call slot mask stack window".split()


def wild(r):
    """[core, functions]; a function: name, noreturn, handler, slots, blocks; a block: [bound, lines, last]; a line: (word, result, operands)"""
    core, out = r.choice(["thumbv7em", "thumbv7em", "avr"]), []
    names = r.choice([["f"], ["f"], ["f", "g"], ["f", "g"], ["f", "g", "h"]])
    for name in names:
        n = r.choice([1, 1, 2, 3, 3, 4, 4, 5])
        f = Record(name=name, noreturn=r.random() < .3, handler=r.random() < .2, slots=r.choice([0, 0, 0, 1, 2]), blocks=[])
        ids, kinds = itertools.count(), {}
        for k in range(n):
            lines = []
            for _ in range(r.choice([0, 1, 1, 2, 3, 4, 5])):
                word = r.choice("def def def use use add add slot load store raise raise raise raise restore restore restore restore open wait wait_open sp vol vol call".split())
                if f.handler and k == 0 and not lines and r.random() < .4 or r.random() < (.03 if f.handler else .002):
                    word = "entry"
                res = next(ids) if word in ("def", "use", "add", "slot", "load", "raise", "vol", "entry") else None
                if res is not None:
                    kinds[res] = "mask" if word == "raise" else "byte" if word == "vol" else "word"
                lines.append([word, res, [], r.choice(["all", "all", "64"]) if word == "raise" and core != "avr" else "all"])
            c = next(ids)
            kinds[c] = "bit"
            lines.append(["bit", c, [], ""])
            f.blocks.append([None, lines, "ret", []])
        for _ in range(60 if r.random() < .95 else 1):                   # jumps that make sense, most of the time
            for k, b in enumerate(f.blocks):
                b[2] = r.choice(["jump", "jump", "br", "br", "br", "ret", "trap"]) if k + 1 < n else r.choice(["ret", "ret", "trap", "jump", "br"])
                b[3] = [min(n - 1, max(0 if r.random() < .02 else 1, r.choice([k + 1, k + 1, k + 2, r.randrange(n)]))) for _ in range({"jump": 1, "br": 2}.get(b[2], 0))]
            if not astray(f):
                break
        given = [(k, i, l[1]) for k, b in enumerate(f.blocks) for i, l in enumerate(b[1]) if l[1] is not None]
        before = {(q, k) for q in range(n) for k in range(n) if q != k and k not in leads(ways(f), 0, q)}
        for k, b in enumerate(f.blocks):
            up = []
            for i, l in enumerate(b[1]):
                def some(kind):
                    near = [v for q, j, v in given if kinds[v] == kind and (q == k and j < i or (q, k) in before)]
                    far = [v for q, j, v in given if kinds[v] == kind and (q, j) != (k, i)]
                    return r.choice(near if near and r.random() < .985 else far) if near or far and r.random() < .1 else None
                need = {"use": ["word"], "add": ["word"] * 2, "load": ["word"], "store": ["word"] * 2, "restore": ["mask"], "sp": ["word"]}.get(l[0], [])
                l[2] = [up.pop() if t == "mask" and up and r.random() < .85 else some(t) for t in need]
                if None in l[2]:
                    l[0], l[2] = "none", []
                if l[0] == "raise":
                    up.append(l[1])
        heads = back_edges(ways(f))[1]
        for k, b in enumerate(f.blocks):
            b[0] = r.choice([3, "unbounded"] if f.noreturn else [3]) if (k in heads) != (r.random() < .02) else None
            if b[0] is not None and r.random() < .02:
                b[0] = "unbounded"
        if f.noreturn:
            for b in f.blocks:
                if b[2] == "ret" and r.random() < .9:
                    b[2] = "trap"
        out.append(f)
    for f in out:                                                    # a call of a later function, sometimes of anything by anything
        for b in f.blocks:
            for l in b[1]:
                if l[0] == "call":
                    to = r.choice(out[out.index(f) + 1:]) if f is not out[-1] else None
                    if r.random() < .04 or to and to.handler and r.random() < .1:
                        to = r.choice(out)
                    elif to and to.handler:
                        to = None
                    if to is None:
                        l[0] = "none"
                    else:
                        l[2] = [to.name]
        for b in f.blocks:                                           # behind a call of a noreturn function stands a trap, most of the time
            for i, l in enumerate(b[1]):
                if l[0] == "call" and next(g for g in out if g.name == l[2][0]).noreturn and r.random() < .7:
                    del b[1][i + 1:]
                    b[2], b[3] = "trap", []
    if len(out) == 3 and r.random() < .3:                            # a call under a mask, and perhaps a wait two calls below it
        f, g, h = out
        new = 1 + max(l[1] or 0 for b in f.blocks for l in b[1])
        r.choice(f.blocks)[1][:0] = [["raise", new, [], "all"], ["call", None, [g.name], "all"], ["restore", None, [new], "all"]]
        r.choice(g.blocks)[1].insert(0, ["call", None, [h.name], "all"])
        r.choice(h.blocks)[1].insert(0, [r.choice(["wait", "none"]), None, [], "all"])
    if r.random() < .3:
        out.reverse()
    return core, out


class Record:
    def __init__(self, **k):
        self.__dict__.update(k)


def written(core, fns):
    """the text of a wild program"""
    word, out = "i16" if core == "avr" else "i32", [head(core), "unit u context c"]
    for f in fns:
        number, count = {}, 0
        for b in f.blocks:
            for l in b[1]:
                if l[1] is not None and l[0] != "none":
                    number[l[1]] = count
                    count += 1
        v = lambda x: f"v{number.get(x, 999)}"
        out.append(f"fn @{f.name}() -> void{' noreturn' * f.noreturn}{' handler' * f.handler} {{ ; generated(u)")
        out += [f"slot s{k} 4 align 1" for k in range(f.slots)]
        for k, (bound, lines, last, to) in enumerate(f.blocks):
            out.append(f"b{k}(){'' if bound is None else ' unbounded' if bound == 'unbounded' else f' bound {bound}'}:")
            for name, res, args, more in lines:
                text = {"def": "iconst 7", "use": "not {0}", "add": "add {0}, {1}", "slot": "slot_addr s0", "load": "load plain {0}", "store": "store plain {0}, {1}",
                        "raise": "mask_raise " + more, "restore": "mask_restore {0}", "open": "mask_open", "wait": "wait", "wait_open": "wait_open", "sp": "sp_set {0}", "entry": "entry_sp",
                        "bit": "iconst 1", "vol": "iconst 9", "call": f"call @{args[0] if args else ''}()"}.get(name)
                if text:
                    ty = {"raise": "mask", "bit": "i1", "vol": "i8"}.get(name, word)
                    out.append("    " + (f"{v(res)}: {ty} = " if res is not None else "") + text.format(*[v(a) for a in args]))
            c = v(lines[-1][1]) if lines and lines[-1][0] == "bit" else "v999"
            out.append("    " + {"jump": "jump b{0}()", "br": f"br {c}, b{{0}}(), b{{1}}()", "ret": "ret", "trap": "trap #1"}[last].format(*to))
        out.append("}")
    return out


def ways(f):
    return [b[3] for b in f.blocks]


def leads(ways, k, without=None):
    """the blocks that some way from b<k> reaches, b<k> itself too, without passing one block"""
    seen, new = set(), [k]
    while new:
        u = new.pop()
        if u not in seen and u != without:
            seen.add(u)
            new += ways[u]
    return seen


def back_edges(ways):
    """the edges to a block that every way to their start has passed, and those blocks"""
    edges = {(u, t) for u in leads(ways, 0) for t in ways[u] if u == t or u not in leads(ways, 0, t)}
    return edges, {t for _, t in edges}


def rings(ways):
    """every ring of blocks, each block once"""
    for first in range(len(ways)):
        new = [[first]]
        while new:
            path = new.pop()
            for t in set(ways[path[-1]]):
                if t == first:
                    yield path
                elif t > first and t not in path:
                    new.append(path + [t])


def astray(f):
    """a block that nothing leads to, a jump to b0, or a ring of which no block stands on every way to the others"""
    w = ways(f)
    seen = leads(w, 0)
    return len(seen) < len(w) or any(0 in t for t in w) or any(not any(all(b == d or b not in leads(w, 0, d) for b in ring) for d in ring) for ring in rings(w))


def walked(core, fns):
    """the answer for a wild program: what some way through it breaks"""
    broken = set()
    for f in fns:
        bounds = {k for k, b in enumerate(f.blocks) if b[0] is not None}
        if astray(f) or bounds != back_edges(ways(f))[1] or any(b[0] == "unbounded" for b in f.blocks) and not f.noreturn:
            broken.add(("flow", f.name))
    if broken:
        return first_of(broken, fns)
    named = {f.name: f for f in fns}

    def calls(f):
        return {l[2][0] for b in f.blocks for l in b[1] if l[0] == "call"}

    def waits(f, depth=0):
        return depth < 4 and any(l[0] in ("open", "wait", "wait_open") or l[0] == "call" and waits(named[l[2][0]], depth + 1) for b in f.blocks for l in b[1])
    for f in fns:
        reached = calls(f)
        for _ in fns:
            reached |= {c for n in reached for c in calls(named[n])}
        if f.name in reached:
            broken.add(("call", f.name))
        core_up = [("core", "all")] if f.handler and core == "avr" else []
        states, new, lists = set(), [(0, frozenset(), frozenset(), tuple(core_up), frozenset())], {}
        while new:
            state = new.pop()
            k, have, kept, up, held = state
            if lists.setdefault(k, up) != up:
                broken.add(("mask", f.name))
                state = (k, have, kept, lists[k], held)
            if state in states:
                continue
            states.add(state)
            k, have, kept, up, held = state
            bound, lines, last, to = f.blocks[k]
            real = [l for l in lines if l[0] != "none"]
            for i, (word, res, args, more) in enumerate(real):
                for a in args if word != "call" else []:
                    broken |= {("value", f.name)} if a not in have else set()
                    broken |= {("stack", f.name)} if a not in kept else set()
                if word == "add" and held & set(args):
                    held |= {res}
                if (word == "use" and args[0] in held) or (word == "store" and args[1] in held) or word == "sp" and args[0] in held or word == "slot" and f.slots == 0:
                    broken.add(("slot", f.name))
                held |= {res} if word == "slot" else set()
                if word == "entry" and (core == "avr" or not (f.handler and k == 0 and i == 0)):
                    broken.add(("core" if core == "avr" else "stack", f.name))
                if word == "sp":
                    broken |= {("stack", f.name)} if f.slots or not f.noreturn else set()
                    kept = frozenset()
                if word == "raise":
                    up += ((res, more),)
                elif word == "restore":
                    if not up or up[-1][0] != args[0]:
                        broken.add(("mask", f.name))
                    up = up[:-1]
                elif word in ("open", "wait_open"):
                    if len(up) != 1 or up[0][1] != "all":
                        broken.add(("mask", f.name))
                    up = ()
                elif word == "wait" and up and (core == "avr" or [w for _, w in up] != ["all"]):
                    broken.add(("mask", f.name))
                elif word == "call":
                    g = named[args[0]]
                    if g.handler or g.noreturn and (i + 1 < len(real) or last != "trap"):
                        broken.add(("call", f.name))
                    if up and waits(g):
                        broken.add(("mask", f.name))
                if res is not None:
                    have, kept = have | {res}, kept | {res}
            if last == "br" and (not lines or lines[-1][0] != "bit"):
                broken.add(("value", f.name))
            if last == "ret":
                broken |= {("call", f.name)} if f.noreturn else set()
                broken |= {("mask", f.name)} if [w for _, w in up] != [w for _, w in core_up] else set()
            new += [(t, have, kept, up, held) for t in to]
    return first_of(broken, fns) if broken else "accepted"


def first_of(broken, fns):
    rule = min((ORDER.index(x) for x, _ in broken))
    return f"refused {ORDER[rule]} @" + next(f.name for f in fns if (ORDER[rule], f.name) in broken)


def walk(m, seed, size):
    r, c, kinds = random.Random(seed), Count("walk"), {}
    for _ in range(size):
        core, fns = wild(r)
        want = walked(core, fns)
        text = written(core, fns)
        got = m.low_level.answer(text)
        kinds[want.split(" @")[0]] = kinds.get(want.split(" @")[0], 0) + 1
        c.case(got == want, *text, f"gives {m.low_level.answer(text, True)}", f"wanted {want}")
    return c.end(", " + ", ".join(f"{v} {k}" for k, v in sorted(kinds.items(), key=lambda x: -x[1])))


# ---- plant: correct programs, and one mistake in them

def grown(r, core=None):
    """the text of a correct program with every sort of line, and a run of it"""
    core, bits = core or r.choice(["thumbv7em", "thumbv7em", "thumbv6m", "avr"]), r.choice([4, 4, 3, 5, 7])
    word, avr = "i16" if core == "avr" else "i32", core == "avr"
    ints = ["i8", "i16", "i32", "i64"]
    types = ints + ["i1"] + ["f32"] * (core == "thumbv7em")
    items, fns, text = [], [], []
    for k in range(r.randrange(1, 4)):
        kind, size = r.choice(["bss", "data", "rodata", "retained"]), 8 * r.randrange(1, 4)
        init = [f"zero {size}"] if kind in ("bss", "retained") else [r.randbytes(4).hex(), f"zero {size - 4}"] if r.random() < .4 else [r.randbytes(size).hex()]
        items.append((f"it.x{k}", kind, size))
        text.append(f"data @it.x{k} {kind} default align 8 = {', '.join(init)}")
    text += ["extern @c_mean(i32, i64) -> i32", "extern @c_fill(i32) -> void"] * (not avr)

    def constant(ty):
        return f"fconst {r.choice([0x3f800000, 0xc0490fdb, 0x7fc00000, r.getrandbits(32)]):08x}" if ty == "f32" else f"iconst {spell(number(r, BITS[ty]) if ty != 'i1' else r.getrandbits(1))}"

    def function(name, takes, gives, handler=False, noreturn=False, trap=False):
        lines, labels, count, places = [], itertools.count(), itertools.count(), ["esc.qz:3:1", "generated(pool)", "a b/c.qz:12:5"]
        slots = [(8 * r.randrange(1, 3), 1 if avr else r.choice([4, 8])) for _ in range(r.choice([0, 0, 1, 2]) * (not noreturn))]
        scope, up, now = [], [], [r.choice(places)]

        def put(what):
            p = r.choice(places) if r.random() < .2 else now[0]
            lines.append("    " + what + (f" ; {p}" if p != now[0] else ""))
            now[0] = p

        def give(ty, what):
            v = next(count)
            put(f"v{v}: {ty} = {what}")
            scope.append((v, ty))
            return f"v{v}"

        def a(ty):
            have = [v for v, t in scope if t == ty]
            return f"v{r.choice(have)}" if have and r.random() < .85 else give(ty, constant(ty))

        def params(tys):
            vs = [(next(count), t) for t in tys]
            scope.extend(vs)
            return ", ".join(f"v{v}: {t}" for v, t in vs)

        def where(ty, kinds):
            n = max(1, BITS[ty] // 8)
            name, _, size = r.choice([i for i in items if i[1] in kinds])
            off = r.randrange(size // n) * n
            return give(word, f"addr @{name}" + (f" + {off}" if off else ""))

        def arithmetic():
            op = r.choice("add sub mul udiv sdiv urem srem shl lshr ashr and or xor icmp not wide narrow select".split() + ["float"] * 3 * (core == "thumbv7em"))
            ty = r.choice(ints)
            if op == "icmp":
                give("i1", f"icmp.{r.choice('eq ne ult ule slt sle'.split())} {a(ty)}, {a(ty)}")
            elif op == "wide":
                k = r.randrange(4)
                give(ints[r.randrange(k, 4)], f"{r.choice(['zext', 'sext'])} {a((['i1'] + ints)[k])}")
            elif op == "narrow":
                k = r.randrange(1, 4)
                give((["i1"] + ints)[r.randrange(0, k + 1)], f"trunc {a(ints[k])}")
            elif op == "select":
                ty = r.choice(types)
                give(ty, f"select {a('i1')}, {a(ty)}, {a(ty)}")
            elif op == "float":
                op = r.choice("fadd fsub fmul fdiv fcmp.oeq fcmp.olt fcmp.ole fcmp.uno fneg fabs fsqrt itof.s itof.u ftoi.s ftoi.u bitcast bitcast.i".split())
                if op[:4] in ("itof", "ftoi") or op[:3] == "bit":
                    back = op[:4] == "ftoi" or op == "bitcast"
                    give("i32" if back else "f32", f"{op.replace('.i', '')} {a('f32' if back else 'i32')}")
                else:
                    give("i1" if op[:4] == "fcmp" else "f32", f"{op} {a('f32')}" + (f", {a('f32')}" if op not in ("fneg", "fabs", "fsqrt") else ""))
            else:
                ty = r.choice(ints + ["i1"]) if op in ("and", "or", "xor", "not") else ty
                give(ty, f"{op} {a(ty)}" + (f", {a(ty)}" if op != "not" else ""))

        def memory():
            ty = r.choice(ints + ["f32"] * (core == "thumbv7em"))
            kinds = {i[1] for i in items}
            how = r.choice(["plain", "plain", "volatile", "const", "register", "slot"])
            if how == "const" and "rodata" in kinds:
                give(ty, f"load const {where(ty, ['rodata'])}")
            elif how == "register":
                ty = "i8" if avr else r.choice(ints[:3])
                at = give(word, f"iconst {spell(r.randrange(0x20, 0x100) if avr else 0x40000000 + 4 * r.randrange(64))}")
                give(ty, f"load volatile {at}") if r.random() < .5 else put(f"store volatile {at}, {a(ty)}")
            elif how == "slot" and slots:
                k = r.randrange(len(slots))
                at, step, ty = give(word, f"slot_addr s{k}"), give(word, "iconst 4"), r.choice(["i32", "i16", "i8"])
                there = give(word, f"add {at}, {step}")
                del scope[-3:]                                           # else a later line would take an address of the slot for a number
                put(f"store plain {at}, {a(ty)}")
                put(f"store plain {there}, {a('i32')}")
                give(ty, f"load plain {at}")
                give("i8", f"load plain {there}")
            elif kinds - {"rodata"}:
                how = "volatile" if how == "volatile" or kinds <= {"rodata", "retained"} and r.random() < .5 else "plain"
                ty = "i8" if avr and how == "volatile" else r.choice(ints[:3]) if how == "volatile" else ty
                if r.random() < .5 or how == "plain" and kinds <= {"rodata", "retained"}:
                    give(ty, f"load {how} {where(ty, kinds - {'rodata'} if avr or how == 'volatile' else kinds)}")
                else:                                                    # what a reset can see is written by volatile lines
                    at = where(ty, kinds - {"rodata"} - ({"retained"} if how == "plain" else set()))
                    put(f"store {how} {at}, {a(ty)}")

        def piece(depth):
            k = r.random()
            if k < .45:
                arithmetic()
            elif k < .72:
                memory()
            elif k < .78 and fns:
                name, takes2, gives2, opens = r.choice(fns)
                if not (opens and (up or handler and avr)):
                    what = f"call @{name}({', '.join([a(t) for t in takes2])})"
                    give(gives2, what) if gives2 != "void" else put(what)
            elif k < .82:
                if avr:
                    memory()
                elif r.random() < .5:
                    x, y = a("i32"), a("i64")
                    give("i32", f"call @c_mean({x}, {y})")
                else:
                    put(f"call @c_fill({a(word)})")
            elif k < .87 and depth < 3:
                n = "all" if core != "thumbv7em" or r.random() < .5 else str(r.randrange(256 >> bits, 256, 256 >> bits))
                v = give("mask", f"mask_raise {n}")
                up.append(n)
                old = list(scope)
                body(depth + 1, r.randrange(3))
                if avr and r.random() < .7:
                    y, z = a("i8"), a("i8")
                    put(f"store volatile {give(word, 'iconst 96')}, {y}")
                    lines[-1:] = [lines[-1], f"    store volatile v{scope[-1][0]}, {z} within {r.randrange(1, 9)}"]
                scope[:] = old
                put(f"mask_restore {v}")
                scope[:] = [s for s in scope if s[1] != "mask"]
                up.pop()
            elif k < .9 and not up and not handler:
                if r.random() < .5:
                    put("wait")
                else:
                    give("mask", "mask_raise all")
                    scope.pop()
                    put(r.choice(["wait_open", "mask_open"]))
                opened.append(1)
            elif k < .92:
                put("core wdr" if avr else "barrier")
            elif k < .96 and depth < 3:                                      # one or the other, then both together
                yes, no, both = next(labels), next(labels), next(labels)
                tys = [r.choice(types) for _ in range(r.randrange(3))]
                c, old = a("i1"), None
                put(f"br {c}, <{yes}>(), <{no}>()")
                old = list(scope)
                for way in (yes, no):
                    lines.append(f"<{way}>():")
                    body(depth + 1, r.randrange(3))
                    put(f"jump <{both}>({', '.join([a(t) for t in tys])})")
                    scope[:] = old
                lines.append(f"<{both}>({params(tys)}):")
            elif depth < 3:                                               # a loop that counts
                head, inside, out, n, ty = next(labels), next(labels), next(labels), r.randrange(5), r.choice(types)
                zero, x = give("i32", "iconst 0"), a(ty)
                put(f"jump <{head}>({zero}, {x})")
                old = list(scope)
                p = params(["i32", ty])
                i = p.split(":")[0]
                lines.append(f"<{head}>({p}) bound {n + r.choice([0, 0, 1, 7])}:")
                top = give("i32", f"iconst {n}")
                put(f"br {give('i1', f'icmp.ult {i}, {top}')}, <{inside}>(), <{out}>()")
                here = list(scope)
                lines.append(f"<{inside}>():")
                body(depth + 1, r.randrange(3))
                x, one = a(ty), give("i32", "iconst 1")
                put(f"jump <{head}>({give('i32', f'add {i}, {one}')}, {x})")
                scope[:] = here
                lines.append(f"<{out}>():")

        def body(depth, n):
            for _ in range(n):
                piece(depth)
        opened = []
        head = f"fn @{name}({params(takes)}) -> {gives}{' noreturn' * noreturn}{' handler' * handler}{' trap' * trap} {{ ; {now[0]}"
        first = next(labels)
        lines.append(f"<{first}>():")
        body(0, r.randrange(2, 9))
        if trap:                                                         # it ends in a loop, for the watchdog
            last = next(labels)
            put(f"jump <{last}>()")
            lines.append(f"<{last}>() unbounded:")
            put(f"jump <{last}>()")
        else:
            put("trap #7" if noreturn else "ret" if gives == "void" else f"ret {a(gives)}")
        order = {x: f"b{k}" for k, x in enumerate(re.findall(r"^<(\d+)>", "\n".join(lines), re.M))}
        text.append(head)
        text.extend(f"slot s{k} {size} align {align}" for k, (size, align) in enumerate(slots))
        text.extend(re.sub(r"<(\d+)>", lambda x: order[x[1]], "\n".join(lines)).split("\n"))
        text.append("}")
        fns.append((name, takes, gives, bool(opened) or any(c in "\n".join(lines) for c in [f"call @{f[0]}(" for f in fns if f[3]])))
    for k in range(r.randrange(3)):
        function(f"u.f{k}", [r.choice(types) for _ in range(r.randrange(3))], r.choice(types + ["void"]))
    helpers = list(fns)
    takes = [r.choice(types) for _ in range(r.randrange(3))]
    gives = r.choice(types + ["void"])
    function("u.main", takes, gives, noreturn=r.random() < .1 and gives == "void")
    fns[:] = helpers
    interrupts = r.random() < .5
    if interrupts:
        function("u.isr", [], "void", handler=True)
    fns[:] = helpers
    if avr and r.random() < .5:
        function("u.panic", ["i16"], "void", noreturn=True, trap=True)
    text = [head(core, bits), "unit ctx.u context u"] + text
    args = [spell(number(r, BITS[t]) if t != "i1" else r.getrandbits(1)) if t != "f32" else f"{float32(r):08x}" for t in takes]
    script = [f"run @u.main({', '.join(args)})", "answer " + ", ".join(spell(r.getrandbits(r.choice([1, 8, 32]))) for _ in range(300))]
    script += [f"at {r.randrange(60)} interrupt @u.isr {r.randrange(16, 241, 16)}" for _ in range(r.randrange(4) * interrupts)]
    return text, script


def spell(n):
    return str(n) if n < 65536 else hex(n)


def planted(r, text):
    """the text with one mistake, and the rule that it breaks; None where this text has no place for it"""
    t, core, bits = list(text), text[0].split()[2], int(text[0].split()[-1]) if "bits" in text[0] else 0
    fn = [i for i, l in enumerate(t) if l[:4] == "fn @"]

    def some(form):
        hits = [(i, m) for i, l in enumerate(t) if (m := re.search(form, l))]
        return r.choice(hits) if hits else (None, None)

    def swap(form, new, rule):
        i, m = some(form)
        if m is None:
            return None
        t[i] = t[i][:m.start()] + (new(m) if callable(new) else new) + t[i][m.end():]
        return t, rule

    def twice():
        hits = [i for i in range(len(t) - 1) if t[i][:4] == t[i + 1][:4] == "    " and " ; " in t[i] and " ; " not in t[i + 1]]
        if not hits:
            return None
        i = r.choice(hits)
        t[i + 1] += t[i][t[i].index(" ; "):]
        return t, "text"

    def insert(line, rule, form=r"^    (ret|trap)"):
        i, _ = some(form)
        if i is None:
            return None
        t.insert(i, line)
        return t, rule
    plans = [
        lambda: swap(r"iconst (\d)$", lambda m: f"iconst 0{m[1]}", "text"),
        lambda: swap(r"iconst (\d+)$", lambda m: f"iconst {hex(int(m[1]))}", "text"),
        lambda: swap(r"iconst 0x(\w+)$", lambda m: f"iconst {int(m[1], 16)}", "text"),
        lambda: swap(r"v(\d+): (?=i|f32|mask)", lambda m: f"v{int(m[1]) + 1}: ", "text"),
        twice, lambda: swap(r", ", ",", "text"), lambda: swap(r"$", " ", "text"), lambda: swap(r"^b(\d+)", lambda m: f"b{int(m[1]) + 1}", "text"),
        lambda: swap(r"call @u\.f0", "call @u.f9", "name"), lambda: swap(r"addr @it\.x\d", "addr @it.y", "name"),
        lambda: swap(r"^data @it\.x0", "data @__lk.x", "name") if not any("addr @it.x0" in l for l in t) else None,
        lambda: (t[:3] + [t[2]] + t[3:], "name"),
        lambda: swap(r" align 8 =", " align 12 =", "item"), lambda: swap(r"addr @it\.x\d(?: \+ \d+)?", lambda m: m[0][:11] + " + 25", "item"),
        lambda: swap(r"^(data @\S+ (?:bss|retained) .*)= zero (\d+)$", lambda m: f"{m[1]}= {'00' * int(m[2])}", "item"),
        lambda: swap(r" bound \d+", "", "flow"), lambda: swap(r"^b0\(\):", "b0() bound 4:", "flow"),
        lambda: swap(r"^}", f"b{sum(l[:1] == 'b' for l in t[fn[-1]:])}():\n    trap #1\n}}", "flow") if len(fn) == 1 else None,
        lambda: swap(r"(v\d+): (i\d+) = (add|sub|mul|and|or) v\d+", lambda m: f"{m[1]}: {m[2]} = {m[3]} {m[1]}", "value"),
        lambda: swap(r": (i8|i16) = iconst \S+", lambda m: f": {m[1]} = iconst {spell(1 << BITS[m[1]])}", "type"),
        lambda: swap(r"= (add|sub|mul|udiv|shl) ", lambda m: "= fadd ", "type"), lambda: swap(r"mask = mask_raise \w+", "i32 = mask_raise all", "type"),
        lambda: swap(r"trap #7", "trap #65536", "type"),
        lambda: swap(r"mask_raise \w+", "mask_raise " + r.choice(["0", "256"] + [str(n) for n in (1, 8, 16, 100, 255) if not bits or n % (256 >> bits)] + ["64"] * (bits == 0)), "core"),
        lambda: swap(r"^lir 1 thumbv7em.*", lambda m: r.choice(["lir 1 thumbv7em", "lir 1 thumbv7em priority_bits 2", "lir 1 thumbv7em priority_bits 8"]), "text"),
        lambda: (t + [head("thumbv7em", bits % 5 + 3), "unit w context u"], "core") if bits else None,
        lambda: swap(r"^(extern @c_mean\(i32, )i64", lambda m: m[1] + r.choice(["i1", "i8", "i16"]), "type"),
        lambda: swap(r"^(extern @c_fill\(i32\) -> )void", lambda m: m[1] + r.choice(["i8", "i16"]), "type"),
        lambda: insert("extern @c_fill(i32) -> void", "name", r"^extern @c_mean") if core != "avr" else None,
        lambda: (t[:fn[0]] + ["extern @c(i32) -> void"] + t[fn[0]:], "core") if core == "avr" else None,
        *[lambda: swap(r" within \d", " within 0", "text")] * 3,
        lambda: insert("data @t rodata default vectors align 4 = zero 4, zero 4", "item", r"^data "),
        lambda: swap(r"^(fn @u\.main\(.*) \{", lambda m: m[1] + " trap {", "type") if "@u.main(v0: i16) -> void noreturn" not in "".join(t) else None,
        lambda: insert("    core wdr" if core != "avr" else "    core nop", "core"), lambda: swap(r"^(slot .*align )\d+", lambda m: m[1] + ("2" if core == "avr" else "16"), "core"),
        lambda: insert("    call @u.isr()", "call") if any("@u.isr" in l for l in t) else None,
        lambda: (lambda i, m: (t[:i + 1] + [f"    call @u.panic({m[1]})"] + t[i + 1:], "call") if m and "trap {" in "".join(t) else None)(*some(r"^    (v\d+): i16 = iconst")),
        lambda: (lambda i: (t[:i - 2] + ["    trap #3"] + t[i + 1:], "call") if i and t[i - 2].split(" ;")[0] == t[i].split(" ;")[0] else None)(next((i for i in range(len(t) - 2, 0, -1) if t[i].startswith("    jump") and "unbounded" in t[i - 1]), 0)),
        lambda: (t + ["fn @u.other(v0: i16) -> void noreturn trap { ; generated(u)", "b0():", "    trap #1", "}"], "core") if "trap {" in "".join(t) else None,
        lambda: swap(r"^(fn @u\.main.*-> void) \{", lambda m: m[1] + " noreturn {", "call") if "    ret" in [l.split(" ;")[0] for l in t[next(i for i in fn if "@u.main" in t[i]):]] else None,
        lambda: insert("    mask_open", "mask"), lambda: insert("    wait_open", "mask"),
        lambda: (lambda i: (t[:i] + t[i + 1:], "mask") if i is not None and " ; " not in t[i] and "noreturn" not in "".join(t) else None)(some(r"^    mask_restore")[0]),
        lambda: (lambda i, m: (t[:i + 1] + [f"    sp_set {m[1]}"] + t[i + 1:], "stack") if m else None)(*some(rf"^    (v\d+): {'i16' if core == 'avr' else 'i32'} = iconst")),
        lambda: swap(r"(store volatile v\d+, v\d+)(?= ;|$)", lambda m: m[1] + " within 4", "window" if core == "avr" else "core")
        if core != "avr" or not any("mask_raise all" in l for l in t) else None,
        *[lambda: (lambda i, m: (t[:i - 1] + [t[i - 1].replace("volatile", "plain")] + t[i:], "window") if m else None)(*some(r" within \d"))] * 3,
        lambda: (lambda i, m: (t[:i + 1] + [f"    store plain {m[1]}, {m[1]}"] + t[i + 1:], "slot") if m else None)(*some(r"^    (v\d+): \w+ = slot_addr")),
    ]
    return r.choice(plans)()


def plant(m, seed, size):
    r, c, kinds, ends = random.Random(seed), Count("plant"), {}, {}
    for _ in range(size):
        text, script = grown(r)
        got = m.answer(text, script)
        end = " ".join(got[-1].split()[:2])
        ends[end] = ends.get(end, 0) + 1
        c.case(end[:4] == "end " and end not in ("end broken",) or got[-1] == "end broken race" and "interrupt" in " ".join(script), *text, *script, *got[-3:])
        for _ in range(3):
            wrong = planted(r, text)
            if wrong:
                lines = [x for l in wrong[0] for x in l.split("\n")]
                answer = m.low_level.answer(lines)
                kinds[wrong[1]] = kinds.get(wrong[1], 0) + 1
                c.case(answer.split(" ")[:2] == ["refused", wrong[1]], *lines, f"gives {m.low_level.answer(lines, True)}", f"wanted {wrong[1]}")
    return c.end(", runs: " + ", ".join(f"{v} {k}" for k, v in sorted(ends.items(), key=lambda x: -x[1])) + "; mistakes: " + ", ".join(f"{v} {k}" for k, v in sorted(kinds.items())))


# ---- grammar: page 23 itself, turned into one regular expression

WORDS = {"name": r"[A-Za-z_][A-Za-z0-9_.]*", "int": r"(?:0|[1-9][0-9]*)", "count": r"[1-9][0-9]*", "value": r"v(?:0|[1-9][0-9]*)", "hex": r"[0-9a-f]{8}", "NL": r"\n",
         "num": r"(?:0|[1-9][0-9]{0,3}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]|6553[0-5]|0x[1-9a-f][0-9a-f]{4,})", "hexbytes": r"(?:[0-9a-f]{2})+",
         "path": r"[^\n]+"}


def expression(page):
    """the grammar block of the page as one regular expression"""
    block = re.search(r"```text\n(build  := .*?)```", page, re.S)[1]
    rules = {m[1]: m[2] for m in re.finditer(r"^(\w+) *:= (.*?)(?=^\w+ *:= |\Z)", block, re.S | re.M)}

    def turn(name):
        if name in WORDS:
            return WORDS[name]
        out = ""
        for t in re.findall(r'"[^"]*"|\w+|[{}()\[\]|]', rules[name]):
            out += re.escape(t[1:-1]) if t[0] == '"' else {"{": "(?:", "(": "(?:", "[": "(?:", "}": ")*", ")": ")", "]": ")?", "|": "|"}.get(t) or f"(?:{turn(t)})"
        return out
    return re.compile(turn("build"))


def grammar(m, seed, size):
    r, c, fits, page = random.Random(seed), Count("grammar"), 0, expression(open(PAGE, encoding="utf-8").read())
    pieces = [" ", ",", ", ", ":", "v", "v0", "b0", "0", "1", "07", "0x", "0x10000", "65536", "(", ")", "()", "@", "@x", " ; ", " ; a.qz:1:1", ";", " + 1", "add", "load", "plain", "i32",
              "i1", "void", "->", "\n", "    ", "ret", "all", "within 4", "within 0", "entry_sp", " trap", "zero 4", "handler", "noreturn", "bound 3", " unbounded", "x", "A", "-1", ".", "#", "}", "{"]
    while c.cases < size:
        text = "\n".join(grown(r)[0]) + "\n"
        for _ in range(12):
            i = r.randrange(len(text))
            j = r.choice([i, i, i + 1, i + 1, i + r.randrange(6)])
            if r.random() < .3:                                          # a whole word or line instead of some letters
                hits = [(x.start(), x.end()) for x in re.finditer(r.choice([r"\w+", r"[^\n]*\n", r" \S+"]), text)]
                i, j = r.choice(hits)
            new = text[:i] + r.choice(["", "", *pieces, text[slice(*sorted((r.randrange(len(text)), i)))][:8]]) + text[j:]
            want = page.fullmatch(new) is not None
            fits += want
            got = m.low_level.answer(new.split("\n")[:-1] if new[-1:] == "\n" else ["?"], True)
            c.case(want == ("is not in the grammar" not in got), new, f"gives {got}", f"the page {'has' if want else 'does not have'} it")
    return c.end(f", {fits} of them in the grammar")


def page(m, seed, size):
    c, text = Count("page"), open(PAGE, encoding="utf-8").read()
    cores = open(os.path.join(os.path.dirname(PAGE), "23b_the_three_cores.md"), encoding="utf-8").read()
    fits = expression(text)
    for where, change in ((text, lambda l: [x for x in l if "mask_restore" not in x]), (cores, moved)):
        example, message = [b.rstrip("\n").split("\n") for b in re.findall(r"```text\n(.*?)```", where, re.S)[:2]]
        c.case(m.low_level.answer(example, True) == "accepted", "the example", m.low_level.answer(example, True))
        c.case(fits.fullmatch("\n".join(example) + "\n"), "the example does not fit the grammar of the page")
        c.case([m.low_level.answer(change(example), True)] == message, *message, m.low_level.answer(change(example), True))
    return c.end()


def moved(lines):
    """the `sp_set` and the line above it stand above the store"""
    i, j = next(i for i, l in enumerate(lines) if "sp_set" in l) - 1, next(i for i, l in enumerate(lines) if "store" in l)
    return lines[:j] + lines[i:i + 2] + lines[j:i] + lines[i + 2:]


def main():
    words = sys.argv[1:]
    directory = HERE
    if "--in" in words:
        i = words.index("--in")
        directory = words[i + 1]
        del words[i:i + 2]
    if len(words) < 2:
        sys.exit(__doc__)
    parts = {"sums": sums, "orders": orders, "levels": levels, "memory": memory, "slots": slots, "areas": areas, "walk": walk, "table": table, "start": start, "plant": plant, "grammar": grammar, "page": page}
    m = load(directory)
    bad = sum(parts[p](m, int(words[0]), int(words[1])) for p in words[2:] or parts)
    sys.exit(bad > 0)


if __name__ == "__main__":
    main()
