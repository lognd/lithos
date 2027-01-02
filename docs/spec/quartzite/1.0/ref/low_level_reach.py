#!/usr/bin/env python3
"""Looks for a counterexample to the rules of page 23a about what low_level_orders.c does not have: slots, tables, resets, calls and rings. For
all short programs it makes every code that a rule allows, runs lines and code on a small machine, and compares what they show.

usage: python3 -I low_level_reach.py [<most lines of a program with a slot, 5 if nothing is said>]

Each part runs with the rule of the page, which must not have a counterexample, and with weaker ones, which must have some.
  slot    one slot of one byte. S store a new number, L load it, K @keep(address): the callee keeps the address, G @give(address): the callee
          adds 1 to the byte, B @bump(): adds 1 to the byte whose address was kept, if there is one, N @none(). Every call gives what it saw.
          k is @keep with its line in the place of the call
  const   L loads `table[i]`, C calls a function that ends the program if i is 4 or more, V is another border; some of them may stand under
          `if i < 4`. The table has 4 entries, i goes from 0 to 5, and behind the table lies a register that notices a load
  reset   stores to two bytes of a `retained` item, and a reset between any two of them
  call    L and S load and store one byte by plain lines, E is an event, M and O raise and restore `all`, T and D start a transfer and see its
          end, R is a call, a start or a `ret`. Another context or the transfer reads or writes the byte once, at any moment that is open to it.
          A back end that puts a function in the place of its call loses the borders R, so a race must not be able to hide behind one
  ring    a release loads the two bytes a and b of its part by plain lines, V is a border in it. When the hardware comes back to this part
          it writes a, then b, at any two moments"""
import itertools
import sys


# ---- slots

def lines_run(program):
    """what the lines show: every number that is loaded, and what every call has seen"""
    return run([(k, i, None) for i, k in enumerate(program)])


def run(code):
    """code: (word, number, where the loaded value goes); the slot begins with a number that nobody has written"""
    byte, kept, seen, loaded = "x", False, [], {}
    for word, n, to in code:
        if word == "S":
            byte = ("c", n, 0)
        elif word == "W":                                            # a value that the code has loaded goes back
            byte = loaded[n]
        elif word == "L":
            loaded[n] = byte
            seen.append((n, byte))
        elif word == "l":
            loaded[to] = byte
        elif word == "=":                                            # the value of load n of the lines comes from here
            seen.append((n, loaded[to] if isinstance(to, str) else ("c", to, 0)))
        else:
            hit = word == "G" or word == "B" and kept or word == "K"
            seen.append((n, byte if hit else None))
            kept |= word in "Kk"
            if word == "G" or word == "B" and kept:
                byte = byte[:2] + (byte[2] + 1,) if byte != "x" else ("x", 0, 1)
    return sorted(seen, key=lambda s: s[0])


def parts(program, border, all_count=True):
    """the stretches of the slot: lists of (word, number); a call that is a border stands alone"""
    out, left = [[]], False
    for i, k in enumerate(program):
        left |= k in "KGk" if all_count else k in "KG"
        if k in "KGBNk" and border(k, left):
            out += [[(k, i)], []]
        else:
            out[-1].append((k, i))
    return out


def codes(part):
    """every code of this stretch with at most one access more than its lines, that alone gives the same values and leaves the same byte"""
    calls, loads, stores = [t for t in part if t[0] in "KGBNk"], [n for k, n in part if k == "L"], [n for k, n in part if k == "S"]
    if len(part) == 1 and calls or not loads + stores:
        return [[(k, n, None) for k, n in part]]
    want, byte = {}, "x"
    for k, n in part:
        byte = n if k == "S" else byte
        want.update({n: byte} if k == "L" else {})
    words = ["l"] + [("S", n) for n in stores] + ["W"] * bool(stores)
    out = []
    for size in range(len(loads + stores) + 2):
        for accesses in itertools.product(words, repeat=size):
            state, have, code = "x", {}, []
            for q, w in enumerate(accesses):
                if w == "l":
                    have[f"r{q}"] = state
                    code.append(("l", 0, f"r{q}"))
                elif w == "W":
                    if not have:
                        break
                    r = max(have)
                    state = have[r]
                    code.append(("W", r, None))
                else:
                    state = w[1]
                    code.append(("S", w[1], None))
            if len(code) < size or state != byte:
                continue
            ways = [[r for r, v in have.items() if v == want[n]] + [want[n]] * (want[n] != "x") for n in loads]
            for choice in itertools.product(*ways):
                for cut in itertools.combinations_with_replacement(range(size + 1), len(calls)):       # where the calls stand between the accesses
                    whole, at = [], 0
                    for (k, n), c in zip(calls, cut):
                        whole += code[at:c] + [(k, n, None)]
                        at = c
                    out.append(whole + code[at:] + [("=", n, v) for n, v in zip(loads, choice)])
    return out


