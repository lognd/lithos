#!/usr/bin/env python3
"""Wrong versions of c_call.py: each has one plausible mistake, and each must be seen by the vectors and by the C compiler.
usage: python3 -I c_call_wrong.py <vectors> <random headers>"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import c_call
import c_call_attack

FLOATS = 'if t == "f32" and core == "m4f":'
PAIR = 'r += r % 2 * (words - 1)'
STACK = '        stack += stack % 8 if words == 2 else 0\n'
WRONG = [
    ("a pair may begin with an odd register", PAIR, 'r += 0'),
    ("only on the M4F a pair begins with an even register", PAIR, 'r += r % 2 * (words - 1) * (core == "m4f")'),
    ("every value begins with an even register", PAIR, 'r += r % 2'),
    ("r3 is still free behind a pair that lies on the stack", PAIR, 'before, r = r, r + r % 2 * (words - 1)', 'r = 4      ', 'r = before if words == 2 else 4      '),
    ("the register that a pair leaves empty is used later", 'out, r, s, stack = [], 0, 0, 0', 'out, r, s, stack, hole = [], 0, 0, 0, False', PAIR,
     'if hole and words == 1:\n                out.append("r1" + filled(t))\n                hole = False\n                continue\n'
     '            if words == 2 and r == 1:\n                hole, r = True, 2'),
    ("a float on the stack closes the registers", 'words = 1       ', 'words, r = 1, 4       '),
    ("a pair that does not fit is split between r3 and the stack", PAIR, 'r += r % 2 * (words - 1) * (r < 3)', 'if r + words <= 4:',
     'if r == 3 and words == 2:\n                out.append("r3:sp+0")\n                r, stack = 4, 4\n                continue\n            if r + words <= 4:'),
    ("a pair names the high word first", '"r%d:r%d" % (r, r + 1)', '"r%d:r%d" % (r + 1, r)'),
    ("only r0 to r2 take arguments", 'if r + words <= 4:', 'if r + words <= 3:'),
    ("floats lie in r0 to r3", FLOATS, 'if False:'),
    ("a float takes a register of both kinds", '                s += 1\n', '                s, r = s + 1, r + 1\n'),
    ("four floats have a register", 'if s < 16:', 'if s < 4:'),
    ("eight floats have a register", 'if s < 16:', 'if s < 8:'),
    ("each float takes a double register", '                s += 1\n', '                s += 2\n'),
    ("a float without a register of the unit goes to r0", '            words = 1       ', '            t, words = "u32", 1\n            if r < 4:\n'
     '                out.append("r%d" % r)\n                r += 1\n                continue\n            words = 1       '),
    ("a pair on the stack lies at a multiple of 4", STACK, ''),
    ("everything on the stack lies at a multiple of 8", STACK, '        stack += stack % 8\n'),
    ("small values are packed on the stack", '        stack += 4 * words', '        stack += BITS.get(t, 32) // 8'),
    ("the stack begins behind the return address", 'out, r, s, stack = [], 0, 0, 0', 'out, r, s, stack = [], 0, 0, 4'),
    ("the last argument lies lowest on the stack", '    return out\n\n\ndef answer', '    low = [x for x in out if x[:2] == "sp"]\n'
     '    return [x if x[:2] != "sp" else low.pop() for x in out]\n\n\ndef answer'),
    ("a small value on the stack is not filled", 'filled(t) if words == 1 else ""))', '""))'),
    ("a small value in a register is not filled", '(r, filled(t)))', '(r, ""))'),
    ("a negative small value is filled with zeros", '"s" if t[0] == "i" else "u"', '"u"'),
    ("a small value is filled with its highest bit always", '"s" if t[0] == "i" else "u"', '"s"'),
    ("a `bool` is not filled", 'if BITS.get(t, 32) >= 32 else', 'if BITS.get(t, 32) >= 32 or t == "bool" else'),
    ("16 bits are not filled", 'if BITS.get(t, 32) >= 32 else', 'if BITS.get(t, 32) >= 16 else'),
    ("32 bits are filled", 'if BITS.get(t, 32) >= 32 else', 'if BITS.get(t, 32) > 32 else'),
    ("a slice is its address alone", 'out += ["address", "u32"] if', 'out += ["address"] if'),
    ("a slice is a pair", 'out += ["address", "u32"] if', 'out += ["u64"] if'),
    ("a slice brings its number of elements in 16 bits", 'out += ["address", "u32"] if', 'out += ["address", "u16"] if'),
    ("an array brings its number of elements along", 'if m.group(1) == "[]" else', 'if m.group(1) else'),
    ("one place brings a 1 along", 'if m.group(1) == "[]" else', 'if m.group(1) in ("[]", None) else'),
    ("a place is passed as the value in it", 'else ["address"]\n', 'else ["address" if m.group(1) else m.group(2)]\n'),
    ("a float comes back in r0", '"s0" if result == "f32"', '"r0" if result == "f32"'),
    ("64 bits come back in r0 alone", '"r0:r1" if BITS[result] == 64', '"r0" if BITS[result] == 64'),
    ("a small result is not filled", '"r0" + filled(result)', '"r0"'),
]


def changed(source, changes):
    """the text with each old piece (they stand at even places) replaced by the new one behind it"""
    for old, new in zip(changes[::2], changes[1::2]):
        assert source.count(old) == 1, old
        source = source.replace(old, new)
    return source


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source = open(os.path.join(HERE, "c_call.py")).read()
    vectors = c_call.read(open(sys.argv[1]).read())
    r, cases = random.Random(77), []
    for core in ("m4f", "m0"):
        for _ in range(0, int(sys.argv[2]) // 2, 500):
            headers = [c_call_attack.random_header(r, core) for _ in range(500)]
            cases += zip(headers, c_call_attack.compiled(headers, core))
    good = lambda module, h, want: module.answer(h) == want
    print("as it is: %d vectors and %d random headers differ" % (sum(not good(c_call, *x) for x in vectors), sum(not good(c_call, *x) for x in cases)))
    unseen = 0
    for name, *changes in WRONG:
        module = c_call_attack.load(changed(source, changes))
        a, b = sum(not good(module, *x) for x in vectors), sum(not good(module, *x) for x in cases)
        unseen += a < 5 or b < 1
        print("%-62s vectors %4d   random %5d%s" % (name, a, b, "" if a >= 5 and b else "   NOT SEEN"))
    print("%d wrong versions, %d not seen" % (len(WRONG), unseen))
    sys.exit(1 if unseen else 0)


if __name__ == "__main__":
    main()
