#!/usr/bin/env python3
"""Makes random maps of images, asks image_sums.py for its answers, and lets image_sums_attack.c mark every byte and go every way.
One map in eight has a row or a block that lies wrong. The calls that the reference names for the stack are added up here once more.
usage: python3 -I image_sums_attack.py <seed> <images> [a wrong version of image_sums.py]"""
import hashlib
import importlib.util
import os
import random
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))


def load(path):
    spec = importlib.util.spec_from_file_location("sums_under_test", path)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def built(name):
    """the C program, under the sum of its source, so that an old one never runs"""
    source = os.path.join(HERE, name + ".c")
    out = os.path.join(tempfile.gettempdir(), "image_sums_build", name + "_" + hashlib.sha256(open(source, "rb").read()).hexdigest()[:12])
    if not os.path.exists(out):
        os.makedirs(os.path.dirname(out), exist_ok=True)
        subprocess.run(["gcc", "-O2", "-o", f"{out}.{os.getpid()}", source], check=True)
        os.replace(f"{out}.{os.getpid()}", out)
    return out


class Body:
    """grows the blocks of one function from sequences, branches, loops, waits and sections"""

    def __init__(self, r, callees, room, returns):
        self.r, self.callees, self.room, self.loops, self.sections, self.blocks = r, callees, room, 0, 0, []
        first = last = self.block()
        for _ in range(r.randrange(0, 4)):
            last = self.piece(last, 0, None, False)
        if returns:
            self.blocks[last]["end"] = "ret"
        else:
            last = self.follow(last) if last == first else last
            self.blocks[last]["bound"] = "unbounded"
            self.blocks[last]["to"] = [last]

    def block(self, up=None, down=None):
        r = self.r
        least = r.choice([1, 2, 3, 5, 8, 13, 40])
        self.blocks.append(dict(bound=None, up=up, down=down, size=2 * r.randrange(1, 14), least=least, most=least + r.choice([0, 0, 1, 2, 9]),
                                reads=r.choice([0, 0, 0, 1, 2]), call=r.choice(self.callees) if self.callees and r.random() < .2 else None,
                                starts=None, depth=4 * r.randrange(0, 8), end=None, to=[]))
        return len(self.blocks) - 1

    def follow(self, *before, up=None, down=None):
        k = self.block(up, down)
        for b in before:
            self.blocks[b]["to"].append(k)
        return k

    def piece(self, at, depth, loop, masked):
        """what follows block `at`; gives the block that is still open. loop: the blocks that leave the loop around it, and its head"""
        r, k = self.r, self.r.random()
        if len(self.blocks) > self.room or depth > 3 or k < .15:
            return self.follow(at)
        if k < .45:
            yes, no = self.follow(at), self.follow(at) if r.random() < .6 else None
            for _ in range(r.randrange(0, 2)):
                yes = self.piece(yes, depth + 1, loop, masked)
            if r.random() < .25 and not masked:                            # this branch ends the function, the program or a turn of the loop
                how = r.choice(["ret", "trap", "break", "again"])
                if how in ("ret", "trap") or loop is None:
                    self.blocks[yes]["end"] = "trap" if how == "trap" or loop is None else "ret"
                elif how == "break":
                    loop[0].append(yes)
                else:
                    self.blocks[yes]["to"].append(loop[1])
                return self.follow(no if no is not None else at)
            return self.follow(yes, no if no is not None else at)
        if k < .75 and self.loops < 3:
            self.loops += 1
            head, leaves = self.follow(at), []
            self.blocks[head]["bound"] = r.choice([0, 1, 1, 2, 3])
            last = head
            for _ in range(r.randrange(0, 3)):
                last = self.piece(last, depth + 1, (leaves, head), masked)
            self.blocks[last]["to"].append(head)
            leaves.append(r.choice([head, last]))
            return self.follow(*dict.fromkeys(leaves))
        if k < .93 and self.sections < 3:
            self.sections += 1
            number = self.sections
            if r.random() < .2:
                return self.follow(at, up=number, down=number)
            last = self.follow(at, up=number)
            for _ in range(r.randrange(0, 3)):
                last = self.piece(last, depth + 1, None, True)
            return self.follow(last, down=number)
        if not masked and not self.blocks[at]["up"] and not self.blocks[at]["to"]:
            self.blocks[at]["end"] = "wait"
        return self.follow(at)


