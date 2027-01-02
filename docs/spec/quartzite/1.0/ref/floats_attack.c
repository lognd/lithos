// Second program for the f32 of chapter 3: the floating point unit of this machine, one operation at a time. It holds no range.
// It runs a program on the ends of its ranges, on their neighbours, on small and great values and on random ones, and says what it saw.
// usage: gcc -O2 -ffp-contract=off -o floats_attack floats_attack.c -lm
//        floats_attack <machine> < programs > answers     machine 0: as chapter 3 wants it; 1: small results and operands become zero;
//        2: a product and a sum are rounded once; 3: a double between the operations
#include <float.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
enum { NAME, CONST, ADD, SUB, MUL, DIV, NEG, ABS, MIN, MAX, CLAMP, IF, ROOT, FROM, TOF, TOI };
enum { ZERODIV = 1, NEGROOT = 2, GREAT = 4, OUTSIDE = 8, INEXACT = 16 };
typedef struct { int op; long a[6]; uint32_t bits; } Op;
static Op op[40]; static int nop, seen, machine; static uint64_t rng;
static float f(uint32_t b) { float x; memcpy(&x, &b, 4); return x; }
static uint32_t b(float x) { uint32_t y; if (x == 0) x = 0; memcpy(&y, &x, 4); return y; }
static uint64_t next(void) { rng += 0x9e3779b97f4a7c15ULL; uint64_t x = rng; x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9ULL; x = (x ^ (x >> 27)) * 0x94d049bb133111ebULL; return x ^ (x >> 31); }
static double small(double x) { return machine == 1 && fabs(x) < FLT_MIN ? 0 : x; }                              // what a flush does
static double one(int o, double x, double y) {                                                                      // one operation, rounded once
  if (machine == 3) return o == ADD ? x + y : o == SUB ? x - y : o == MUL ? x * y : x / y;
  volatile float p = (float)small(x), q = (float)small(y), r = o == ADD ? p + q : o == SUB ? p - q : o == MUL ? p * q : p / q; return small(r); }
