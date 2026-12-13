"""Independent recomputation of the vectors added by ticket ~2GJAT8A.

Pure Python (fractions, hashlib, struct, decimal); no regolith crate code is used.
Elementary values: exact rational partial sums plus a rigorous tail bound (alternating series:
the first omitted term; atanh: geometric bound), then isolation between two adjacent 256-bit
dyadics is checked before a pair is printed.
"""
from fractions import Fraction as F
import hashlib, json, struct, sys
from decimal import Decimal

BITS = 256

# ---------- rigorous enclosures ----------
def atan_inv(n, terms):
    # atan(1/n) = sum (-1)^k / ((2k+1) n^(2k+1)), alternating decreasing
    s = F(0)
    for k in range(terms):
        s += F((-1) ** k, (2 * k + 1) * n ** (2 * k + 1))
    t = F(1, (2 * terms + 1) * n ** (2 * terms + 1))
    return s - t, s + t

def pi_enc():
    a = atan_inv(5, 300)
    b = atan_inv(239, 120)
    return 16 * a[0] - 4 * b[1], 16 * a[1] - 4 * b[0]

def sin_cos_enc(x, odd, terms=160):
    # Taylor at rational x, |x| <= 4: terms decrease after k > |x|; alternating -> first omitted term
    s = F(0)
    for k in range(terms):
        n = 2 * k + (1 if odd else 0)
        s += F((-1) ** k) * x ** n / fact(n)
    n = 2 * terms + (1 if odd else 0)
    t = abs(x) ** n / fact(n)
    return s - t, s + t

def exp_enc(x, terms=200):
    # |x| <= 1: exp(x) = sum x^n/n!, tail <= 2 |x|^N / N!
    s = sum(x ** n / fact(n) for n in range(terms))
    t = 2 * abs(x) ** terms / fact(terms)
    return s - t, s + t

def ln_enc(x, terms=600):
    # ln x = 2 atanh(z), z = (x-1)/(x+1), 0 < z <= 1/2; tail <= 2 z^(2N+1) / ((2N+1)(1-z^2))
    z = (x - 1) / (x + 1)
    s = sum(2 * z ** (2 * k + 1) / (2 * k + 1) for k in range(terms))
    t = 2 * z ** (2 * terms + 1) / ((2 * terms + 1) * (1 - z * z))
    return s - t, s + t

_f = [1]
def fact(n):
    while len(_f) <= n:
        _f.append(_f[-1] * len(_f))
    return _f[n]