def starter(r, callees, names):
    """a function of the runtime that starts these contexts, each at a block of its own"""
    body = Body(r, callees, 4, returns=True)
    while len(body.blocks) < len(names):
        body = Body(r, callees, 4, returns=True)
    for b, name in zip(r.sample(body.blocks, len(names)), names):
        b["call"], b["starts"] = None, name
    return dict(c=False, frame=max([4 * r.randrange(0, 12)] + [b["depth"] for b in body.blocks if b["starts"]]), floats=False, blocks=body.blocks)


def image(r, room=12):
    """core, line, waits, memories, rows, functions, contexts"""
    core, fns, names = r.choice(["thumbv7em", "thumbv7em", "thumbv6m", "avr", "avr"]), {}, []

    def function(name, callees, room, returns=True):
        fns[name] = dict(c=False, frame=4 * r.randrange(0, 24), floats=r.random() < .15, blocks=Body(r, callees, room, returns).blocks)
    for k in range(r.choice([1, 1, 2])):
        if r.random() < .3:
            fns[f"c{k}"] = dict(c=True, frame=4 * r.randrange(0, 40), floats=r.random() < .3, budget=r.randrange(5, 200), blocks=[], pieces=[])
    contexts, tasks = [("main", 0, "main")], [(f"t{k}", r.choice([1, 1, 2, 3])) for k in range(r.choice([0, 1, 2, 3, 4]))]
    callees = list(fns)
    for k in range(r.choice([1, 2, 3])):                                   # some of these are called, and are the functions of tasks too
        function(f"f{k}", callees[-3:], r.choice([4, 8, room]))
        names.append(f"f{k}")
        callees.append(f"f{k}")
    contexts += [(t, level, r.choice(names)) for t, level in tasks]
    if core == "avr" and tasks:                                            # a handler starts the tasks at its end, a signal in a task does it too
        fns["tail"] = starter(r, callees[-1:], [t for t, _ in tasks])
        for k in range(r.choice([1, 2])):
            function(f"h{k}", callees[-2:], 4)
            r.choice(fns[f"h{k}"]["blocks"])["call"] = "tail"
            contexts.append((f"h{k}", 7, f"h{k}"))
        for name in names[1:] if r.random() < .5 else []:                  # f0 is called by others, and tail calls the last one
            if not any(b["call"] == name for b in fns["tail"]["blocks"]) and name not in [b["call"] for f in fns.values() for b in f["blocks"]]:
                r.choice(fns[name]["blocks"])["call"] = "tail"
    elif core != "avr":                                                    # each level of tasks has an interrupt of its own that starts them
        for level in sorted({level for _, level in tasks}):
            if r.random() < .6:
                fns[f"run{level}"] = starter(r, callees[-1:], [t for t, l in tasks if l == level])
                contexts.append((f"run{level}", level, f"run{level}"))
    function("main", callees[-2:] + ["tail"] * (core == "avr" and bool(tasks)), 3, returns=False)
    if r.random() < .3:                                                    # a task of the background
        contexts.append(("bg", 0, r.choice(names)))
        b = r.choice(fns["main"]["blocks"])
        b["call"], b["starts"], fns["main"]["frame"] = None, "bg", max(fns["main"]["frame"], b["depth"])
    flash, ram = (0, 0x00800100) if core == "avr" else (0x08000000, 0x20000000)
    rows = [[flash, 4 * r.randrange(1, 60), "table", "vectors start"]]
    at = flash + rows[0][1]
    for name, f in fns.items():
        if r.random() < .3:
            rows.append([at, 2 * r.randrange(1, 5), r.choice(["gap", "const text.t main.qz:9"]), None])
            at += rows[-1][1]
        start = at
        if f["c"]:
            at += 2 * r.randrange(1, 40)
        else:
            f["pieces"] = []
            for b in f["blocks"]:
                for what in ([None] if r.random() < .15 else []) + [b]:   # a pool in front of the block
                    size = what["size"] if what else 2 * r.randrange(1, 5)
                    f["pieces"].append([at, size, what])
                    at += size
                if b["call"] and r.random() < .5:
                    f["frame"] = max(f["frame"], b["depth"])
        rows.append([start, at - start, "c" if f["c"] else "code", name])
    size = at - flash + r.choice([0, 0, 2, 100])
    if size > at - flash:
        rows.append([at, size - (at - flash), "free", None])
    stack, more = 8 * r.randrange(1, 60), 4 * r.randrange(0, 9)
    ram_rows = [[ram, stack, "stack", None], [ram + stack, more, "static n main.qz:3", None], [ram + stack + more, 64, "free", None]]
    memories = [("flash", flash, size), ("sram1", ram, stack + more + 64)]
    rows += [x for x in ram_rows if x[1]]
    if r.random() < .125:                                                  # something lies wrong
        spoiled = [x for f in fns.values() for x in f["pieces"]] if r.random() < .4 else rows
        k, by = r.randrange(len(spoiled)), r.choice([-2, -2, 2, 2, 20])
        if spoiled is rows and r.random() < .3:
            del rows[k]
        elif r.random() < .5:
            spoiled[k][0] = max(0, spoiled[k][0] + by)
        else:
            spoiled[k][1] = max(1, spoiled[k][1] + by)
    if r.random() < .3:
        r.shuffle(contexts)
    return core, r.choice([1, 8, 16, 32]), r.choice([0, 1, 4, 5]), memories, rows, fns, contexts


