#!/usr/bin/env python3
"""Checks the rule for rings of page 7b with a machine that writes and reads: `deadline <= P - L`. Python 3, standard library only.
P is the time in which one part of the ring is filled, L (`j` below) the most by which its event can be taken late.

usage: python3 -I ring.py <most>      all numbers with P up to <most>: with the rule no value that a release reads is of another round,
                                      every part is read once and in order; without it, by one unit, some value is

The hardware writes one element in each unit of time, two parts of P elements in turn, for ever. The event of part j comes at (j + 1) * P + e
with 0 <= e <= L, each part with another e. The release that it starts reads the elements at the last moment that its deadline allows."""
import itertools
import sys

PARTS = 4


def round_of(place, now, p):
    """How often the hardware has written this place when the time is `now`; it writes the place k at the end of the unit k, k + 2 * p, .."""
    return (now - place - 1) // (2 * p) + 1 if now > place else 0


def good(p, late, deadline):
    """The releases of the first parts, the event of part k being late by late[k]: True if all of them read what they were started for."""
    end = 0
    for k, e in enumerate(late):
        begin = (k + 1) * p + e
        if begin < end:                                                 # the release before is still open: this part is never read
            return False
        end = begin + deadline
        for place in range(k % 2 * p, k % 2 * p + p):
            if round_of(place, begin, p) != k // 2 + 1 or round_of(place, end, p) != k // 2 + 1:
                return False
    return True


def main():
    most, cases = int(sys.argv[1]), 0
    for p in range(1, most + 1):
        for j in range(0, p):
            for d in range(1, p - j + 1):
                for late in itertools.product(range(j + 1), repeat=PARTS):
                    cases += 1
                    if not good(p, late, d):
                        sys.exit("harm: P %d, L %d, deadline %d, late %s" % (p, j, d, late))
            if all(good(p, late, p - j + 1) for late in itertools.product(range(j + 1), repeat=PARTS)):
                sys.exit("no harm with a deadline that is one too long: P %d, L %d" % (p, j))
    print("%d runs with the rule, no harm; with a deadline that is one unit too long each P and L has a run with harm" % cases)


if __name__ == "__main__":
    main()