// the value; an event ends it
static int run(const long double *in, double *out) {
  double st[40]; int pro[40] = {0}; double l[40], m[40]; int n = 0;
  for (int i = 0; i < nop; i++) {
    Op *o = &op[i]; double *t = st + n;
    switch (o->op) {
      case NAME: st[n] = (double)in[o->a[0]]; pro[n++] = 0; break;
      case CONST: st[n] = f(o->bits); pro[n++] = 0; break;
      case ADD: case SUB: case MUL: case DIV: {
        double x = t[-2], y = t[-1], r; int p = pro[n - 2], q = pro[n - 1];
        if (o->op == DIV && small(y) == 0) { seen |= ZERODIV; return 0; }
        if (machine == 2 && o->op == ADD && (p || q)) r = p ? fmaf(l[n - 2], m[n - 2], y) : fmaf(l[n - 1], m[n - 1], x);
        else if (machine == 2 && o->op == SUB && (p || q)) r = p ? fmaf(l[n - 2], m[n - 2], -y) : fmaf(-l[n - 1], m[n - 1], x);
        else r = one(o->op, x, y);
        n--; pro[n - 1] = o->op == MUL; if (o->op == MUL) { l[n - 1] = x; m[n - 1] = y; } st[n - 1] = r; break; }
      case NEG: t[-1] = -t[-1]; pro[n - 1] = 0; break;
      case ABS: t[-1] = fabs(t[-1]); pro[n - 1] = 0; break;
      case MIN: t[-2] = t[-1] < t[-2] ? t[-1] : t[-2]; n--; pro[n - 1] = 0; break;
      case MAX: t[-2] = t[-1] > t[-2] ? t[-1] : t[-2]; n--; pro[n - 1] = 0; break;
      case CLAMP: t[-3] = t[-3] < t[-2] ? t[-2] : t[-3] > t[-1] ? t[-1] : t[-3]; n -= 2; pro[n - 1] = 0; break;
      case IF: t[-3] = t[-3] > 0 ? t[-2] : t[-1]; n -= 2; pro[n - 1] = 0; break;
      case ROOT: { if (t[-1] < 0) { seen |= NEGROOT; return 0; } volatile float x = (float)small(t[-1]); t[-1] = machine == 3 ? sqrt(t[-1]) : small(sqrtf(x)); pro[n - 1] = 0; break; }
      case FROM: { volatile float p = (float)in[o->a[0]]; if (o->a[1]) p = ldexpf(p, -(int)o->a[1]); if (o->a[2] > 1) { volatile float d = (float)o->a[2]; p = p / d; } if (!o->a[3] && ldexpl((long double)p * o->a[2], (int)o->a[1]) != in[o->a[0]]) seen |= INEXACT; st[n] = p; pro[n++] = 0; break; }   // a whole number, its fraction bits, its decimal divisor, a rounding word
      case TOF: { double x = machine == 3 ? (double)(float)t[-1] : t[-1], lo = f((uint32_t)o->a[0]), hi = f((uint32_t)o->a[1]); if (x < lo || x > hi) { if (!o->a[2]) { seen |= OUTSIDE; return 0; } if (o->a[2] > 1) { *out = 0; return (int)o->a[2]; } x = x < lo ? lo : hi; } t[-1] = x; pro[n - 1] = 0; break; }
      case TOI: { double x = t[-1] * (double)o->a[4]; int h = (int)o->a[3]; x = h == 1 ? round(x) : h == 2 ? floor(x) : h == 3 ? ceil(x) : trunc(x);       // the product is exact: 24 bits by at most 20
        double lo = (double)o->a[0], hi = (double)o->a[1]; if (x < lo || x > hi) { if (!o->a[2]) { seen |= OUTSIDE; return 0; } if (o->a[2] > 1) { *out = 0; return (int)o->a[2]; } x = x < lo ? lo : hi; } *out = x; return 1; }
    }
    if (isinf(st[n - 1]) || (machine == 3 && fabs(st[n - 1]) > FLT_MAX)) { int k = i + 1; if (k < nop && op[k].op != TOF && op[k].op != TOI) { seen |= GREAT; return 0; } }
  }
  *out = machine == 3 ? (double)(float)st[0] : st[0]; return 1;
}
static long double pick(long double lo, long double hi, int isint) {
  float x; int k = (int)(next() % 8); uint32_t p = b((float)lo), q = b((float)hi);
  if (isint) { long double v = k == 0 ? lo : k == 1 ? hi : k == 2 ? floorl(hi / 2) : lo + floorl((long double)(next() >> 1) / 9223372036854775808.0L * (hi - lo + 1)); return v > hi ? hi : v; }
  if (k == 0) x = (float)lo; else if (k == 1) x = (float)hi; else if (k == 2) x = nextafterf((float)lo, INFINITY); else if (k == 3) x = nextafterf((float)hi, -INFINITY);
  else if (k == 4) { x = f((uint32_t)next()); if (isnan(x)) x = 0; } else if (k == 5) x = ldexpf((float)(next() >> 40), -(int)(next() % 180)) * (next() & 1 ? 1 : -1);
  else if (k == 6 && (p >> 31) == (q >> 31)) { uint32_t u = p < q ? p : q, v = p < q ? q : p; x = f(u + (uint32_t)(next() % ((uint64_t)(v - u) + 1))); }
  else x = (float)(lo + (hi - lo) * ((long double)(next() >> 11) / 9007199254740992.0L));
  return x < lo ? lo : x > hi ? hi : x == 0 ? 0 : x;
}
int main(int argc, char **argv) {
  int id, names; machine = argc > 1 ? atoi(argv[1]) : 0; rng = 12345;
  while (scanf("%d %d", &id, &names) == 2) {
    long double lo[6], hi[6], at[6], in[6]; double v, least = 0, most = 0, here = 0; long isint[6]; int state = 0, first = 1, runs = 0;
    for (int k = 0; k < names; k++) if (scanf("%Lf %Lf %ld %Lf", &lo[k], &hi[k], &isint[k], &at[k]) != 4) return 2;
    if (scanf("%d", &nop) != 1) return 2;
    for (int k = 0; k < nop; k++) if (scanf("%d %ld %ld %ld %ld %ld %ld %u", &op[k].op, &op[k].a[0], &op[k].a[1], &op[k].a[2], &op[k].a[3], &op[k].a[4], &op[k].a[5], &op[k].bits) != 8) return 2;
    seen = 0; { int before = seen; state = run(at, &here); if (seen & ~before) state = 9; }
    int corners = 1; for (int k = 0; k < names; k++) corners *= 3;                       // the two ends, and zero
    for (int c = 0; c < corners + 60; c++) {
      int skip = 0, z = c; for (int k = 0; k < names; k++, z /= 3) { in[k] = c >= corners ? pick(lo[k], hi[k], (int)isint[k]) : z % 3 == 0 ? lo[k] : z % 3 == 1 ? hi[k] : 0; if (in[k] < lo[k] || in[k] > hi[k]) skip = 1; }
      if (skip) continue;
      if (run(in, &v) == 1) { if (v == 0) v = 0; if (first || v < least) least = v; if (first || v > most) most = v; first = 0; }
      runs++;
    }
    printf("%d %d %d %d %.17g %.17g %.17g %d\n", id, seen, !first, state, least, most, here == 0 ? 0 : here, runs);
  }
  return 0;
}
