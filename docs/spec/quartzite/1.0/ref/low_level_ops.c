/* Second program for the arithmetic of page 23. It knows no formula of the reference: integers go bit by bit through one full adder,
   floats through the unit of this machine. It reads lines `<operation> <width> <width of the result> <a> <b> <c> <result>` (decimal,
   as low_level_attack.py writes them) and prints each line in which its own result is another one, then the number of lines.
   gcc -O2 -frounding-math -o low_level_ops low_level_ops.c */
#include <inttypes.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

typedef uint64_t U;
static int W;                                                        /* the width of the operands */
#define BIT(x, i) ((x) >> (i) & 1)

static U adder(U a, U b, int carry) {
    U r = 0;
    for (int i = 0; i < W; i++) {
        int x = BIT(a, i), y = BIT(b, i);
        r |= (U)(x ^ y ^ carry) << i;
        carry = (x & y) | (x & carry) | (y & carry);
    }
    return r;
}
static U inverse(U a) { U r = 0; for (int i = 0; i < W; i++) r |= (U)!BIT(a, i) << i; return r; }
static U minus(U a) { return adder(inverse(a), 0, 1); }
static int below(U a, U b) { for (int i = W - 1; i >= 0; i--) if (BIT(a, i) != BIT(b, i)) return BIT(b, i); return 0; }
static U flip(U a) { return a ^ (U)1 << (W - 1); }                   /* turns the order of signed numbers into that of unsigned ones */
static U left(U a, int in) { U r = in; for (int i = 1; i < W; i++) r |= BIT(a, i - 1) << i; return r; }
static U right(U a, int in) { U r = (U)in << (W - 1); for (int i = 1; i < W; i++) r |= BIT(a, i) << (i - 1); return r; }
static U product(U a, U b) { U r = 0; for (int i = 0; i < W; i++) { if (BIT(b, i)) r = adder(r, a, 0); a = left(a, 0); } return r; }

static void divide(U a, U b, U *q, U *r) {                           /* by hand, one digit after the other */
    *q = 0; *r = 0;
    if (b == 0) { *r = a; return; }
    for (int i = W - 1; i >= 0; i--) {
        int top = BIT(*r, W - 1);
        *r = left(*r, BIT(a, i));
        int fits = top || !below(*r, b);
        if (fits) *r = adder(*r, inverse(b), 1);
        *q = left(*q, fits);
    }
}
static U times(U a, U b, U (*f)(U, int), int in) {                   /* b steps of one bit; after W of them nothing changes any more */
    for (U i = 0; i < b && i <= (U)W; i++) a = f(a, in);
    return a;
}

static float real(U a) { uint32_t p = (uint32_t)a; float f; memcpy(&f, &p, 4); return f; }
static U pattern(float f) { uint32_t p; if (f != f) return 0x7fc00000; memcpy(&p, &f, 4); return p; }

