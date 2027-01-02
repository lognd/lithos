// Second program for chapter 3: it knows no range, no step and no kind. It takes every input of a small program, computes exact
// fractions, and says what it saw: the least and the greatest value, whether every value is a whole number of a step, and each event
// that a program may not have. A kind is seen by its effect: volts, amperes and seconds are made 2, 3 and 5 times as large, and the two
// sides of a sum have to grow alike.
// usage: numbers_attack < programs > answers         one program and one answer a line, written and read by numbers_attack.py
#include <stdio.h>
#include <stdlib.h>
typedef __int128 I;
typedef struct { I n, d; } R;
typedef struct { R v, s; int err; } V;                       // the value, the same with larger units, an outcome that is an error
enum { NAME, CONST, ADD, SUB, MUL, DIV, NEG, ABS, MIN, MAX, CLAMP, FLOORDIV, CEILDIV, ROUNDDIV, MOD, BAND, BOR, BXOR, SHL, SHR, IF, LT, LE, GT, GE,
  EQ, NE, LAND, LOR, LNOT, TO, INV, BITS, CAT, BIT, CATCH };
enum { MIXED = 1, ZERODIV = 2, NEGDIV = 4, NEGBITS = 8, NOTWHOLE = 16, CROSSED = 32, OFFSTEP = 64, OUTSIDE = 128, TRUES = 256, FALSES = 512, TOOBIG = 1024,
  OFFCLAIM = 2048, NOBIT = 4096, FOLDED = 8192 };
typedef struct { int op; long a[8]; R q; } Op;
static Op op[64]; static int nop, seen;
static I gcd(I a, I b) { if (a < 0) a = -a; while (b) { I t = a % b; a = b; b = t < 0 ? -t : t; } return a; }
static R lower(R x) { if (x.n > ((I)1 << 60) || x.n < -((I)1 << 60) || x.d > ((I)1 << 60)) { I g = gcd(x.n, x.d); if (g > 1) { x.n /= g; x.d /= g; } } return x; }
static I times(I a, I b) { I r; if (__builtin_mul_overflow(a, b, &r)) { seen |= TOOBIG; return 1; } return r; }
static R rat(I n, I d) { if (d < 0) { n = -n; d = -d; } R r = {n, d}; return lower(r); }
static R add(R a, R b) { I r; if (__builtin_add_overflow(times(a.n, b.d), times(b.n, a.d), &r)) seen |= TOOBIG; return rat(r, times(a.d, b.d)); }
static R neg(R a) { a.n = -a.n; return a; }
static R mul(R a, R b) { return rat(times(a.n, b.n), times(a.d, b.d)); }
static R dvd(R a, R b) { return rat(times(a.n, b.d), times(a.d, b.n)); }
static int cmp(R a, R b) { I x = times(a.n, b.d), y = times(b.n, a.d); return (x > y) - (x < y); }
static I down(R a) { I q = a.n / a.d; return q * a.d > a.n ? q - 1 : q; }
static int isint(R a) { return a.n % a.d == 0; }
// the nearest whole number is found among its neighbours, not by a formula: of two equally near ones the one farther from zero
static I nearest(R a) { I best = down(a) - 1; for (I k = best + 1; k <= best + 3; k++) { R p = add(a, rat(-k, 1)), q = add(a, rat(-best, 1)); if (p.n < 0) p = neg(p); if (q.n < 0) q = neg(q);
  int c = cmp(p, q); if (c < 0 || (c == 0 && (k < 0 ? -k : k) > (best < 0 ? -best : best))) best = k; } return best; }
