#!/usr/bin/env python3
"""Reference for 9b.4 of quartzite 1.0: one transaction on an I2C bus. The driver step by step, and a search over every order of its steps with
those of the block and of the parts, with something going wrong at every place. Python 3, standard library only.

usage: python3 -I i2c.py <file>             prints every program of the file with the steps of the driver
       python3 -I i2c.py --check <file>     compares every program with the steps that stand behind it (`= ..`)
       python3 -I i2c.py --search           goes through every order of steps, for any number of transactions (some seconds)

A program is a list of calls from the start of the processor on, each with what the driver finds; a blank line ends it, `#` starts a comment:
  call send <byte> .. get <n>       a transaction: the bytes that go out, then n bytes that come in; one of the two can be missing;
                                    `aa*299` is 299 times the same byte, here and in the result
  lines free                        both lines are high; or `lines sda <k>`: a part lets go of SDA after k clocks, 1 to 9; or `lines sda stuck`,
                                    `lines scl stuck`. The driver looks at them only when the block is off
  <FLAG> .. [<byte>]                one look of the driver at the status: what it shows, and the byte in the receive register
                                    TXIS wants a byte, RXNE has one, TC all are sent and no stop is asked for, TCR the piece is over and another one
                                    shall follow, NACKF no acknowledge, STOPF the stop
                                    is made, ARLO a line was pulled down by somebody else, BERR a start or a stop at a wrong place; `none`: nothing.
                                    With `*255` at its end it is 255 looks of this kind, one behind the other
  limit                             the time of the transaction is over
Each line of the result is one step, or with `*4` at its end four times the same one:
  pins | clock | pins back          the lines by hand: both are let go, and SCL is high for half a bit at least; one clock
  on | off                          the enable bit of the block; off lets go of both lines and forgets every flag and every byte
  start write <n> [stop | more] | start read <n> stop | more         into the control register, with the start bit. `stop`: the block ends it by itself;
                                    `more`: another piece follows, for the register holds no number above 255
  next <n> [stop | more]            the number of the next piece, without a start
  put <byte> | take <byte> | clear STOPF
  ok <byte> .. | error Nack | error Bus | error Timeout      what the call gives
"""
import sys

FLAGS = "ARLO BERR NACKF RXNE TXIS TC TCR STOPF".split()
PIECE = 255                                                                  # the greatest number that the block can count; the search takes 2


class Driver:
    """What the driver keeps: the bytes, and `on`, the enable bit of the block, which it can read there."""
    __slots__ = ("out", "want", "sent", "got", "on")

    def __init__(self, *values):
        self.out, self.want, self.sent, self.got, self.on = values or ((), 0, 0, (), False)

    def all(self):
        return self.out, self.want, self.sent, self.got, self.on


def piece(rest, ends):
    """The number for the block and what comes behind it, for `rest` bytes in one direction; `ends`: the transaction ends with them."""
    return (PIECE, "more") if rest > PIECE else (rest, "stop" if ends else "")


def look(d, flags, byte):
    """One look at the status, `byte` is what lies in the receive register: (what the driver does, the result or None)."""
    if "ARLO" in flags or "BERR" in flags:
        d.on = False
        return [("off",)], "Bus"
    if "NACKF" in flags:
        d.on = False
        return [("off",)], "Nack"
    made = []
    if "RXNE" in flags:                                                      # before STOPF: both can stand there together
        d.got += (byte,)
        made.append(("take", byte))
    if "TXIS" in flags:
        made.append(("put", d.out[d.sent]))
        d.sent += 1
    if "TC" in flags:
        made.append(("start", "read") + piece(d.want, True))
    if "TCR" in flags:                                                       # behind RXNE: then what is left is what was not taken yet
        rest = len(d.out) - d.sent
        made.append(("next",) + (piece(rest, not d.want) if rest else piece(d.want - len(d.got), True)))
    if "STOPF" in flags and (d.sent < len(d.out) or len(d.got) < d.want):    # a stop too early: bytes are missing
        d.on = False
        return made + [("off",)], "Bus"
    if "STOPF" in flags:
        return made + [("clear", "STOPF")], "ok"
    return made, None


def before(d, call, lines):
    """All that comes before the first look: (what the driver does, the result if there is one already)."""
    made = []
    if not d.on:                                                             # the first time, and behind each error
        made, free = free_lines(d, lines)
        if not free:
            return made, "Bus"
    d.out, d.want, d.sent, d.got = call[0], call[1], 0, ()
    return made + [("start", "write") + piece(len(d.out), not d.want) if d.out else ("start", "read") + piece(d.want, True)], None