static U result(const char *op, int to, U a, U b, U c) {
    U q, r;
    volatile float x = real(a), y = real(b);
    int na = BIT(a, W - 1), nb = BIT(b, W - 1);
    if (!strcmp(op, "add")) return adder(a, b, 0);
    if (!strcmp(op, "sub")) return adder(a, inverse(b), 1);
    if (!strcmp(op, "mul")) return product(a, b);
    if (!strcmp(op, "udiv")) return divide(a, b, &q, &r), q;
    if (!strcmp(op, "urem")) return divide(a, b, &q, &r), r;
    if (!strcmp(op, "sdiv")) return divide(na ? minus(a) : a, nb ? minus(b) : b, &q, &r), na != nb ? minus(q) : q;
    if (!strcmp(op, "srem")) return divide(na ? minus(a) : a, nb ? minus(b) : b, &q, &r), na ? minus(r) : r;
    if (!strcmp(op, "and")) { r = 0; for (int i = 0; i < W; i++) if (BIT(a, i) && BIT(b, i)) r |= (U)1 << i; return r; }
    if (!strcmp(op, "or")) { r = 0; for (int i = 0; i < W; i++) if (BIT(a, i) || BIT(b, i)) r |= (U)1 << i; return r; }
    if (!strcmp(op, "xor")) { r = 0; for (int i = 0; i < W; i++) if (BIT(a, i) != BIT(b, i)) r |= (U)1 << i; return r; }
    if (!strcmp(op, "not")) return inverse(a);
    if (!strcmp(op, "shl")) return times(a, b, left, 0);
    if (!strcmp(op, "lshr")) return times(a, b, right, 0);
    if (!strcmp(op, "ashr")) return times(a, b, right, na);
    if (!strcmp(op, "icmp.eq")) return !below(a, b) && !below(b, a);
    if (!strcmp(op, "icmp.ne")) return below(a, b) || below(b, a);
    if (!strcmp(op, "icmp.ult")) return below(a, b);
    if (!strcmp(op, "icmp.ule")) return !below(b, a);
    if (!strcmp(op, "icmp.slt")) return below(flip(a), flip(b));
    if (!strcmp(op, "icmp.sle")) return !below(flip(b), flip(a));
    if (!strcmp(op, "zext")) return a;
    if (!strcmp(op, "sext")) { r = a; for (int i = W; i < to; i++) r |= (U)na << i; return r; }
    if (!strcmp(op, "trunc")) { r = 0; for (int i = 0; i < to; i++) r |= BIT(a, i) << i; return r; }
    if (!strcmp(op, "select")) return a ? b : c;
    if (!strcmp(op, "bitcast")) return a;
    if (!strcmp(op, "fadd")) return pattern(x + y);
    if (!strcmp(op, "fsub")) return pattern(x - y);
    if (!strcmp(op, "fmul")) return pattern(x * y);
    if (!strcmp(op, "fdiv")) return pattern(x / y);
    if (!strcmp(op, "fsqrt")) return pattern(sqrtf(x));
    if (!strcmp(op, "fneg")) return a >= 0x80000000 ? a - 0x80000000 : a + 0x80000000;
    if (!strcmp(op, "fabs")) return a >= 0x80000000 ? a - 0x80000000 : a;
    if (!strcmp(op, "fcmp.oeq")) return x == y;
    if (!strcmp(op, "fcmp.olt")) return x < y;
    if (!strcmp(op, "fcmp.ole")) return x <= y;
    if (!strcmp(op, "fcmp.uno")) return x != x || y != y;
    if (!strcmp(op, "itof.s")) return pattern((float)(int32_t)(uint32_t)a);
    if (!strcmp(op, "itof.u")) return pattern((float)(uint32_t)a);
    double low = !strcmp(op, "ftoi.s") ? -2147483648.0 : 0, high = !strcmp(op, "ftoi.s") ? 2147483647.0 : 4294967295.0, d = x;
    if (d != d) return 0;                                            /* ftoi: every f32 and every i32 is exact as a double */
    d = d < 0 ? -floor(-d) : floor(d);
    return (uint32_t)(int64_t)(d < low ? low : d > high ? high : d);
}

int main(void) {
    static char op[32];
    U a, b, c, given, lines = 0, bad = 0;
    int to;
    while (scanf("%31s %d %d %" SCNu64 " %" SCNu64 " %" SCNu64 " %" SCNu64, op, &W, &to, &a, &b, &c, &given) == 7) {
        U own = result(op, to, a, b, c);
        lines++;
        if (own != given && bad++ < 5)
            printf("%s i%d %" PRIu64 " %" PRIu64 " %" PRIu64 ": %" PRIu64 ", the reference says %" PRIu64 "\n", op, W, a, b, c, own, given);
    }
    printf("arithmetic: %" PRIu64 " lines, %" PRIu64 " differ\n", lines, bad);
    return 0;
}