def slots(most):
    rules = [("every call from the one on that gets the address is a border (the page)", lambda k, left: left, True),
             ("a function in the place of its call does not count as a call", lambda k, left: left and k != "k", False),
             ("only a call that gets the address is a border", lambda k, left: k in "KGk", False),
             ("no call is a border", lambda k, left: False, False)]
    failed = 0
    for name, border, good in rules:
        programs = tried = wrong = 0
        first = None
        for size in range(1, most + 1 if good else 4):
            for program in itertools.product("SLKGBNk", repeat=size):
                programs += 1
                want, known = lines_run(program), {}
                for whole in itertools.product(*[codes(p) for p in parts(program, border, "place" not in name)]):
                    code = [t for part in whole for t in part]
                    tried += 1
                    if run(code) != want:
                        wrong += 1
                        first = first or (" ".join(program), " ".join(f"{a}{b}" if a != "=" else "" for a, b, _ in code))
        failed += (wrong > 0) == good
        print(f"slot, {name}: {programs} programs, {tried} codes, {wrong} wrong" + (f"; lines {first[0]}, code {first[1]}" if first else ""), flush=True)
    return failed


# ---- tables

def tables():
    """the code has one load more than the lines, somewhere"""
    rules = [("made under the check, behind a load of the lines, or where every way leads to one before the next border (the page)", True),
             ("the same, but a call that can end the program is no border", False), ("made where some way leads to a load of the lines", False), ("made anywhere", False)]
    short, failed = [p for n in range(3) for p in itertools.product("LCV", repeat=n)], 0
    for number, (name, good) in enumerate(rules):
        programs = tried = wrong = 0
        first = None
        for before, inside, behind in itertools.product(short, [None] + short, short):
            if any(touched(before, inside, behind, i) for i in range(6)):
                continue                                                 # the lines themselves load from behind the table
            programs += 1
            for part, k in ((p, k) for p, lines in enumerate((before, inside, behind)) if lines is not None for k in range(len(lines) + 1)):
                code = [before, inside, behind]
                above, below = code[part][:k], code[part][k:]
                known = part == 1 or "L" in (before if part == 2 else ()) + above
                ways = [below + (inside or ()) + behind, below + behind] if part == 0 else [below]
                soon = ["L" in "".join(w).split("V")[0].split("V" if number == 1 else "C")[0] for w in ways]
                if not (known or all(soon) if number < 2 else known or any("L" in w for w in ways) if number == 2 else True):
                    continue
                code[part] = above + ("L",) + below
                tried += 1
                if any(touched(*code, i) for i in range(6)):
                    wrong += 1
                    first = first or f"lines {''.join(before) or '-'}, under the check {''.join(inside or '-')}, then {''.join(behind) or '-'}; " \
                        f"one more load in part {part + 1} behind {k} of its lines"
        failed += (wrong > 0) == good
        print(f"const, {name}: {programs} programs, {tried} codes, {wrong} touch the register" + (f"; {first}" if first else ""), flush=True)
    return failed


def touched(before, inside, behind, i):
    """does a run with this index load from behind the table"""
    for k in before + (inside if inside and i < 4 else ()) + behind:
        if k == "C" and i >= 4:
            return False                                                 # the call has ended the program
        if k == "L" and i >= 4:
            return True
    return False


# ---- resets

def resets():
    """stores of the lines, plain or volatile; a code of plain lines may be any that alone leaves the same two bytes"""
    failed = 0
    for name, volatile in (("volatile stores (the page)", True), ("plain stores", False)):
        programs = tried = wrong = 0
        for size in range(1, 5):
            for lines in itertools.product(((0, 1), (0, 2), (1, 1), (1, 2)), repeat=size):
                programs += 1

                def states(code):
                    m, out = [0, 0], {(0, 0)}
                    for b, v in code:
                        m[b] = v
                        out.add(tuple(m))
                    return out, tuple(m)
                seen, end = states(lines)
                for n in range(size + 1) if not volatile else [size]:
                    for code in itertools.product(sorted(set(lines)), repeat=n) if not volatile else [lines]:
                        now, last = states(code)
                        if last != end:
                            continue
                        tried += 1
                        wrong += not now <= seen
        failed += (wrong > 0) == volatile
        print(f"reset, {name}: {programs} programs, {tried} codes, {wrong} leave bytes that the lines never leave")
    # the two copies of 15.6, each a value and its check word: the start takes the first copy that is whole
    lost = 0
    for order in itertools.permutations([("v", 0), ("c", 0), ("v", 1), ("c", 1)]):
        copies, bad = [["old", "old"], ["old", "old"]], False
        for what, k in order:
            copies[k]["vc".index(what)] = "new"
            bad |= not any(v == c for v, c in copies)
        lost += bad
    failed += lost != 16
    print(f"reset, the two copies of 15.6 as plain stores: {lost} of 24 orders can lose both")
    return failed