def free_lines(d, lines):
    """Up to nine clocks, until SDA is high: a part in the middle of a byte lets go of it at a one or at the acknowledge, and then it sees a start."""
    made, clocks = [("pins",)], 0
    held = 0 if lines in ("free", "risen") else 99 if lines.endswith("stuck") else int(lines[4:])
    while held > clocks and clocks < 9 and lines != "scl stuck":
        made.append(("clock",))
        clocks += 1
    d.on = held <= clocks
    return made + [("pins back",)] + [("on",)] * d.on, d.on


def over(d):
    """The time is over."""
    d.on = False
    return [("off",)], "Timeout"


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


def runs(words, joint):
    """Equal neighbours become one with their number."""
    out = []
    for w in words:
        if out and out[-1][0] == w:
            out[-1][1] += 1
        else:
            out.append([w, 1])
    return [w if n == 1 else "%s%s%d" % (w, joint, n) for w, n in out]


def spread(words):
    """The bytes behind `send`, each as often as it stands there."""
    return [b for w in words for b in [w.split("*")[0]] * int((w + "*1").split("*")[1])]


def steps(lines):
    """The result of one program."""
    out, d, call, waits = [], Driver(), None, False

    def did(made, result):
        """The steps into the result; True as long as the driver looks on."""
        out.extend(" ".join(str(x) for x in s if x != "") for s in made)
        if result:
            out.append(" ".join(["ok"] + runs(d.got, "*")) if result == "ok" else "error " + result)
        return result is None
    for line in lines:
        w = line.split()
        if w[0] == "call":
            sent = w[2:w.index("get")] if "get" in w and w[1] == "send" else w[2:] if w[1] == "send" else []
            call = tuple(spread(sent)), int(w[-1]) if "get" in w else 0
        elif w[0] == "lines":
            waits = did(*before(d, call, " ".join(w[1:])))
        else:
            many = int(w.pop()[1:]) if w[-1][0] == "*" else 1
            while waits and many:
                waits = did(*over(d) if w[0] == "limit" else look(d, [x for x in w if x in FLAGS], w[-1]))
                many -= 1
    return runs(out, " *")


# ---- every order of steps -----------------------------------------------------------------------------------------------------------------------------

CALLS = [(("a",), 0), (("a", "b"), 0), (("a", "b", "c"), 0), ((), 1), ((), 2), ((), 3), (("a",), 1), (("a",), 3), (("a", "b", "c"), 1)]
LINES = ["free", "sda 1", "sda 9", "sda stuck", "scl stuck", "risen"]        # risen: SCL has only just gone high, and so a start now is none for a part


class Block:
    """The I2C block with the bus and the part behind it. A byte is named by its place in the transaction."""
    # mode: idle, address w, address r, send, hold, take, stop; held: what it goes on with behind TCR; left: bytes of this piece that the block still
    # moves; then: what comes behind them; heard, given: by the part
    __slots__ = ("on", "mode", "left", "then", "send", "shift", "receive", "flags", "heard", "given")

    def __init__(self, *values):
        (self.on, self.mode, self.left, self.then, self.send, self.shift, self.receive, self.flags, self.heard,
         self.given) = values or (False, "idle", 0, "", None, None, None, frozenset(), (), 0)

    def all(self):
        return tuple(getattr(self, x) for x in self.__slots__)

    def status(self):
        return set(self.flags) | ({"TXIS"} if self.mode == "send" and self.send is None and self.left else set()) | ({"RXNE"} if self.receive else set())

    def do(self, step, lines):
        """What one step of the driver does to the block; gives every way in which the lines can be left."""
        if step[0] == "pins" and len(step) == 1:
            return ["free" if lines == "risen" else lines]
        if step[0] == "clock" and lines[4:].isdigit():
            return ["sda %d" % (int(lines[4:]) - 1) if lines != "sda 1" else "free"]
        if step[0] == "start" and self.on:
            self.mode, self.left, self.then, self.flags = "address " + step[1][0], step[2], step[3], self.flags - {"TC"}
        elif step[0] == "next" and self.mode[:4] == "held":
            self.mode, self.left, self.then, self.flags = self.mode[5:], step[1], step[2], self.flags - {"TCR"}
        elif step[0] == "put":
            self.send = step[1]
        elif step[0] == "take":
            self.receive = None
        elif step[0] == "clear":
            self.flags -= {step[1]}
        elif step[0] == "on":
            self.on = True
        elif step[0] == "off":
            busy = self.mode != "idle"
            self.__init__(False, "idle", 0, "", None, None, None, frozenset(), self.heard, self.given)
            return LINES if busy else [lines]                                # the block lets go, and a part in the middle of a byte may not
        return [lines]

    def moves(self):
        """(what goes wrong or None, the block behind it) for each next move of the bus; that nothing moves is always possible too."""
        out, m = [], self.mode

        def new(wrong=None, **change):
            b = Block(*self.all())
            for k, v in change.items():
                setattr(b, k, v)
            out.append((wrong, b))
        last = (dict(mode="stop") if self.then == "stop" else dict(mode="held " + m, flags=self.flags | {"TCR"}) if self.then else
                dict(mode="hold", flags=self.flags | {"TC"}))
        if m == "stop":
            new(mode="idle", flags=self.flags | {"STOPF"})
        if m.startswith("address"):
            new(mode="send" if m[-1] == "w" else "take")
        if m == "send" and self.shift is None and self.send is not None and self.left:
            new(shift=self.send, send=None, left=self.left - 1)
        if m == "send" and self.shift is not None:
            new(shift=None, heard=self.heard + (self.shift,), **({} if self.left else last))
        if m == "take" and self.receive is None and self.left:
            new(receive=("in", self.given), given=self.given + 1, left=self.left - 1, **(last if self.left == 1 else {}))
        if m.startswith("address") or self.shift is not None:
            new("Nack", mode="stop", shift=None, flags=self.flags | {"NACKF"})
        if m not in ("idle", "hold") and m[:4] != "held":
            new("Bus", mode="idle", shift=None, flags=self.flags | {"ARLO"})
            new("Bus", flags=self.flags | {"BERR"})
        return out