def written(core, line, waits, memories, rows, fns, contexts):
    out = [f"map 1 {core} 3f9ac1d2"]
    for k, (name, at, size) in enumerate(memories):
        out.append(f"memory {name} 0x{at:08x} {size}" + (f" line {line} waits {waits}" if k == 0 else ""))
    out += [f"context {n} level {l} {e}" for n, l, e in contexts]
    for at, size, kind, name in rows:
        if kind not in ("c", "code"):
            out.append(f"0x{at:08x} {size} {kind}" + (f" {name}" if name else ""))
            continue
        f, floats = fns[name], " floats" if fns[name]["floats"] else ""
        if f["c"]:
            out.append(f"0x{at:08x} {size} c {name} filter.o stack {f['frame']} budget {f['budget']}{floats}")
            continue
        out.append(f"0x{at:08x} {size} code {name} main.qz:{len(out)} frame {f['frame']}{floats}")
        k = 0
        for at, size, b in f["pieces"]:
            if b is None:
                out.append(f"  0x{at:08x} {size} pool")
                continue
            head = "" if b["bound"] is None else " unbounded" if b["bound"] == "unbounded" else f" bound {b['bound']}"
            head += (f" up {b['up']} " + (f"level {b['size'] % 4}" if b["size"] % 3 else "all") if b["up"] else "") + (f" down {b['down']}" if b["down"] else "")
            tail = b["end"] if b["end"] in ("ret", "trap") else ("wait " if b["end"] else "") + "-> " + " ".join(f"b{t}" for t in b["to"])
            goes = f" calls {b['call']} at {b['depth']}" if b["call"] else f" starts {b['starts']} at {b['depth']}" if b["starts"] else ""
            out.append(f"  0x{at:08x} {size} b{k}{head} {b['least']}..{b['most']}" + (f" reads {b['reads']}" if b["reads"] else "") + f"{goes} {tail}")
            k += 1
    return out


def numbers(ident, core, line, waits, memories, rows, fns, contexts, answer):
    """the same for the C program, with what the reference says. A flash block is counted where its line of the map says that it lies"""
    index, who = {name: k for k, name in enumerate(fns)}, [n for n, _, _ in contexts]
    started = {b["starts"] for f in fns.values() for b in f["blocks"]}
    out = [f"I {ident} {int(core != 'avr')} {line} {waits} {len(memories)} {len(rows)} {len(fns)} {len(contexts)}"]
    out += [f"{at} {size}" for _, at, size in memories]
    out += [f"{at} {size} {index[name] if kind in ('c', 'code') else -1} {int(kind == 'free')}" for at, size, kind, name in rows]
    for f in fns.values():
        where = [(at, size) for at, size, b in f["pieces"] if b]
        out.append(f"{int(f['c'])} {f['frame']} {int(f['floats'])} {f['budget'] if f['c'] else 0} {len(where)} {len(f['pieces'])}")
        for b, (at, size) in zip(f["blocks"], where):
            bound = {None: -1, "unbounded": -2}.get(b["bound"], b["bound"])
            out.append(" ".join(str(x) for x in [bound, b["up"] or 0, b["down"] or 0, at, size, b["least"], b["most"], b["reads"], index[b["call"]] if b["call"] else -1,
                                                 who.index(b["starts"]) if b["starts"] else -1, b["depth"], {None: 0, "ret": 1, "trap": 2, "wait": 3}[b["end"]], len(b["to"]), *b["to"]]))
        out += [f"{at} {size}" for at, size, _ in f["pieces"]]
    out += [f"{l} {index[e]} {int(n in started)}" for n, l, e in contexts]
    if answer[0][:7] == "defect:":
        w = answer[0].split()
        return out + [f"X {int(w[1], 16)} {w[3] if w[2] == 'has' else -1}", "E"]
    for a in answer:
        w = a.split()
        ends = "-1 -1" if w[-1] == "none" else w[-1].replace("..", " ")
        if w[0] == "stack":
            out.append(f"K {w[1]}")
        elif w[0] == "time":
            out.append(f"T {index[w[1]]} {ends}")
        elif w[0] == "section":
            out.append(f"S {index[w[1]]} {w[2]} {ends}")
        else:
            out.append(f"U {[n for n, _, _ in memories].index(w[0])} {w[1]}")
    return out + ["E"]


