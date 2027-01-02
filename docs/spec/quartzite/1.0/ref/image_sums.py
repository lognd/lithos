#!/usr/bin/env python3
"""Reference for page 24 of quartzite 1.0: reads the map of an image and says what follows from it: that each byte has one owner, how much
of each memory is used, how deep the stack can get, how long each function and each section under a mask can run.
Python 3, standard library only.

usage: python3 -I image_sums.py blink.map            prints the answer for the map of a build, or for every map of a file
       python3 -I image_sums.py --check image_sums.txt   compares the answers with those in the file

A file of many maps has in front of each one a line `image <name>`, and behind it the answer in lines that begin with `= `. A line that
begins with `#` is a remark. A map:
  map 1 thumbv7em 3f9ac1d2                     version, core (thumbv6m and avr are the others), first digits of the hash of the image
  memory flash 0x08000000 524288 line 8 waits 4    address and bytes of each memory; of the flash the bytes that it reads at once, and
  memory sram1 0x20000000 81920                the cycles that such a read can make the core wait
  context blink level 1 blink.step             everything that an interrupt, the reset or the runtime starts: its level, 0 the lowest, and
                                               its function
  0x08000200 60 code blink.step blink.qz:4 frame 24 floats    a row: address, bytes, kind, name, owner. `frame`: the most bytes that a
                                               function has on the stack itself; `floats`: it uses the unit for f32
    0x08000200 20 b0 9..11 -> b1               a block of the row above: cycles if nothing waits, least..most; the blocks that can follow
    0x08000214 12 b1 bound 8 5..7 reads 1 calls led.set at 16 -> b1 b2    a loop goes back to b1 at most 8 times after each entry
                                               (`unbounded`: for ever). 1 load reads the flash. A function is called with 16 bytes on the stack
    0x08000220 6 b2 up 1 level 2 4..6 -> b3    section 1 begins: the first instruction holds back every context up to level 2, or `all`
    0x08000226 4 b3 down 1 2..2 -> b4          section 1 ends: the last one restores it
    0x0800022a 6 b4 3..3 wait -> b5            here this run of the function ends, and a later one goes on at b5
    0x08000230 8 b5 9..9 ret                   or `trap`: the program ends there
    0x08000238 4 pool                          constants between the blocks
  0x0800023c 40 code run_1 runtime frame 16    a function of the runtime, with its own context, that starts others:
    0x0800023c 40 b0 9..14 starts blink at 16 ret    not a call: stack and time of blink count at its own level
  0x08000300 120 c mean filter.o stack 64 budget 3400 floats    a C function, with the numbers that the program states
  0x20000000 4096 stack                        also `gap` and `free`, without name and owner. Every other kind is a word with both
On an avr the flash counts from 0, the RAM from 0x00800000 and the EEPROM from 0x00810000, as its debuggers write them.
The answer:
  = flash 3976 of 524288                       for each memory all that is not `free`
  = stack 312 of 4096: main 136, blink.step > led.set 72, tick 104    the most that is needed; for each level its deepest calls, those of
                                               the first context if several are as deep
  = time blink.step 340..510                   the longest way to a return, if nothing waits and if everything does; `none`: there is none
  = section led.set 1 level 2 14..20           the same from the raise of a mask to its restore
  = defect: 0x08000208 has 2 owners            stands alone: the first byte that has not one owner; `lies outside`: of every memory, or
                                               a block of its row
"""
import re
import sys
from types import SimpleNamespace as Record

NEVER, EVER = float("-inf"), float("inf")                            # the length of a way that does not exist, and of one without an end
BLOCK = re.compile(r"  0x[0-9a-f]+ \d+ b\d+(?: bound (\d+)| (unbounded))?(?: up (\d+ (?:level \d+|all)))?(?: down (\d+))? (\d+)\.\.(\d+)(?: reads (\d+))?"
                   r"(?: (calls|starts) (\S+) at (\d+))?(?: (ret|trap)|( wait)? -> (b\d+(?: b\d+)*))")


def read(lines):
    m = Record(core=None, line=1, waits=0, memories=[], contexts=[], rows=[], fns={}, stack=0)
    for l in lines:
        w = l.split()
        if w[0] == "map":
            m.core = w[2]
        elif w[0] == "memory":
            m.memories.append(Record(name=w[1], at=int(w[2], 16), size=int(w[3])))
            if len(w) > 4:
                m.line, m.waits = int(w[5]), int(w[7])
        elif w[0] == "context":
            m.contexts.append(Record(name=w[1], level=int(w[3]), entry=w[4]))
        elif l[0] == " ":
            m.rows[-1].parts.append((int(w[0], 16), int(w[1])))
            if w[2] != "pool":
                g = BLOCK.fullmatch(l)
                f.blocks.append(Record(at=int(w[0], 16), size=int(w[1]), bound=int(g[1]) if g[1] else EVER if g[2] else None, up=g[3], down=g[4],
                                       least=int(g[5]), most=int(g[6]), reads=int(g[7] or 0), calls=g[9] if g[8] == "calls" else None,
                                       starts=g[9] if g[8] == "starts" else None, depth=int(g[10] or 0), end=g[11], wait=bool(g[12]),
                                       to=[int(b[1:]) for b in g[13].split()] if g[13] else []))
        else:
            m.rows.append(Record(at=int(w[0], 16), size=int(w[1]), kind=w[2], parts=[]))
            if w[2] in ("code", "c"):
                f = m.fns[w[3]] = Record(name=w[3], c=w[2] == "c", frame=int(w[6]), floats=w[-1] == "floats", blocks=[], rings=None, times={})
                f.budget = int(w[8]) if f.c else None
            m.stack += int(w[1]) if w[2] == "stack" else 0
    return m


