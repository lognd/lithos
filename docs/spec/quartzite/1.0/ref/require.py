#!/usr/bin/env python3
"""Reference for chapter 18a: when a `require` holds.  Python 3, standard library only.

usage: python3 -I require.py <file>           judges every sentence of the file
       python3 -I require.py --check <file>   compares each with the answer that stands behind it (`= ..`)

The lines of a file; `#` starts a comment, and an empty line forgets the numbers:
  number <name> <a>..=<b>      it can have every value from a to b, both ends included
  number <name> <a>            its only value, a fact of the board
  const <name> <a>             a constant of the program, or a `const` parameter at this call
  number <name> missing        nobody states it
  require <condition> [implies <condition>]
A condition is one or more comparisons, all joined by `and` or all by `or`, each with a `not` in front if you like: <x> <op> <y>
with < <= > >= == !=, or <x> in <a>..=<b> or <a>..<b>, the second without its end.  x and y are names or numbers.  The answers:
  holds        for every value that the numbers can have
  refuted      not for every value
  nothing      what stands in front of `implies` is true for no value: the sentence says nothing, its row is open
  off          the constants alone decide that it is not true: the sentence is not about this program
  missing <name>,..   it reads numbers that nobody states, its row is open
  refused <range>     no value lies in this range, of the sentence or of a number above it: its ends stand the wrong way round
A name that stands twice counts as two numbers, which can only refuse more.  In front of `implies` it is one number: there a
value that no number can have would let a sentence pass that says nothing.
"""
import itertools
import sys
from fractions import Fraction

ALL, SOME, NONE = 2, 1, 0                                # for how many values is it true?


def band(word, numbers):
    """(least, greatest) of a name or a number"""
    if word in numbers:
        return numbers[word][0]
    a, dots, b = word.partition("..=")
    return Fraction(a), Fraction(b if dots else a)


def comparison(words, numbers):
    """one comparison: for all values, for some or for none"""
    if words[0] == "not":
        return ALL - comparison(words[1:], numbers)
    (a, b), op = band(words[0], numbers), words[1]
    if op == "in":
        lo, hi = words[2].replace("..=", "..").split("..")
        lo, hi, closed = Fraction(lo), Fraction(hi), "..=" in words[2]
        above, below = b < hi or closed and b == hi, a > hi or not closed and a == hi
        return ALL if lo <= a and above else NONE if b < lo or below else SOME
    c, d = band(words[2], numbers)
    if op in (">", ">="):
        a, b, c, d, op = c, d, a, b, "<" + op[1:]
    if op == "<":
        return ALL if b < c else NONE if a >= d else SOME
    if op == "<=":
        return ALL if b <= c else NONE if a > d else SOME
    equal = ALL if a == b == c == d else NONE if b < c or a > d else SOME
    return equal if op == "==" else ALL - equal


def condition(words, numbers, constants_alone=False):
    """comparisons that are joined by one word: `and` is as good as the worst of them, `or` as the best"""
    parts, joint = [[]], None
    for w in words:
        if w in ("and", "or"):
            if joint not in (None, w):
                sys.exit("`and` and `or` in one condition")
            joint = w
            parts.append([])
        else:
            parts[-1].append(w)
    open_to = lambda p: constants_alone and any(w in numbers and not numbers[w][1] for w in p)
    return (max if joint == "or" else min)(SOME if open_to(p) else comparison(p, numbers) for p in parts)


def alternatives(words):
    """the ways in which one comparison is true, each a list of (x, y, must x be less?): x <= y or x < y"""
    away = words[0] == "not"
    x, op, y = words[1:] if away else words
    if op == "in":
        lo, hi = y.replace("..=", "..").split("..")
        closed = "..=" in y
        return [[(x, lo, True)], [(hi, x, closed)]] if away else [[(lo, x, False), (x, hi, not closed)]]
    if op in ("==", "!="):
        return [[(x, y, False), (y, x, False)]] if (op == "==") != away else [[(x, y, True)], [(y, x, True)]]
    if op[0] == ">":
        x, y = y, x
    return [[(y, x, len(op) == 2)]] if away else [[(x, y, len(op) == 1)]]