def complete(core, line, waits, memories, rows, fns, contexts, answer):
    """every number is there, and the calls that are named for the stack need what stands there"""
    want = {("time", n) for n, f in fns.items() if not f["c"]} | {("section", n, str(b["up"])) for n, f in fns.items() for b in f["blocks"] if b["up"]}
    if answer[0][:7] == "defect:":
        return True
    got, total = [tuple(a.split()[:3 if a[:4] == "sect" else 2]) for a in answer if a.split()[0] in ("time", "section")], 0
    said = [a for a in answer if a[:6] == "stack "][0]
    levels = sorted({l for _, l, _ in contexts})
    ways = [w.rsplit(" ", 1) for w in said.split(": ")[1].split(", ")]
    if sorted(got) != sorted(want) or len(ways) != len(levels) or len(answer) != len(got) + 1 + len(memories):
        return False
    back, starts = 2 if core == "avr" else 0, {b["starts"]: (name, b["depth"]) for name, f in fns.items() for b in f["blocks"] if b["starts"]}

    def under(name, level):
        """how deep this function can stand on an interrupt of this level or a higher one"""
        entered = [0 for c, l, e in contexts if e == name and l >= level and c not in starts]
        return entered + [d + b["depth"] + back for g, f in fns.items() for b in f["blocks"] if b["call"] == name for d in under(g, level)]
    for level, (way, n) in zip(levels, ways):
        way = way.split(" > ")
        low = [d + starts[c][1] + back for c, l, e in contexts if l == level and e == way[0] and c in starts for d in under(starts[c][0], level)]
        need = max(low + [0]) + fns[way[-1]]["frame"]
        for a, b in zip(way, way[1:]):
            need += max((x["depth"] + back for x in fns[a]["blocks"] if x["call"] == b), default=-10 ** 9)
        if int(n) - need not in ((0, 2) if core == "avr" else (32, 36, 104, 108)):
            return False
        total += int(n)
    return total == int(said.split()[1])


def main():
    seed, count = int(sys.argv[1]), int(sys.argv[2])
    m = load(sys.argv[3] if len(sys.argv) > 3 else os.path.join(HERE, "image_sums.py"))
    r, out, kept, crashed, wrong, spoiled = random.Random(seed), [], {}, 0, 0, 0
    for k in range(count):
        i = image(r)
        text = written(*i)
        try:
            said = m.answer(text)
            out += numbers(k, *i, said)
            wrong += not complete(*i, said)
        except Exception:
            crashed += 1
            continue
        spoiled += said[0][:7] == "defect:"
        kept[k] = text + said if k < 2000 else None
    got = subprocess.run([built("image_sums_attack")], input="\n".join(out) + "\n", text=True, capture_output=True, check=True).stdout
    for l in got.split("\n")[:-2][:1]:
        print("\n".join(kept.get(int(l.split()[1].strip(",:"))) or []))
    print(got.rstrip("\n") + f", {spoiled} with a wrong byte, {wrong} with wrong calls, {crashed} without an answer", flush=True)
    sys.exit(" 0 differ" not in got or crashed + wrong > 0)


if __name__ == "__main__":
    main()
