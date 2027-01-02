#!/usr/bin/env python3
"""Reference for page 15 of quartzite 1.0: a `retained` value, and every reset that can come between two of its stores.
Python 3, standard library only.

usage: python3 -I retained.py <file>             prints every program of the file with its result
       python3 -I retained.py --check <file>     compares every result with the lines that stand behind it (`= ..`)
       python3 -I retained.py --search           goes through every history of writes, resets and losses of power
       python3 -I retained.py --wrong            does the same with wrong versions: each of them has to lose a value

A value lies in memory twice, each time with a check word: the CRC-32 of 14.7 over the text of its name and type, then the bytes of the value, stored with
the low byte first. A write stores the words of one copy and its check word, then those of the other copy. A start reads both copies, takes the first one
that is right and stores it over the other, whether that one is right or not; if none is right, both get the first value of the text.

A program is one start and a few writes; a blank line ends it, `#` starts a comment:
  retained <text> = <bytes>         the text, `motor(board.fan).tries:u8`, and the first value as bytes in hex, as they lie in the RAM
  a <bytes> check <bytes>           what the start finds in the first copy; `b ..` in the other one
  gaps <position> ..                bytes of a layout that belong to no field, counted from 0: they are stored as 00, whatever the core holds there
  write <bytes>                     the program changes the value to this one: by `=`, by `feed`, or by the new beginning with a mode
  store <position> <bytes>          it stores into one field or element: the whole value is stored again
  lend                              it hands the value over with `&mut`: refused, for the function could not renew the check word
Each line of the result: `refused Q43014` alone, or `value <bytes>`, what the program reads behind the start, then the stores `a <bytes> check <bytes>` and `b ..` in their order.

The search. A reset can come behind each single store, in the start too; the memory keeps its words then. When the power was lost, each word can be
anything. To hold: after a reset the value is that of the last write that ended, or that of a write which a reset cut off since; the program has seen it
when its start has ended, and from then on each start gives the same one until the next write. It is the first value of the text at the first start,
after a loss of power, and as long as nothing was written."""
import itertools
import sys

WORDS = 2                                           # the words of a value: several, so that a mixture of two values can arise
JUNK, FIRST = "junk", "first"
RULE = dict(one_by_one=True, copies=2, check=True, mend=True)


def right(cells, rule):
    """The value of a copy, or None. The words of a value are numbered values here: a copy is right when all are of one value, the check word too."""
    whole = cells[0] != JUNK and len(set(cells[:WORDS])) == 1 and (cells[WORDS] == ("check", cells[0]) or not rule["check"])
    return cells[0] if whole else None


def stores(copy, value):
    return [(copy, i, value) for i in range(WORDS)] + [(copy, WORDS, ("check", value))]


def write(value, rule):
    first, second = stores(0, value), stores(1, value)[:3 * (rule["copies"] - 1)]
    return first + second if rule["one_by_one"] else [s for pair in zip(first, second) for s in pair]


def start(memory, rule):
    """(the value that the program sees, the stores of the start)"""
    for q in range(rule["copies"]):
        value = right(memory[q], rule)
        if value is not None:
            return value, stores(1 - q, value) if rule["mend"] and rule["copies"] == 2 else []
    return FIRST, stores(0, FIRST) + stores(1, FIRST)


def search(rule):
    """All states are visited. The values in memory are renumbered in the order in which they stand there; a state knows which of them may be given."""
    def put(memory, may, running):
        names, seen_values = {FIRST: FIRST, JUNK: JUNK}, []
        for c in (c[1] if isinstance(c, tuple) else c for cells in memory for c in cells):
            if c not in names:
                names[c] = len(seen_values)
                seen_values.append(c)
        cells = tuple(tuple(("check", names[c[1]]) if isinstance(c, tuple) else names[c] for c in part) for part in memory)
        state = cells, frozenset(names[v] for v in may if v in names), running
        if state not in seen:
            seen.add(state)
            todo.append(state)

    def carry_out(memory, steps, may, running):
        """A reset can come behind each store."""
        memory = [list(part) for part in memory]
        for copy, i, word in steps:
            memory[copy][i] = word
            put(memory, may, False)
        return memory
    seen, todo = set(), []
    for dirt in itertools.product((JUNK, 1, ("check", 1)), repeat=2 * (WORDS + 1)):              # after a loss of power, with pieces of an old value
        memory = dirt[:WORDS + 1], dirt[WORDS + 1:]
        if all(right(part, RULE) is None for part in memory):
            put(memory, {FIRST}, False)
    while todo:
        memory, may, running = todo.pop()
        put(memory, may, False)                     # a reset while nothing is stored
        if running:
            memory = carry_out(memory, write("new", rule), may | {"new"}, True)
            put(memory, {"new"}, True)
            continue
        value, steps = start(memory, rule)
        if value not in may:
            return len(seen), "a start gives %s" % ("the first value of the text" if value == FIRST else "a value that is no longer right")
        put(carry_out(memory, steps, may, False), {value}, True)
    return len(seen), None