# ---- the bytes

def wrong_byte(places, parts):
    """the first byte of the places that does not lie in exactly one part, or of a part that lies in no place"""
    for at in sorted({p[0] for p in places + parts} | {p[0] + p[1] for p in places + parts}):    # between two edges nothing changes
        inside, owners = [sum(p[0] <= at < p[0] + p[1] for p in ps) for ps in (places, parts)]
        if owners and not inside:
            return f"0x{at:08x} lies outside"
        if inside and owners != 1:
            return f"0x{at:08x} has {owners} owners"
    return None


def defect(m):
    """the rows have to cover the memories, and the blocks and pools of a function its row"""
    found = wrong_byte([(p.at, p.size) for p in m.memories], [(r.at, r.size) for r in m.rows])
    for r in m.rows:
        found = found or (wrong_byte([(r.at, r.size)], r.parts) if r.kind == "code" else None)
    return found


# ---- the stack

def reached(m, f):
    """f and every function that it can call, directly or not"""
    return {f.name}.union(*[reached(m, m.fns[b.calls]) for b in f.blocks if b.calls])


def deepest(m, f):
    """the most bytes on the stack from the entry of f on, and the calls that lead there: its own, or what stands there at a call and what
    the call needs. Of equal ones the first counts"""
    back, ways = 2 if m.core == "avr" else 0, [(f.frame, [f.name])]    # what a call pushes; an Arm keeps the way back in a register
    for b in f.blocks:
        if b.calls:
            n, way = deepest(m, m.fns[b.calls])
            ways.append((b.depth + back + n, [f.name] + way))
    return max(ways, key=lambda w: w[0])


def under(m):
    """what lies under the function of each context: nothing if an interrupt or the reset enters it. Else the most that stands at a block
    that starts it, from an interrupt of its level or a higher one on. A lower context that starts it has this part in its own number"""
    out, level, back = {c.name: 0 for c in m.contexts}, {c.name: c.level for c in m.contexts}, 2 if m.core == "avr" else 0

    def walk(f, depth, own):
        for b in f.blocks:
            if b.calls:
                walk(m.fns[b.calls], depth + b.depth + back, own)
            if b.starts and level[b.starts] <= own:
                out[b.starts] = max(out[b.starts], depth + b.depth + back)
    started = {b.starts for f in m.fns.values() for b in f.blocks}
    for c in m.contexts:
        if c.name not in started:
            walk(m.fns[c.entry], 0, c.level)
    return out