def comes(words, numbers):
    """can the condition be true, each name with one value inside its band?  It cannot when an order leads back to where it began, over a `<`"""
    parts = [" ".join(p).split() for joint, p in itertools.groupby(words, lambda w: w in ("and", "or")) if not joint]
    ways = [[way] for p in parts for way in alternatives(p)] if "or" in words else itertools.product(*[alternatives(p) for p in parts])
    for way in ways:
        node = lambda w: w if w in numbers else Fraction(w)
        less = [(node(x), node(y), s) for part in way for x, y, s in part]
        for n in {x for edge in less for x in edge[:2] if x in numbers}:
            less += [(numbers[n][0][0], n, False), (n, numbers[n][0][1], False)]
        fixed = sorted({x for edge in less for x in edge[:2] if x not in numbers})
        less += [(a, b, True) for a, b in zip(fixed, fixed[1:])]
        strict = {}
        for x, y, s in less:
            strict[x, y] = strict.get((x, y), False) or s
        nodes = {x for edge in strict for x in edge}
        for k, i, j in itertools.product(nodes, repeat=3):
            if (i, k) in strict and (k, j) in strict:
                strict[i, j] = strict.get((i, j), False) or strict[i, k] or strict[k, j]
        if not any(strict.get((x, x)) for x in nodes):
            return True
    return False


def without_value(word):
    """a range in which no value lies"""
    lo, dots, hi = word.partition("..=" if "..=" in word else "..")
    return bool(dots) and (Fraction(lo) > Fraction(hi) or dots == ".." and Fraction(lo) == Fraction(hi))


def answer(words, numbers):
    """numbers: name -> (band or None, is it a constant?)"""
    wrong = [str(v[0]) + "..=" + str(v[1]) for v, _ in numbers.values() if v and v[0] > v[1]] + [w for w in words if without_value(w)]
    if wrong:
        return "refused " + wrong[0]
    at = words.index("implies") if "implies" in words else None
    case, rest = words[:at] if at is not None else [], words[at + 1:] if at is not None else words
    names = lambda ws: [w for w in ws if w in numbers]
    if case and condition(case, numbers, constants_alone=True) == NONE:
        return "off"
    gone = sorted({n for n in names(words) if numbers[n][0] is None})
    if gone:
        return "missing " + ",".join(gone)
    if case and not comes(case, numbers):
        return "nothing"
    return "holds" if condition(rest, numbers) == ALL else "refuted"


def read(text):
    """[(the words of a sentence, the numbers, the expected answer or None, the line)]"""
    out, numbers = [], {}
    for line in text.splitlines():
        words = line.split("#")[0].split()
        if not line.strip():
            numbers = {}
        elif words and words[0] in ("number", "const"):
            numbers = dict(numbers)
            numbers[words[1]] = (None if words[2] == "missing" else band(words[2], {}), words[0] == "const")
        elif words and words[0] == "require":
            out.append([words[1:], numbers, None, line])
        elif words and words[0] == "=":
            out[-1][2] = " ".join(words[1:])
    return out


def main():
    files = [x for x in sys.argv[1:] if x != "--check"]
    if len(files) != 1:
        sys.exit(__doc__)
    differ, sentences = 0, read(open(files[0]).read())
    for words, numbers, want, line in sentences:
        got = answer(words, numbers)
        if "--check" not in sys.argv:
            print("%-70s %s" % (line, got))
        elif got != want:
            differ += 1
            print("%s: %s\n   expected: %s" % (line, got, want))
    if "--check" in sys.argv:
        print("%d sentences, %d differ" % (len(sentences), differ))
        sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