static I turned(R a, int how) { if (how == 1) return nearest(a); if (how == 2) return down(a); if (how == 3) return -down(neg(a)); if (how == 4) return a.n < 0 ? -down(neg(a)) : down(a); return a.n / a.d; }
static void alike(V a, V b) { if (a.err || b.err) return; if (a.v.n && b.v.n && cmp(mul(a.v, b.s), mul(b.v, a.s))) seen |= MIXED; }      // both sides grow by one factor
static R grow(long v, long a, long s) { long n = 1, d = 1, p[3] = {2, 3, 5}, k[3] = {v, a, s}; for (int i = 0; i < 3; i++) for (long j = 0; j < labs(k[i]); j++) { if (k[i] > 0) n *= p[i]; else d *= p[i]; } return rat(n, d); }
static int whole1(V a) { if (a.v.n && cmp(a.v, a.s)) seen |= NOTWHOLE; if (!isint(a.v)) { seen |= NOTWHOLE; return 0; } return 1; }      // a whole number, and not a quantity
static int takes(int op) { return op <= CONST ? 0 : op == CLAMP || op == IF ? 3 : op == NEG || op == ABS || op == LNOT || op == TO || op == INV || op == BITS ? 1 : 2; }
static V run(const long *in, const R *unit, const R *big) {
  static V z, st[64]; int n = 0;
  for (int i = 0; i < nop; i++) {
    Op *o = &op[i]; V r = z, *t = st + n; int k = takes(o->op), stop = 0;
    if (o->op != IF && o->op != CATCH) for (int j = k; j && !stop; j--) if (t[-j].err) { t[-k] = t[-j]; n -= k - 1; stop = 1; }      // a panic or an error goes on through the whole expression
    if (stop) continue;
    switch (o->op) {
      case NAME: r.v = mul(rat(in[o->a[0]], 1), unit[o->a[0]]); r.s = mul(r.v, big[o->a[0]]); st[n++] = r; break;
      case CONST: r.v = o->q; r.s = mul(o->q, grow(o->a[0], o->a[1], o->a[2])); st[n++] = r; break;
      case ADD: alike(t[-2], t[-1]); t[-2].v = add(t[-2].v, t[-1].v); t[-2].s = add(t[-2].s, t[-1].s); n--; break;
      case SUB: alike(t[-2], t[-1]); t[-2].v = add(t[-2].v, neg(t[-1].v)); t[-2].s = add(t[-2].s, neg(t[-1].s)); n--; break;
      case MUL: t[-2].v = mul(t[-2].v, t[-1].v); t[-2].s = mul(t[-2].s, t[-1].s); n--; break;
      case DIV: if (!t[-1].v.n) { seen |= ZERODIV; return z; } t[-2].v = dvd(t[-2].v, t[-1].v); t[-2].s = dvd(t[-2].s, t[-1].s); n--; break;
      case NEG: t[-1].v = neg(t[-1].v); t[-1].s = neg(t[-1].s); break;
      case ABS: if (t[-1].v.n < 0) { t[-1].v = neg(t[-1].v); t[-1].s = neg(t[-1].s); } break;
      case MIN: alike(t[-2], t[-1]); if (cmp(t[-1].v, t[-2].v) < 0) t[-2] = t[-1]; n--; break;
      case MAX: alike(t[-2], t[-1]); if (cmp(t[-1].v, t[-2].v) > 0) t[-2] = t[-1]; n--; break;
      case CLAMP: alike(t[-3], t[-2]); alike(t[-3], t[-1]); alike(t[-2], t[-1]); if (cmp(t[-2].v, t[-1].v) > 0) { seen |= CROSSED; return z; }
        if (cmp(t[-3].v, t[-2].v) < 0) t[-3] = t[-2]; else if (cmp(t[-3].v, t[-1].v) > 0) t[-3] = t[-1]; n -= 2; break;
      case FLOORDIV: case CEILDIV: case ROUNDDIV: case MOD: {
        alike(t[-2], t[-1]); if (!t[-1].v.n) { seen |= ZERODIV; return z; } R q = dvd(t[-2].v, t[-1].v);
        if (o->op == MOD) { if (t[-1].v.n < 0) { seen |= NEGDIV; return z; } R k = rat(-down(q), 1); t[-2].v = add(t[-2].v, mul(k, t[-1].v)); t[-2].s = add(t[-2].s, mul(k, t[-1].s)); }
        else { t[-2].v = t[-2].s = rat(turned(q, o->op == FLOORDIV ? 2 : o->op == CEILDIV ? 3 : 1), 1); }
        n--; break; }
      case BAND: case BOR: case BXOR: { if (!whole1(t[-2]) || !whole1(t[-1])) return z; I a = t[-2].v.n / t[-2].v.d, b = t[-1].v.n / t[-1].v.d; if (a < 0 || b < 0) { seen |= NEGBITS; return z; }
        t[-2].v = t[-2].s = rat(o->op == BAND ? a & b : o->op == BOR ? a | b : a ^ b, 1); n--; break; }
      case SHL: case SHR: { if (!whole1(t[-2]) || !whole1(t[-1])) return z; I a = t[-2].v.n / t[-2].v.d, b = t[-1].v.n / t[-1].v.d; if (b < 0) { seen |= NEGBITS; return z; }
        if (o->op == SHL && b > 60) { seen |= TOOBIG; return z; } for (; b; b--) a = o->op == SHL ? 2 * a : down(rat(a, 2)); t[-2].v = t[-2].s = rat(a, 1); n--; break; }
      case IF: if (o->a[0]) alike(t[-2], t[-1]); if (!t[-3].err) t[-3] = t[-3].v.n ? t[-2] : t[-1]; n -= 2; break;
      case CATCH: alike(t[-2], t[-1]); if (t[-2].err == 2) t[-2] = t[-1]; n--; break;      // an error, and never a panic
      case LT: case LE: case GT: case GE: case EQ: case NE: { if (o->a[0]) alike(t[-2], t[-1]); int c = cmp(t[-2].v, t[-1].v), b = o->op == LT ? c < 0 : o->op == LE ? c <= 0 : o->op == GT ? c > 0 : o->op == GE ? c >= 0 : o->op == EQ ? !c : !!c;
        seen |= b ? TRUES : FALSES; t[-2].v = t[-2].s = rat(b, 1); n--; break; }
      case LAND: t[-2].v = t[-2].s = rat(t[-2].v.n && t[-1].v.n, 1); n--; break;
      case LOR: t[-2].v = t[-2].s = rat(t[-2].v.n || t[-1].v.n, 1); n--; break;
      case LNOT: t[-1].v = t[-1].s = rat(!t[-1].v.n, 1); break;
      case TO: {                                             // step q with its kind, least and greatest count, rounding word, range word
        R g = grow(o->a[0], o->a[1], o->a[2]), c = dvd(t[-1].v, o->q); if (t[-1].v.n && cmp(t[-1].s, mul(t[-1].v, g))) seen |= MIXED;
        if (!o->a[5] && !isint(c)) { seen |= OFFSTEP; return z; }
        I k = turned(c, o->a[5]), lo = o->a[3], hi = o->a[4];
        if (k < lo || k > hi) { int w = o->a[6]; if (!w) { seen |= OUTSIDE; return z; } if (w == 1) k = k < lo ? lo : hi; if (w == 2) k -= (hi - lo + 1) * down(rat(k - lo, hi - lo + 1));
          if (w > 2) { t[-1].err = w - 2; } }
        t[-1].v = mul(rat(k, 1), o->q); t[-1].s = mul(t[-1].v, g); break; }
      case INV: if (!whole1(t[-1])) return z; t[-1].v = t[-1].s = add(rat(o->a[0], 1), neg(t[-1].v)); break;
      case BITS: { if (!whole1(t[-1])) return z; I a = t[-1].v.n / t[-1].v.d, r2 = 0; for (int k = o->a[0]; k >= o->a[1]; k--) r2 = 2 * r2 + (a >> k & 1); t[-1].v = t[-1].s = rat(r2, 1); break; }
      case CAT: { if (!whole1(t[-2]) || !whole1(t[-1])) return z; t[-2].v = t[-2].s = add(mul(t[-2].v, rat((I)1 << o->a[0], 1)), t[-1].v); n--; break; }
      case BIT: { if (!whole1(t[-2]) || !whole1(t[-1])) return z; I a = t[-2].v.n / t[-2].v.d, k = t[-1].v.n / t[-1].v.d; if (k < 0 || k >= o->a[0]) { seen |= NOBIT; return z; } t[-2].v = t[-2].s = rat(a >> (int)k & 1, 1); n--; break; }
    }
  }
  return st[0];
}
static void show(R x) { I g = gcd(x.n, x.d); if (g) { x.n /= g; x.d /= g; } printf(" %lld %lld", (long long)x.n, (long long)x.d); }
int main(void) {
  int id, names;
  while (scanf("%d %d", &id, &names) == 2) {
    long lo[8], hi[8], nz[8], at[3][8], in[8], x, y, e[3]; R unit[8], big[8], claim, least = {0, 0}, most = {0, 0}, here[3] = {{0, 1}, {0, 1}, {0, 1}}, ratio = {0, 0}; int herr[3] = {0}, first = 1, uneven = 0; long inputs = 0;
    for (int k = 0; k < names; k++) { if (scanf("%ld %ld %ld %ld %ld %ld %ld %ld %ld %ld %ld", &lo[k], &hi[k], &nz[k], &x, &y, &e[0], &e[1], &e[2], &at[0][k], &at[1][k], &at[2][k]) != 11) return 2; unit[k] = rat(x, y); big[k] = grow(e[0], e[1], e[2]); }
    if (scanf("%d", &nop) != 1) return 2;
    for (int k = 0; k < nop; k++) { if (scanf("%d %ld %ld %ld %ld %ld %ld %ld %ld %ld", &op[k].op, &op[k].a[0], &op[k].a[1], &op[k].a[2], &op[k].a[3], &op[k].a[4], &op[k].a[5], &op[k].a[6], &x, &y) != 10) return 2; op[k].q = rat(x, y); }
    long fold[3]; if (scanf("%ld %ld %ld %ld %ld", &x, &y, &fold[0], &fold[1], &fold[2]) != 5) return 2;                           // the claimed step; name, operator and count of a folded comparison
    claim = rat(x, y); seen = 0; for (int k = 0; k < names; k++) in[k] = lo[k];
    for (;;) {
      int skip = 0, isat[3] = {1, 1, 1}; for (int k = 0; k < names; k++) { if (nz[k] && !in[k]) skip = 1; for (int j = 0; j < 3; j++) if (in[k] != at[j][k]) isat[j] = 0; }
      if (!skip) {
        int before = seen; seen = 0; V r = run(in, unit, big); int bad = seen & ~(TRUES | FALSES); seen |= before; inputs++;
        for (int j = 0; j < 3; j++) if (isat[j]) { here[j] = r.v; herr[j] = bad ? 9 : r.err; }
        if (!bad && !r.err) {
          if (first || cmp(r.v, least) < 0) least = r.v;
          if (first || cmp(r.v, most) > 0) most = r.v;
          if (claim.n && !isint(dvd(r.v, claim))) seen |= OFFCLAIM;
          if (r.v.n) { R q = dvd(r.s, r.v); if (ratio.d && cmp(q, ratio)) uneven = 1; ratio = q; }
          if (fold[0] >= 0) { long c = in[fold[0]], k = fold[2]; int t = fold[1] == LT ? c < k : fold[1] == LE ? c <= k : fold[1] == GT ? c > k : fold[1] == GE ? c >= k : fold[1] == EQ ? c == k : c != k; if (t != (r.v.n != 0)) seen |= FOLDED; }
          first = 0; }
      }
      int k = 0; while (k < names && ++in[k] > hi[k]) { in[k] = lo[k]; k++; }
      if (k == names) break;
    }
    printf("%d %d %d %d %ld", id, seen, !first, uneven, inputs); show(least); show(most); show(ratio);
    for (int j = 0; j < 3; j++) { show(here[j]); printf(" %d", herr[j]); }
    printf("\n");
  }
  return 0;
}