def stack(m):
    """each level once, for contexts of one level never interrupt each other: the deepest of them, and what the core pushes on top"""
    rows, levels, low = [], sorted({c.level for c in m.contexts}), under(m)
    for level in levels:
        here = [c for c in m.contexts if c.level == level]
        n, way = max(((low[c.name] + n, way) for c in here for n, way in [deepest(m, m.fns[c.entry])]), key=lambda w: w[0])
        if m.core == "avr":
            n += 2 if level != levels[-1] else 0                     # the way back; nothing interrupts the highest level
        else:
            floats = any(m.fns[f].floats for c in here for f in reached(m, m.fns[c.entry]))    # one context of a level can follow another
            n = -(-n // 8) * 8 + (104 if floats else 32)             # without a new entry. A fault interrupts the highest level too
        rows.append((" > ".join(way), n))
    return sum(n for _, n in rows), rows


# ---- the time

def reach(f, k, without=None, edges=None):
    """the blocks that some way from b<k> comes to, b<k> too, without passing one block"""
    seen, new = set(), [k]
    while new:
        u = new.pop()
        if u not in seen and u != without:
            seen.add(u)
            new += f.blocks[u].to if edges is None else edges(u)
    return seen


def loops(f):
    """for each head of a loop its blocks: all that lead back to it without passing it"""
    if f.rings is None:
        f.rings = {}
        for h, b in enumerate(f.blocks):
            if b.bound is not None:
                back = [u for u in reach(f, 0) if h in f.blocks[u].to and (u == h or u not in reach(f, 0, h))]
                f.rings[h] = {h} | {u for u in range(len(f.blocks)) if any(v in reach(f, u, h) for v in back if v != h)}
    return f.rings


def once(m, b, most):
    """one pass through a block; at the upper end each line of the flash in which it lies, and each of its reads, waits"""
    here = b.least
    if most:
        here = b.most + m.waits * ((b.at + b.size - 1) // m.line - b.at // m.line + 1 + b.reads)
    return here + (time(m, m.fns[b.calls], most) if b.calls else 0)


def longest(m, f, start, nodes, most, stops):
    """from the beginning of block `start` on, inside `nodes`: the longest way back to it, and the longest ways out, by the edge that
    they take; (u, None) is the end of a way in block u"""
    inner, dist, turn, out = {h: n for h, n in loops(f).items() if h in nodes and h != start and n <= nodes}, {start: 0}, NEVER, {}
    outer = {h: n for h, n in inner.items() if not any(h in o and h != g for g, o in inner.items())}
    hidden = {u for h, n in outer.items() for u in n if u != h}
    order, new = [], [u for u in nodes if u not in hidden]

    def after(u):
        """the edges out of a block, or out of the loop that begins there, with the length from its beginning"""
        if u in outer:
            back, ways = longest(m, f, u, outer[u], most, stops)
            turns = f.blocks[u].bound * back if back > 0 else 0
            return {e: n + turns for e, n in ways.items()}
        here = once(m, f.blocks[u], most)
        if f.blocks[u].wait and u not in stops:                      # the later run begins at the entry again
            here += once(m, f.blocks[0], most)
        return {(u, None): here} if u in stops else {(u, v): here for v in f.blocks[u].to}
    edges = {u: after(u) for u in new}
    while new:                                                       # each block after all that lead to it; there is no ring left
        ready = [u for u in new if not any(v == u and w in new for w in new for _, v in edges[w] if v != start)]
        if not ready:
            raise ValueError(f"{f.name} has a loop without a bound, or with two ways in")
        order += ready
        new = [u for u in new if u not in ready]
    for u in order:
        for (v, w), n in edges[u].items() if u in dist else ():
            n += dist[u]
            if w == start:
                turn = max(turn, n)
            elif w is None or w not in nodes:
                out[v, w] = max(out.get((v, w), NEVER), n)
            else:
                dist[w] = max(dist.get(w, NEVER), n)
    return turn, out


def time(m, f, most):
    """the longest way from the entry to a return; a way that ends the program does not count"""
    if f.c:
        return f.budget
    if most not in f.times:
        ends = {u for u, b in enumerate(f.blocks) if b.end == "ret"}
        f.times[most] = max(longest(m, f, 0, reach(f, 0), most, ends)[1].values(), default=NEVER)
    return f.times[most]


def section(m, f, up, most):
    """the longest way from the raise of a mask to its own restore, whatever is raised and restored between them"""
    found, downs = [NEVER], {u for u, b in enumerate(f.blocks) if b.down == up.split()[0]}
    for k, b in enumerate(f.blocks):
        if b.up == up:
            nodes = reach(f, k, edges=lambda u: [] if u in downs else f.blocks[u].to)
            found += longest(m, f, k, nodes, most, downs)[1].values()
    return max(found)


def both(count):
    ends = [count(most) for most in (False, True)]
    return "none" if NEVER in ends or EVER in ends else f"{ends[0]}..{ends[1]}"


def answer(lines):
    m = read(lines)
    if defect(m):
        return ["defect: " + defect(m)]
    out = [f"{p.name} {sum(r.size for r in m.rows if p.at <= r.at < p.at + p.size and r.kind != 'free')} of {p.size}" for p in m.memories]
    need, rows = stack(m)
    out.append(f"stack {need} of {m.stack}: " + ", ".join(f"{way} {n}" for way, n in rows))
    for f in m.fns.values():
        if not f.c:
            out.append(f"time {f.name} " + both(lambda most: time(m, f, most)))
            for up in sorted({b.up for b in f.blocks if b.up}, key=lambda up: int(up.split()[0])):
                out.append(f"section {f.name} {up} " + both(lambda most: section(m, f, up, most)))
    return out


def main():
    names = [a for a in sys.argv[1:] if a[:2] != "--"]
    if len(names) != 1:
        sys.exit(__doc__)
    images, bad = [], 0
    for line in open(names[0], encoding="utf-8").read().split("\n"):
        if line[:6] == "image ":
            images.append((line[6:], [], []))
        elif line and line[0] != "#":
            images = images or [(names[0], [], [])]                  # a map as a build writes it
            images[-1][2 if line[0] == "=" else 1].append(line[2:] if line[0] == "=" else line)
    for name, record, want in images:
        got = answer(record)
        bad += got != want
        if "--check" not in sys.argv or got != want:
            print(name, *got, *["expected", *want] * ("--check" in sys.argv), sep="\n  ")
    if "--check" in sys.argv:
        print(f"{len(images)} images, {bad} differ")
        sys.exit(bad > 0)


if __name__ == "__main__":
    main()
