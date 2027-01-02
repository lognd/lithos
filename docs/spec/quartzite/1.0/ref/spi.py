#!/usr/bin/env python3
"""Reference for 9d.3 of quartzite 1.0: one transaction on SPI. The driver step by step, and a search over every order of its steps with those of the
block. Python 3, standard library only.

usage: python3 -I spi.py <file>             prints every program of the file with the steps of the driver
       python3 -I spi.py --check <file>     compares every program with the steps that stand behind it (`= ..`)
       python3 -I spi.py --search           goes through every order of steps for queues of 1, 2 and 4 bytes

A program is a list of calls; a blank line ends it, `#` starts a comment:
  queue <n>                         how many bytes the block can hold that have come and were not taken: 4 on a G474, 8 on an RP2040, 1 on an ATmega
  call <part> rest low | high send <byte> .. get <n>
                                    a transaction with this part, whose clock line rests at this level; one of `send` and `get` can be missing
  <flag> .. [<byte>]                one look of the driver at the status: `room`, a byte can be given; `byte`, one has come, it stands behind the flags;
                                    `busy`, the block still moves something; `none`, nothing of this
Each line of the result is one step:
  rest <level> of <part>            the block gets the clock, the edge and the rest level of this part, and the clock line goes there
  select <part> | release <part>    its select line is made active, and let go
  wait                              the look had nothing for the driver to do
  take <byte> | give <byte>         out of the block and into it; for a byte that is only wanted `00` is given
  ok <byte> ..                      the bytes that came for `get`; those that come while the driver sends are dropped
"""
import sys


class Driver:
    """What the driver keeps: how many bytes it has given and taken."""

    def __init__(self, queue):
        self.queue, self.part, self.out, self.want, self.given, self.got = queue, None, (), 0, 0, []

    def before(self, part, rest, out, want):
        """All that comes before the first look."""
        self.part, self.out, self.want, self.given, self.got = part, tuple(out), want, 0, []
        return ["rest %s of %s" % (rest, part), "select " + part]

    def look(self, room, byte, busy):
        """The answer to one look, `byte` is None when none has come: (the steps, whether the transaction is over)."""
        made, total = [], len(self.out) + self.want
        if byte is not None:                                                 # first out of the block, then into it
            self.got.append(byte)
            made.append("take " + byte)
        if room and self.given < total and self.given - len(self.got) < self.queue:           # never more under way than the block can hold
            made.append("give " + (self.out[self.given] if self.given < len(self.out) else "00"))
            self.given += 1
        if len(self.got) == total and not busy:                              # behind the last edge of the clock, not behind the last byte
            return made + ["release " + self.part], True
        return made or ["wait"], False


# ---- programs and vectors ---------------------------------------------------------------------------------------------------------------------------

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


def steps(lines):
    """The result of one program."""
    out, d, waits = [], None, False
    for line in lines:
        w = line.split()
        if w[0] == "queue":
            d = Driver(int(w[1]))
        elif w[0] == "call":
            end = w.index("get") if "get" in w else len(w)
            out += d.before(w[1], w[3], w[5:end] if "send" in w else [], int(w[-1]) if "get" in w else 0)
            waits = True
        elif waits:
            made, over = d.look("room" in w, w[-1] if "byte" in w else None, "busy" in w)
            out += made
            if over:
                out.append(" ".join(["ok"] + d.got[len(d.out):]))
                waits = False
    return out


# ---- every order of steps -----------------------------------------------------------------------------------------------------------------------------

def search(queue, total, driver=Driver):
    """Between any two steps of the driver the block can do what it likes, or nothing. It has a queue in front of its shift register and one behind it.
    A byte has come one edge of the clock before the block is done with it. To hold: no byte is lost, none is taken that is not there, the select is let go only when nothing moves, and somebody always goes on.
    A state is what was given, shifted and taken, where the byte in the shift register is (1 on its way,
    2 come, with the last edge before it), and what the driver saw last."""
    todo, seen = [(0, 0, 0, 0, None)], set()                             # given, begun, taken, shifting, the look
    while todo:
        state = todo.pop()
        if state in seen:
            continue
        seen.add(state)
        given, begun, taken, shifting, saw = state
        waiting = begun - (shifting == 1) - taken                                   # bytes that have come and lie in the block
        if waiting > queue:
            return "a byte comes, and the block has no place for it", len(seen)
        if not shifting and begun < given:
            todo.append((given, begun + 1, taken, 1, saw))
        if shifting:
            todo.append((given, begun, taken, (shifting + 1) % 3, saw))
        busy = shifting > 0 or begun < given
        if saw is None:                                                      # the look
            todo.append((given, begun, taken, shifting, (given - begun < max(queue, 1), waiting > 0, busy)))
            continue
        d = driver(queue)
        d.part, d.out, d.want, d.given, d.got = "x", (), total, given, ["00"] * taken
        made, over = d.look(saw[0], "00" if saw[1] else None, saw[2])
        if over and busy:
            return "the select is let go while a byte moves", len(seen)
        if over and len(d.got) != total:
            return "the end, and %d of %d bytes have come" % (len(d.got), total), len(seen)
        if not over and made == ["wait"] and not busy and not waiting and not saw[2]:
            return "nobody goes on", len(seen)
        if not over:
            todo.append((d.given, begun, len(d.got), shifting, None))
    return None, len(seen)


def main(args):
    if args == ["--search"]:
        states = 0
        for queue in (1, 2, 4):
            for total in range(1, 3 * queue + 2):
                bad, n = search(queue, total)
                states += n
                if bad:
                    print("queue %d, %d bytes: %s" % (queue, total, bad))
                    return 1
        print("holds in every order, %d states" % states)
        return 0
    if not args or args[0] == "--check" and len(args) != 2:
        print(__doc__)
        return 2
    programs, bad = read(args[-1]), 0
    for lines, want in programs:
        got = steps(lines)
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