# ---- calls

def calls():
    """is there a run with a race? With the lines of `lost` as borders and without them the answer has to be the same"""
    failed = 0
    for name, lost, good in (("a call, a start and a ret are gone (the page)", "R", True), ("a mask line is gone", "MO", False),
                             ("the events around a transfer are gone", "TD", False)):
        programs = differ = 0
        first = None
        for size in range(1, 7):
            for lines in itertools.product("LSREMOTD", repeat=size):
                text = "".join(lines)
                if "".join(k for k in text if k in "MO") not in ("", "MO") or "".join(k for k in text if k in "TD") not in ("", "TD"):
                    continue
                programs += 1
                for transfer in (False, True)[:1 + ("T" in text)]:
                    for writes in (False, True):
                        race = [any(open_at(text, g, transfer) and meets(text, g, writes, borders) for g in range(size + 1))
                                for borders in ("REMOTD", "".join(k for k in "REMOTD" if k not in lost))]
                        if race[0] != race[1]:
                            differ += 1
                            first = first or f"{text}, a {'transfer' if transfer else 'handler'} that {'writes' if writes else 'reads'}"
        failed += (differ > 0) == good
        print(f"call, {name}: {programs} programs, {differ} times a race hides" + (f"; {first}" if first else ""), flush=True)
    return failed


def open_at(text, g, transfer):
    """may it come before line g"""
    above = text[:g]
    return "T" in above and "D" not in above if transfer else not ("M" in above and "O" not in above)


def meets(text, g, writes, borders):
    """does it touch the byte of a plain line of the stretch around this moment, and one of the two writes"""
    def near(lines):
        n = next((i for i, k in enumerate(lines) if k in borders), len(lines))
        return lines[:n]
    around = near(text[:g][::-1]) + near(text[g:])
    return "S" in around or writes and "L" in around


# ---- rings

def rings():
    """is there a run of a code that shows values which no run of the lines shows"""
    failed = 0
    for name, late, good in (("runs in which the hardware is back before the release ends are left out (the page)", False, True), ("they count too", True, False)):
        programs = tried = wrong = 0
        first = None
        for size in range(1, 5):
            for lines in itertools.product("abV", repeat=size):
                programs += 1
                seen = {show(lines, range(size), p, q) for p in range(size + 1) for q in range(p, size + 1)}
                parts = "".join(lines).split("V")
                ways = [[c for n in range(len(p) + 2 if p else 1) for c in itertools.product(sorted(set(p)), repeat=n) if set(c) == set(p)] for p in parts]
                for code in itertools.product(*ways):                    # at most one load more than the lines in each stretch
                    steps = [k for part in code for k in (*part, "V")][:-1]
                    start = [sum(len(part) + 1 for part in code[:k]) for k in range(len(code))]
                    uses = [[start[k] + i for i, c in enumerate(code[k]) if c == byte] for k, part in enumerate(parts) for byte in part]
                    for froms in itertools.product(*uses):               # the load from which each line has its value
                        tried += 1
                        for p in range(0 if late else len(steps), len(steps) + 1):
                            for q in range(p, len(steps) + 1):
                                if show(steps, froms, p, q) not in seen:
                                    wrong += 1
                                    first = first or f"lines {''.join(lines)}, code {''.join(steps)}, a comes before step {p + 1} and b before step {q + 1}"
        failed += (wrong > 0) == good
        print(f"ring, {name}: {programs} programs, {tried} codes, {wrong} runs show what the lines never show" + (f"; {first}" if first else ""), flush=True)
    return failed


def show(steps, froms, p, q):
    """the values of the loads at the places `froms`, when a is written before step p and b before step q"""
    return tuple((steps[i], i >= (p if steps[i] == "a" else q)) for i in froms if steps[i] != "V")


if __name__ == "__main__":
    words = sys.argv[1:]
    if words and not words[0].isdigit():
        sys.exit(__doc__)
    bad = slots(int(words[0]) if words else 5) + tables() + resets() + calls() + rings()
    print("as it has to be" if not bad else f"{bad} parts are not as they have to be")
    sys.exit(bad > 0)