WRONG = [("one copy only", dict(copies=1)), ("no check word", dict(check=False)), ("the words of both copies in turn", dict(one_by_one=False)),
         ("the start does not mend the other copy", dict(mend=False))]


def check_word(text, value):
    crc = 0xFFFFFFFF
    for byte in text.encode("ascii") + value:
        crc ^= byte
        for _ in range(8):
            crc = crc >> 1 ^ (0xEDB88320 if crc & 1 else 0)
    return (crc ^ 0xFFFFFFFF).to_bytes(4, "little")


def result(lines):
    words = [x.split() for x in lines]
    text, first = words[0][1], bytes.fromhex("".join(words[0][3:]))
    show = lambda value: " ".join("%02x" % x for x in value)
    copy = lambda name, value: "%s %s check %s" % (name, show(value), show(check_word(text, value)))
    found = {}
    for w in words[1:]:
        if w[0] in "ab":
            k = w.index("check")
            found[w[0]] = bytes.fromhex("".join(w[1:k])), bytes.fromhex("".join(w[k + 1:]))
    if ["lend"] in words:
        return ["refused Q43014"]
    gaps = {int(x) for w in words if w[0] == "gaps" for x in w[1:]}
    clean = lambda value: bytes(0 if k in gaps else x for k, x in enumerate(value))
    out, value, first = [], None, clean(first)
    for name in "ab":
        if value is None and found[name][1] == check_word(text, found[name][0]):
            value = found[name][0]
            out = ["value " + show(value), copy("ba"["ab".index(name)], value)]
    if value is None:
        value = first
        out = ["value " + show(first), copy("a", first), copy("b", first)]
    for w in words[1:]:
        if w[0] in ("write", "store"):
            at, new = (int(w[1]), w[2:]) if w[0] == "store" else (0, w[1:])
            new = bytes.fromhex("".join(new))
            value = clean(value[:at] + new + value[at + len(new):])
            out += [copy(name, value) for name in "ab"]
    return out


def read(path):
    """The programs of a file: (their lines, the lines of their result)."""
    out, cur = [], ([], [])
    for raw in open(path).read().splitlines() + [""]:
        line = raw.split("#")[0].strip()
        if line:
            cur[line.startswith("= ")].append(line[2:] if line.startswith("= ") else line)
        elif cur[0]:
            out.append(cur)
            cur = ([], [])
    return out


def main(args):
    if args == ["--wrong"]:
        found = [(name, search(dict(RULE, **change))[1]) for name, change in WRONG]
        for name, bad in found:
            print("%-42s %s" % (name, bad or "holds"))
        return any(bad is None for _, bad in found)
    if args == ["--search"]:
        states, bad = search(RULE)
        print("%s, %d states" % (bad or "holds for every history", states))
        return bad is not None
    if not args or args[0] == "--check" and len(args) != 2:
        print(__doc__)
        return 2
    programs, bad = read(args[-1]), 0
    for lines, want in programs:
        got = result(lines)
        if args[0] != "--check":
            print("\n".join(lines + ["= " + x for x in got]) + "\n")
        elif got != want:
            bad += 1
            print("\n".join(lines) + "\n  expected: %s\n  computed: %s" % ("; ".join(want), "; ".join(got)))
    if args[0] == "--check":
        print("%d programs, %d differ" % (len(programs), bad))
    return bad > 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
