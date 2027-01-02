#!/usr/bin/env python3
"""Reference for three rules of chapters 9b and 9d of quartzite 1.0: what the reads of a serial port give, how large its queue has to be, and in which
order the frames of a CAN port leave. Python 3, standard library only.

usage: python3 -I ports.py <file>             prints every program of the file with its results
       python3 -I ports.py --check <file>     compares every program with the results that stand behind it (`= ..`)
       python3 -I ports.py --search           goes through every order of sends and departures of seven steps, for three buffers and three ids

A blank line ends a program, `#` starts a comment. The first line says which of the three it is:
  port <queue> read | lines <buf> | pauses <buf>      a port with so many places, read by `read`, `read_line` or `read_until_idle`; then
      in <item> ..          what comes in: a byte as `0d`; `Frame`, `Parity`: a byte that the block reports as broken; `Lost`: the block had no place for
                            it; `pause`, the line was quiet for the time of `idle:`
      look                  one call of the read; its result: `byte 41`, `line 31 30` (without bytes: an empty one), `none`, `error Lost` ..
  size <gap>us <baud> <bits> <tolerance>% <buf>       the time between two looks, the speed and the bits of a byte, by how much the speed can be off, and
                            the length of `buf`; its result is the smallest queue that loses nothing if each look reads until `none`
  can <buffers>             a port with so many buffers for frames that leave; then
      send <id>             its result: `buffer 0`, where the frame lies, or `error Full`
      bus                   the bus is free and takes one frame; its result: `frame <id> <n>`, the n-th that was sent, or `quiet`
"""
import itertools
import sys
from fractions import Fraction

CR, LF = "0d", "0a"


class Port:
    """The queue: bytes in their order, and at most one error, at a place among them."""

    def __init__(self, size, way, buf):
        self.size, self.way, self.buf = size, way, buf
        self.queue, self.at, self.kind = [], None, None                      # at: how many bytes stand in front of the error
        self.bad, self.feed = None, False                                    # bad: the error of the line that is being dropped; feed: the line before ended with \r

    def comes(self, item):
        """The handler of the port: one byte, error or pause."""
        if item == "pause":
            if self.way == "pauses":
                self.queue.append(item)                                      # it takes no place
            return
        if item in ("Frame", "Parity", "Lost") or sum(x != "pause" for x in self.queue) == self.size:
            if self.kind is None:
                self.at, self.kind = len(self.queue), item if item in ("Frame", "Parity") else "Lost"
            else:
                del self.queue[self.at:]                                     # what stands between two errors goes with them
            return
        self.queue.append(item)

    def error(self):
        """The error at the head of the queue is taken out."""
        kind, self.at, self.kind = self.kind, None, None
        return kind

    def take(self):
        if self.at is not None:
            self.at -= 1
        return self.queue.pop(0)

    def look(self):
        if self.way == "read":
            return "error " + self.error() if self.at == 0 else "byte " + self.take() if self.queue else "none"
        ends = ("pause",) if self.way == "pauses" else (CR, LF)
        while True:
            if self.feed and (self.queue or self.at == 0):                   # \r\n is one end
                self.feed = False
                if self.at != 0 and self.queue[0] == LF:
                    self.take()
            have = len(self.queue) if self.at is None else self.at
            end = next((i for i in range(have) if self.queue[i] in ends), None)
            if end is None:                                                  # the line is not whole
                if have > self.buf:
                    self.bad = self.bad or "TooLong"
                if self.at is None and not self.bad:
                    return "none"
                for _ in range(have):                                        # the bytes of a broken line go at once, its error waits for its end
                    self.take()
                if self.at is None:
                    return "none"
                kind = self.error()
                self.bad = self.bad or kind
                continue
            line = [self.take() for _ in range(end)]
            self.feed = self.take() == CR
            kind, self.bad = self.bad or ("TooLong" if end > self.buf else None), None
            if kind:
                return "error " + kind
            if line or self.way == "lines":                                  # a pause behind nothing is no frame
                return " ".join(["line"] + line)


def size(gap, baud, bits, tolerance, buf):
    """A line that is not whole yet, and the bytes that can come in the gap: one more than whole times of a byte fit into it."""
    return buf + gap * baud * (100 + tolerance) // (100 * 1000000 * bits) + 1


class Can:
    def __init__(self, buffers):
        self.buffers, self.count = [None] * buffers, 0                       # each holds (id, number) or None

    def send(self, name):
        self.count += 1
        free = next((k for k, x in enumerate(self.buffers) if x is None), None)          # the block names the lowest free one
        if free is None or any(x and x[0] == name for x in self.buffers[free:]):
            return "error Full"                                              # of two with one id the lower buffer leaves first
        self.buffers[free] = name, self.count
        return "buffer %d" % free

    def bus(self):
        waiting = [(x[0], k) for k, x in enumerate(self.buffers) if x]
        if not waiting:
            return "quiet"
        k = min(waiting)[1]
        (name, number), self.buffers[k] = self.buffers[k], None
        return "frame %d %d" % (name, number)


def steps(lines):
    """The results of one program."""
    out, p = [], None
    for line in lines:
        w = line.split()
        if w[0] == "port":
            p = Port(int(w[1]), w[2], int(w[3]) if len(w) > 3 else 0)
        elif w[0] == "in":
            for item in w[1:]:
                p.comes(item)
        elif w[0] == "look":
            out.append(p.look())
        elif w[0] == "size":
            out.append("at least %d" % size(int(w[1][:-2]), int(w[2]), int(w[3]), Fraction(w[4][:-1]), int(w[5])))
        elif w[0] == "can":
            p = Can(int(w[1]))
        else:
            out.append(p.send(int(w[1])) if w[0] == "send" else p.bus())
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


def search(can=Can):
    """Frames of one id leave in the order of their sends, whatever else is sent, and one is refused only when a buffer stands in its way."""
    for word in itertools.product(["send 1", "send 2", "send 3", "bus"], repeat=7):
        port, last = can(3), {}
        for step in word:
            empty = not any(port.buffers)
            got = port.send(int(step[5:])) if step != "bus" else port.bus()
            if got.startswith("frame"):
                name, number = got.split()[1:]
                if last.get(name, 0) > int(number):
                    return "%s: frame %s of id %s leaves behind number %d" % ("; ".join(word), number, name, last[name])
                last[name] = int(number)
            if empty and got == "error Full":
                return "; ".join(word) + ": refused with no frame waiting"
    return None


def main(args):
    if args == ["--search"]:
        bad = search()
        print(bad or "holds in every order, %d of them" % 4 ** 7)
        return bad is not None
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
