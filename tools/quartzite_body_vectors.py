"""Exact model of the prelude fns of examples/bldc_esc (lithos 14.5.4, spec review D16) and the
e2e case `body_prelude` built from it.

The model is written from the source text of firmware/prelude.qz and the scale rules (exact
rationals, one rounding at each `.to`, ties away from zero), not from the compiler. The only
shared piece is the sin kernel of `quartzite-mid/src/body/model.rs`, ported here step for step.

    python tools/quartzite_body_vectors.py [--check]

writes `conformance/quartzite/_toolchain/e2e/body_prelude/{case,build,regions}.toml`, `trace.txt`
and `units/{startup,app}.lir` (the three fn units `clarke_park.lir`, `inv_park.lir`, `svm.lir`
are the mid lowering, blessed by `quartzite-mid` tests/fnlower.rs). With --check it only compares.
"""

import sys
from decimal import Decimal, getcontext
from fractions import Fraction
from pathlib import Path

getcontext().prec = 60
ROOT = Path(__file__).resolve().parent.parent
CASE = ROOT / "conformance/quartzite/_toolchain/e2e/body_prelude"
SINK = 1207960596  # 0x48000414, mmio1 word the driver stores results to


def _rnd(x):
    """Round half away from zero."""
    x = Fraction(x)
    n = (abs(x) + Fraction(1, 2)).__floor__()
    return -n if x < 0 else n


def _sat(x, lo=-32768, hi=32767):
    return max(lo, min(hi, x))


def _rshift(v, n):
    return (v + (1 << (n - 1))) >> n


def _sin_q15(theta):
    low = theta & 0x3FFF
    x = 0x4000 - low if (theta >> 14) & 1 else low
    u2 = _rshift(x * x, 14)
    t = -284
    for c in (5207, -42330, 102943):
        t = c + _rshift(u2 * t, 14)
    r = _rshift(x * t, 15)
    return -r if theta >> 15 else r


def _cos_q15(theta):
    return _sin_q15((theta + 0x4000) & 0xFFFF)


def _const31(x):
    return int(x * Decimal(2**31) + Decimal("0.5"))  # positive: floor(x + 1/2)


INV_SQRT3 = _const31(1 / Decimal(3).sqrt())
HALF_SQRT3 = _const31(Decimal(3).sqrt() / 2)


def _clarke_park(ia, ib, theta):
    beta = _rnd(Fraction((ia + 2 * ib) * INV_SQRT3, 2**31))
    c, s = _cos_q15(theta), _sin_q15(theta)
    d = _sat(_rnd(Fraction(ia * c + beta * s, 32768)))
    q = _sat(_rnd(Fraction(beta * c - ia * s, 32768)))
    return [d, q]


def _inv_park(v0, v1, theta):
    c, s = _cos_q15(theta), _sin_q15(theta)
    return [
        _sat(_rnd(Fraction(v0 * c - v1 * s, 32768))),
        _sat(_rnd(Fraction(v0 * s + v1 * c, 32768))),
    ]


def _svm(alpha, beta):
    ua = 2 * alpha  # mantissa at 2^-12
    w = _rnd(Fraction(HALF_SQRT3 * beta, 2**30))
    ub = -alpha + w
    uc = -alpha - w
    m = max(ua, ub, uc) + min(ua, ub, uc)
    # 1/2 + (2u - m) 2^-12 / (2 * 24) at 2^-13
    return [4096 + _rnd(Fraction(2 * u - m, 24)) for u in (ua, ub, uc)]


VECTORS = [
    ("clarke_park", _clarke_park, [(2048, -1024, 0), (2048, 2048, 0), (1000, -500, 8192), (32767, 32767, 10923)]),
    ("inv_park", _inv_park, [(2048, 0, 16384), (-2048, 1024, 49152), (24576, 24576, 8192)]),
    ("svm", _svm, [(0, 0), (24576, 0), (2048, 2048), (-32768, 32767)]),
]
NRES = {"clarke_park": 2, "inv_park": 2, "svm": 3}


def _driver():
    lines = []
    n = [0]

    def v():
        n[0] += 1
        return f"v{n[0] - 1}"

    def add(s):
        lines.append(s)

    sink, base = v(), v()
    add(f"    {sink}: i32 = iconst {SINK}")
    add(f"    {base}: i32 = slot_addr s0")
    off = {}
    for k in range(3):
        c = v()
        add(f"    {c}: i32 = iconst {4 * k}")
        p = v()
        add(f"    {p}: i32 = add.wrap {base}, {c}")
        off[k] = p
    for name, fn, vecs in VECTORS:
        for args in vecs:
            names = []
            for a in args:
                x = v()
                add(f"    {x}: i32 = iconst {a}")
                names.append(x)
            ptrs = [base]
            add(f"    call @{name}({', '.join(names + ptrs)})")
            for k in range(NRES[name]):
                p = off[k]
                l = v()
                add(f"    {l}: i32 = load mem plain {p}")
                add(f"    store mem mmio1 {sink}, {l}")
    last = v()
    add(f"    {last}: i32 = iconst 1207960592")
    add(f"    {v()}: i32 = load mem volatile {last}")
    return lines


def _app():
    body = _driver()
    out = ["lir 1", "unit app context main", "space mem bits 32 stack", "fn @main() -> void noreturn {", "slot s0 12 align 4", "b0():"]
    split = len(body) - 2
    out += body[:split]
    out += ["    jump b1()", "b1():"] + body[split:] + ["    jump b1()", "}"]
    out.append("bound @main b1 unbounded")
    for i in range(split + 1):
        out.append(f"span @main b0.{i} generated(driver)")
    for i in range(3):
        out.append(f"span @main b1.{i} generated(driver)")
    return "\n".join(out) + "\n"


def _trace():
    out = []
    for name, fn, vecs in VECTORS:
        for args in vecs:
            for r in fn(*args):
                out.append(f"access mmio1 store mem 0x48000414 32 0x{r & 0xFFFFFFFF:08x}")
    out.append("end script_end")
    return "\n".join(out) + "\n"


def _files():
    ob = ROOT / "conformance/quartzite/_toolchain/e2e/ops_branch"
    case = (ob / "case.toml").read_text()
    syms = 'symbols = { vectors = "0x08000000", reset = "0x08000101", main = "0x08000201", clarke_park = "0x08000301", inv_park = "0x08000401", svm = "0x08000501" }'
    case = "\n".join(syms if l.startswith("symbols") else l for l in case.splitlines()) + "\n"
    order = lambda t: t.replace('"startup", "app"', '"startup", "clarke_park", "inv_park", "svm", "app"')
    case = order(case)
    build = order((ob / "build.toml").read_text())
    return {
        "case.toml": case,
        "build.toml": build,
        "regions.toml": order((ob / "regions.toml").read_text()),
        "trace.txt": _trace(),
        "units/startup.lir": (ob / "units/startup.lir").read_text(),
        "units/app.lir": _app(),
    }


def _main():
    check = "--check" in sys.argv
    bad = 0
    for rel, text in _files().items():
        p = CASE / rel
        if check:
            if not p.exists() or p.read_text() != text:
                print(f"differs: {rel}")
                bad += 1
        else:
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text, newline="\n")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    _main()