def search():
    """Every state that calls, faults and the end of the time can lead to: (None, or which of these does not hold; how many states).
    ok only if the part has heard every byte of this transaction and has given every byte that came in; Nack, Bus and Timeout only if that happened in
    this transaction; behind a result the block is off, or idle without a flag and without a byte; no start right behind a rise of SCL; the lines are
    taken as free only if they are, and given up only if nine clocks do not free them; what a look has answered is gone; and as long as nothing goes
    wrong, somebody goes on until it is ok."""
    global PIECE
    todo, seen, PIECE = [], set(), 2

    def put(at, call, d, b, lines, saw, wrong):
        state = at, call, d.all(), b.all(), lines, saw, wrong
        if state not in seen:
            seen.add(state)
            todo.append(state)

    def end(result, d, b, call, wrong):
        """What a result must not leave, or None."""
        if result == "ok" and (b.heard != call[0] or d.got != tuple(("in", i) for i in range(call[1]))):
            return "ok, but the part has heard %d bytes of %d, and %d of %d came in" % (len(b.heard), len(call[0]), len(d.got), call[1])
        if result != "ok" and result not in wrong:
            return "error %s without a cause in this transaction" % result
        if b.on and (b.mode != "idle" or b.status() or b.send or result != "ok"):
            return "behind %s the block is on: %s" % (result, " ".join([b.mode] + sorted(b.status())))
    for lines in LINES:
        put("over", None, Driver(), Block(), lines, None, frozenset())
    while todo:
        at, call, dv, bv, lines, saw, wrong = todo.pop()
        d, b = Driver(*dv), Block(*bv)
        moves = b.moves()                                                    # the bus and the part go on, whatever the driver does
        for fault, other in moves:
            put(at, call, d, other, lines, saw, wrong | {fault} - {None})
        if b.mode == "idle" and lines != "risen":                            # a part can hang on a line or let go of it at any time
            for other in LINES[:-1]:
                put(at, call, d, b, other, saw, wrong)
        if at == "over":
            for out, want in CALLS:
                b.heard, b.given = (), 0
                put("begin", (tuple(("out", i) for i in range(len(out))), want), d, b, lines, None, frozenset())
            continue
        if at == "look":
            if not (None in dict(moves) or b.status() or wrong):
                return "nothing went wrong, and nobody goes on", len(seen)
            put("act", call, d, b, lines, tuple(sorted(b.status())), wrong)  # between the look and the answer the bus goes on
            made, result = over(d)
            wrong = wrong | {"Timeout"}
        elif at == "act":
            made, result = look(d, saw, b.receive)
        else:
            made, result = before(d, call, lines)
        ways = [lines]
        for s in made:
            if s[0] == "start" and ways == ["risen"]:
                return "a start that no part can see", len(seen)
            if s == ("on",) and ways != ["free"]:
                return "the lines are taken as free, but they are: " + ways[0], len(seen)
            ways = b.do(s, ways[0])
        if at == "begin" and result == "Bus":
            if not lines.endswith("stuck"):
                return "the lines are given up, and nine clocks would free them: " + lines, len(seen)
            wrong = wrong | {"Bus"}
        if at == "act" and saw and set(saw) == b.status() and (d.all(), b.all()) == (dv, bv):
            return "a look changes nothing: " + " ".join(saw), len(seen)
        if at == "act" and len(d.got) > call[1]:
            return "the driver takes more bytes than were asked for", len(seen)
        bad = result and end(result, d, b, call, wrong)
        if bad:
            return bad, len(seen)
        for w in ways:
            put("over" if result else "look", None if result else call, d, b, w, None, frozenset() if result else wrong)
    return None, len(seen)


def main(args):
    if args == ["--search"]:
        bad, states = search()
        print("%s, %d states" % (bad or "holds in every order", states))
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
