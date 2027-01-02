#!/usr/bin/env python3
"""Reference for 16.4 of quartzite 1.0: what a store into one field of a register writes into the fields beside it. Python 3, standard library only.

usage: python3 -I fields.py             prints for each access kind the bit that a store beside it writes
       python3 -I fields.py --check     goes through all registers of three fields of one bit, all their bits, all stores and all that the hardware
                                        can do between the load and the store; and shows that every other choice of a bit goes wrong
"""
import itertools
import sys

KINDS = "rw ro wo w1c w0c w1s rc _".split()                                  # `_`: a bit that nobody has named; it keeps what it has


def beside(kind, read):
    """The bit that is stored into a field beside the one that is meant; `read`: what the load has given."""
    return {"w1c": 0, "w1s": 0, "w0c": 1}.get(kind, read)


def refused(kinds, target):
    """A field that a load cannot show, or changes, stands beside: then only a store of the whole register is a step."""
    return any(k in ("wo", "rc") for i, k in enumerate(kinds) if i != target)


def after_store(kind, bit, written):
    """The hardware: what is in a field of this kind when `written` is stored over `bit`."""
    return {"rw": written, "wo": written, "_": written, "ro": bit, "rc": bit, "w1c": bit & ~written & 1, "w0c": bit & written, "w1s": bit | written}[kind]


def moves(kind, bit):
    """What the hardware can make of a bit between the load and the store."""
    return [0, 1] if kind in ("ro", "w1c", "w0c", "rc") else [0, bit] if kind == "w1s" else [bit]


def search(rule):
    """The first register in which a store changes a field that was not meant, and how many cases there are."""
    cases = 0
    for kinds in itertools.product(KINDS, repeat=3):
        for target in range(3):
            if refused(kinds, target) or kinds[target] in ("ro", "rc", "_"):
                continue
            for bits in itertools.product((0, 1), repeat=3):
                loaded = [0 if k == "wo" else b for k, b in zip(kinds, bits)]
                for now in itertools.product(*(moves(k, b) for k, b in zip(kinds, bits))):
                    for value in (0, 1):
                        cases += 1
                        word = [value if i == target else rule(k, loaded[i]) for i, k in enumerate(kinds)]
                        for i, k in enumerate(kinds):
                            if i != target and after_store(k, now[i], word[i]) != now[i]:
                                return "%s: a store of %d into field %d changes field %d from %d" % (" ".join(kinds), value, target, i, now[i]), cases
    return None, cases


def main(args):
    if args != ["--check"]:
        for k in KINDS:
            print("%-4s %s" % (k, "the register is stored as a whole" if k in ("wo", "rc") else beside(k, "what was read")))
        return bool(args)
    bad, cases = search(beside)
    print("%d cases: %s" % (cases, bad or "no other field changes"))
    for k in ("w1c", "w0c", "w1s", "rw", "_"):
        for name, other in (("0", lambda r: 0), ("1", lambda r: 1), ("what was read", lambda r: r)):
            if other(0) == beside(k, 0) and other(1) == beside(k, 1):
                continue
            wrong, _ = search(lambda kind, read: other(read) if kind == k else beside(kind, read))
            bad = bad or (None if wrong else "%s written as %s is not found" % (k, name))
            print("  %s written as %s: %s" % (k, name, wrong or "NOT FOUND"))
    return bad is not None


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