def sqrt_enc(q):
    # integer square roots at high precision
    p, d = q.numerator, q.denominator
    sh = 1400
    r = isqrt(p * (1 << (2 * sh)) // d)
    return F(r, 1 << sh), F(r + 1, 1 << sh)

def isqrt(n):
    import math
    return math.isqrt(n)

# ---------- 256-bit dyadic isolation ----------
def floor_log2(v):
    # v > 0 rational
    e = v.numerator.bit_length() - v.denominator.bit_length()
    while F(2) ** e > v:
        e -= 1
    while F(2) ** (e + 1) <= v:
        e += 1
    return e

def dyadic_pair(lo, hi):
    """Adjacent 256-bit dyadics (dlo, dhi) with dlo <= lo <= hi <= dhi; asserts isolation."""
    assert lo <= hi
    if lo > 0:
        e = floor_log2(lo)
        assert floor_log2(hi) == e, "binade crossing"
        sc = F(2) ** (BITS - 1 - e)
        m_lo = (lo * sc).numerator // (lo * sc).denominator
        m_hi = (hi * sc).numerator // (hi * sc).denominator
        assert m_lo == m_hi, "not isolated"
        assert F(m_lo) != lo * sc, "exact dyadic"
        return (m_lo, e - (BITS - 1)), (m_lo + 1, e - (BITS - 1))
    if hi < 0:
        (a, ea), (b, eb) = dyadic_pair(-hi, -lo)
        return (-b, eb), (-a, ea)
    raise AssertionError("straddles zero")

def hexd(m, e):
    sgn = "-" if m < 0 else ""
    return "%s0x%x*2^%d" % (sgn, abs(m), e)

def dval(m, e):
    return F(m) * F(2) ** e

def frac(v):
    v = F(v)
    return str(v.numerator) if v.denominator == 1 else "%d/%d" % (v.numerator, v.denominator)

def round_toward_zero(v, bits):
    if v == 0:
        return F(0)
    s = 1 if v > 0 else -1
    a = abs(v)
    e = floor_log2(a)
    sc = F(2) ** (bits - 1 - e)
    m = (a * sc).numerator // (a * sc).denominator
    return s * F(m) / sc

out = {}

# ---------- elementary ----------
PI = pi_enc()
(pl, ph) = dyadic_pair(*PI)
assert hexd(*pl) == "0xc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22*2^-254", hexd(*pl)

elem = {}
def put(name, enc):
    lo, hi = dyadic_pair(*enc)
    elem[name] = {"lo": hexd(*lo), "hi": hexd(*hi)}
    return dval(*lo), dval(*hi)

put("sin(1)", sin_cos_enc(F(1), True))
put("cos(1)", sin_cos_enc(F(1), False))
put("sin(-1)", sin_cos_enc(F(-1), True))
put("exp(-1)", exp_enc(F(-1)))
# exact Niven points, by theorem (no computation): reduced r*pi^1
elem["sin(1/6*pi^1)"] = {"lo": "1/2", "hi": "1/2"}
elem["cos(1/3*pi^1)"] = {"lo": "1/2", "hi": "1/2"}
elem["sin(1/2*pi^1)"] = {"lo": "1", "hi": "1"}
elem["cos(1*pi^1)"] = {"lo": "-1", "hi": "-1"}
elem["sin(-7/6*pi^1)"] = {"lo": "1/2", "hi": "1/2"}
elem["sqrt(9/4*pi^2)"] = {"lo": "3/2*pi^1", "hi": "3/2*pi^1"}
# a non-Niven multiple of pi: sin(1/4*pi^1) = sqrt(2)/2, isolated by refining pi then sin
q = sqrt_enc(F(2))
put("sin(1/4*pi^1)", (q[0] / 2, q[1] / 2))
# cross-check sin(pi/4) through the Taylor series on the pi enclosure (monotone on 0..pi/2)
def dn(v, b=1400):
    return F((v * 2 ** b).numerator // (v * 2 ** b).denominator, 2 ** b)
p4l, p4h = dn(PI[0] / 4), dn(PI[1] / 4) + F(1, 2 ** 1400)
sa = sin_cos_enc(p4l, True, 120)[0]
sb = sin_cos_enc(p4h, True, 120)[1]
assert dyadic_pair(sa, sb) == dyadic_pair(q[0] / 2, q[1] / 2)
out["elementary_add"] = elem

def enc_pair(f_enc):
    lo, hi = dyadic_pair(*f_enc)
    return dval(*lo), dval(*hi)

# ---------- affine forms ----------
aff = {}
# mul: x = 3 + 1/5 e1 + rx 1/100 ; y = 2 + 1/10 e1 + 1/5 e2
x0, x1, rx = F(3), F(1, 5), F(1, 100)
y0, y1, y2, ry = F(2), F(1, 10), F(1, 5), F(0)
z0 = x0 * y0
z1 = x0 * y1 + y0 * x1
z2 = x0 * y2
radx, rady = abs(x1) + rx, abs(y1) + abs(y2) + ry
rz = abs(x0) * ry + abs(y0) * rx + radx * rady
half = abs(z1) + abs(z2) + rz
aff["mul"] = {"x": {"x0": "3", "e1": "1/5", "r": "1/100"}, "y": {"x0": "2", "e1": "1/10", "e2": "1/5", "r": "0"},
              "z": {"x0": frac(z0), "e1": frac(z1), "e2": frac(z2), "r": frac(rz)},
              "wc": frac(z0 - half) + "..=" + frac(z0 + half)}

def minrange(name, xin, a, b, s_exact_enc, fa, fb):
    # s_exact_enc: enclosure (lo, hi) of f' at the chosen end; take the end nearer zero, round toward zero 64 bits
    sl, sh = s_exact_enc
    near = sl if abs(sl) <= abs(sh) else sh
    s = round_toward_zero(near, 64)
    ga = (fa[0] - s * a, fa[1] - s * a)
    gb = (fb[0] - s * b, fb[1] - s * b)
    G = (min(ga[0], gb[0]), max(ga[1], gb[1]))
    mid, rad = (G[0] + G[1]) / 2, (G[1] - G[0]) / 2
    X0, X1 = xin
    z0 = s * X0 + mid
    z1 = s * X1
    rz = rad
    h = abs(z1) + rz
    aff[name] = {"x": {"x0": frac(X0), "e1": frac(X1), "r": "0"}, "a..=b": frac(a) + "..=" + frac(b),
                 "s": frac(s), "G": frac(G[0]) + "..=" + frac(G[1]),
                 "z": {"x0": frac(z0), "e1": frac(z1), "r": frac(rz)},
                 "wc": frac(z0 - h) + "..=" + frac(z0 + h)}
    return z0 - h, z0 + h

# sqrt: x = 4 + 1 e1, a..=b = 3..=5, slope at b: 1/(2 sqrt 5)
s5 = enc_pair(sqrt_enc(F(5)))
s3 = enc_pair(sqrt_enc(F(3)))
w = minrange("sqrt", (F(4), F(1)), F(3), F(5), (1 / (2 * s5[1]), 1 / (2 * s5[0])), s3, s5)
assert hexd(int(F(aff["sqrt"]["s"]) * 2 ** 66), -66) == "0xe4f92e2dff6ec9ab*2^-66"
assert w[0] <= s3[0] and w[1] >= s5[1]
# recip: x = 2 + 1/2 e1, a..=b = 3/2..=5/2, slope -1/b^2 at b (exact), 1/t exact at the ends
a, b = F(3, 2), F(5, 2)
w = minrange("recip", (F(2), F(1, 2)), a, b, (-1 / b ** 2, -1 / b ** 2), (1 / a, 1 / a), (1 / b, 1 / b))
assert w[0] <= 1 / b and w[1] >= 1 / a
# exp: x = 0 + 1/2 e1, a..=b = -1/2..=1/2, slope exp(a)
ea = enc_pair(exp_enc(F(-1, 2)))
eb = enc_pair(exp_enc(F(1, 2)))
w = minrange("exp", (F(0), F(1, 2)), F(-1, 2), F(1, 2), ea, ea, eb)
assert w[0] <= ea[0] and w[1] >= eb[1]
# ln: x = 2 + 1/2 e1, a..=b = 3/2..=5/2, slope 1/b (exact)
la = enc_pair(ln_enc(F(3, 2)))
lb = enc_pair(ln_enc(F(5, 2)))
w = minrange("ln", (F(2), F(1, 2)), F(3, 2), F(5, 2), (F(2, 5), F(2, 5)), la, lb)
assert w[0] <= la[0] and w[1] >= lb[1]
# sin: x = 1/2 + 1/4 e1, a..=b = 1/4..=3/4, range form, no extremum inside (pi/2 > 3/4)
sa = enc_pair(sin_cos_enc(F(1, 4), True))
sb = enc_pair(sin_cos_enc(F(3, 4), True))
R = (sa[0], sb[1])
aff["sin"] = {"x": {"x0": "1/2", "e1": "1/4", "r": "0"}, "a..=b": "1/4..=3/4",
              "R": frac(R[0]) + "..=" + frac(R[1]),
              "z": {"x0": frac((R[0] + R[1]) / 2), "e1": "0", "r": frac((R[1] - R[0]) / 2)},
              "wc": frac(R[0]) + "..=" + frac(R[1])}
# x^2, n even, straddling zero: x = 1/2 + 1 e1, a..=b = -1/2..=3/2
x0, x1 = F(1, 2), F(1)
fz0, fz1, frz = x0 * x0, 2 * x0 * x1, abs(x1) * abs(x1)
fold_lo = fz0 - abs(fz1) - frz
m, M = F(0), max(F(1, 4), F(9, 4))
aff["pow2_straddling"] = {"x": {"x0": "1/2", "e1": "1", "r": "0"}, "a..=b": "-1/2..=3/2",
                          "fold": {"x0": frac(fz0), "e1": frac(fz1), "r": frac(frz), "wc_lo": frac(fold_lo)},
                          "rule": "fold wc.lo < min(t^2) = 0, so the range form",
                          "z": {"x0": frac((m + M) / 2), "e1": "0", "r": frac((M - m) / 2)},
                          "wc": frac(m) + "..=" + frac(M)}
out["affine"] = aff

# ---------- producer enclosure decimal ----------
out["producer_decimal"] = {"double(0.1) exact": str(Decimal(0.1)), "shortest": repr(0.1)}

# ---------- Philox4x32-10 KATs ----------
M0, M1, W0, W1 = 0xD2511F53, 0xCD9E8D57, 0x9E3779B9, 0xBB67AE85
def philox(ctr, key):
    c = list(ctr); k = list(key)
    for r in range(10):
        if r:
            k = [(k[0] + W0) & 0xffffffff, (k[1] + W1) & 0xffffffff]
        p0, p1 = M0 * c[0], M1 * c[2]
        c = [((p1 >> 32) ^ c[1] ^ k[0]) & 0xffffffff, p1 & 0xffffffff,
             ((p0 >> 32) ^ c[3] ^ k[1]) & 0xffffffff, p0 & 0xffffffff]
    return ["%08x" % v for v in c]
kat = [
    ([0, 0, 0, 0], [0, 0]),
    ([0xffffffff] * 4, [0xffffffff] * 2),
    ([0x243f6a88, 0x85a308d3, 0x13198a2e, 0x03707344], [0xa4093822, 0x299f31d0]),
]
out["philox_kat"] = [{"ctr": ["%08x" % v for v in c], "key": ["%08x" % v for v in k], "out": philox(c, k)} for c, k in kat]
# stream framing: recompute the first case of rng_vector_01.json with stream_id as raw 32 bytes
def lp(b): return struct.pack("<Q", len(b)) + b
sid = hashlib.sha256(b"world.drive_avg.vsup").digest()
d = hashlib.sha256(lp(b"lithos.rng.v1") + lp(struct.pack("<Q", 1)) + lp(struct.pack("<I", 0)) + lp(sid)).digest()
dw = struct.unpack("<8I", d)
w0 = philox([0, 0, dw[2], dw[3]], [dw[0], dw[1]])
out["rng_case1_check"] = {"stream_id": sid.hex(), "derive": d.hex(), "words0": w0}

# ---------- composite vector respelling ----------
def H(b): return hashlib.sha256(b).digest()
bound_amb = b'{"ambient":"-20degC..=50degC"}'
bound_ref = b'{"ref":".pad"}'
h_amb, h_ref = H(bound_amb), H(bound_ref)
k7 = bytes.fromhex("9a680f4a155e2c9f19b174613852a8a7eac88e05d2ff421ac144ccb4e16c4d41")
nc = [("cuprite:esc_a.drv.driver_config", "89e395b22ca279b1203ed190c579797555a9b63b635a996c3742d8343b78705b"),
      ("cuprite:esc_a.i_a.duty_max_allowed", "475738a76e6944ec97452e9a4c4154eeaa22bd21b4a05f4724b53e08f3b4ee86")]
def listpart(items):  # items: (id, raw bytes) -> sorted by id bytes
    return b"".join(lp(v) for _, v in sorted(items, key=lambda t: t[0].encode()))
# old spelling must reproduce the published hash (checks the rule)
old_amb = H(b'{"ambient":"-20..=50 degC"}')
def expr_hash(hamb):
    return H(lp(b"lithos.expr.v1") + lp(k7) + lp(listpart([(i, bytes.fromhex(h)) for i, h in nc]))
             + lp(listpart([("ambient", hamb), ("ref", h_ref)])))
assert expr_hash(old_amb).hex() == "d4d6e2ad2e577b80a8ee74a3a7a34715746e78c613d06c93fd1aaa966d9a2ecc"
eh = expr_hash(h_amb)
pr_inputs = [("cuprite:esc_a.board_netlist", "4caa71845cdfefcaf17ab69eb84870c58fc8ac8f7ec9fa1a13ec77cb7ca61068"),
             ("cuprite:esc_a.i_a.duty_max_allowed", "475738a76e6944ec97452e9a4c4154eeaa22bd21b4a05f4724b53e08f3b4ee86")]
def proofreq(proves):
    return H(lp(b"lithos.proofreq.v1") + lp(proves) + lp(listpart([(i, bytes.fromhex(h)) for i, h in pr_inputs]))
             + lp(bytes.fromhex("7a2a6588fd5a1eaf38cd64ee8605769d014a4894bb5e75531134df94b428a66b"))
             + lp(bytes.fromhex("2e507a7dc80cabcc1e5ee7a12665b0629dd3aef058ef2f36e9867f78d72f2964"))
             + lp(bytes.fromhex("0c030586945fe504b604ecc2e875c38ede400cd5cd73da9730302162e6b02c6f")))
assert proofreq(expr_hash(old_amb)).hex() == "c2dbd1bd43cd6d82c54b384f5d2124964135c7183f8f7dbaee33c365a646a7d3"
out["composite"] = {"bound_ambient": h_amb.hex(), "expr": eh.hex(), "proofreq": proofreq(eh).hex()}

json.dump(out, sys.stdout, indent=1)
