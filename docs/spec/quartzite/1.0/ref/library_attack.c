/* The second program for chapter 21: comes to each answer of library.py by another way, and looks for a broken promise of the page.
   build:  gcc -O2 -ffp-contract=off -o library_attack library_attack.c -lm
   use:    library_attack cases < file      each line one call of the reference with its result, written by library_attack.py
           library_attack promises <seed> <rounds>      long runs of its own functions: limits, integral, filter, ramp, circle, table, quaternion
           library_attack floats <stride> <first>   the f32 functions against the mathematical library, for every <stride>-th f32 from <first> on
   Another way means here: no result is computed by rounding a formula. A rounded number is looked for with the definition of "nearest", in
   128 bits; the space vector is built from its sectors and times; a check sum is a remainder of polynomials; angles come from libm. */
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <math.h>
typedef __int128 big;
typedef int64_t i64;
enum { FINE = 32768 };
static long bad, seen;
#define TELL(...) do { if (bad++ < 12) { printf("  "); printf(__VA_ARGS__); printf("\n"); } } while (0)

static big mag(big a) { return a < 0 ? -a : a; }
/* p is the whole number next to N / D, a half away from zero */
static int nearest(big N, big D, big p) { big r = 2 * mag(p * D - N); return r < D || (r == D && mag(p) * D > mag(N)); }
static i64 seek(big N, big D) { i64 p = (i64)((long double)N / (long double)D); for (i64 k = 0; k < 4; k++) { if (nearest(N, D, p + k)) return p + k; if (nearest(N, D, p - k)) return p - k; } return INT64_MIN; }

typedef struct { i64 qd, ud, tsn, tsd, kpn, kpd, kin, kid, kdn, kdd, taun, taud, lon, lod, hin, hid; } Cfg;
typedef struct { i64 i, f, on; } St;
/* first whole number at or above n / d, last at or below: by counting on from an estimate */
static i64 above(big n, big d) { i64 c = (i64)((long double)n / d) - 2; while ((big)c * d < n) c++; return c; }
static i64 below(big n, big d) { i64 c = (i64)((long double)n / d) + 2; while ((big)c * d > n) c--; return c; }
/* the smallest step from f toward x that covers at least a / b of the way */
static i64 toward(i64 f, i64 x, big a, big b) {
    i64 way = llabs(x - f), lo = 0, hi = way;
    while (lo < hi) { i64 m = lo + (hi - lo) / 2; if ((big)m * b >= (big)way * a) hi = m; else lo = m + 1; }
    return x > f ? f + lo : f - lo;
}
static i64 pid(const Cfg *c, St *s, i64 r, i64 y, int has_room, i64 room) {
    i64 lo = above((big)c->lon * c->ud, c->lod) * FINE, hi = below((big)c->hin * c->ud, c->hid) * FINE;
    if (has_room) { i64 m = room > 0 ? room * FINE : 0; if (hi > m) hi = m; if (lo < -m) lo = -m; }
    i64 e = r - y, i = s->i, d = 0;
    if (i > hi) i = hi;
    if (i < lo) i = lo;
    i64 p = seek((big)c->kpn * e * c->ud * FINE, (big)c->kpd * c->qd);
    i64 g = seek((big)c->kin * c->tsn * e * c->ud * FINE, (big)c->kid * c->tsd * c->qd);
    big sum = (big)c->taun * c->tsd + (big)c->tsn * c->taud;             /* tau + ts, over taud * tsd */
    if (c->kdn) {
        i64 x = y * FINE;
        if (!s->on) { s->f = x; s->on = 1; }
        d = seek((big)c->kdn * c->taud * c->tsd * (s->f - x) * c->ud, (big)c->kdd * sum * c->qd);
        s->f = toward(s->f, x, (big)c->tsn * c->taud, sum);
    } else s->on = 0;
    i64 v = p + i + d;
    int stop = (v > hi && g > 0) || (v < lo && g < 0);
    if (!stop) { i += g; if (i > hi) i = hi; if (i < lo) i = lo; }
    s->i = i;
    if (v > hi) v = hi;
    if (v < lo) v = lo;
    return seek(v, FINE);
}
static i64 filter(i64 tsn, i64 tsd, i64 taun, i64 taud, St *s, i64 x) {
    if (!s->on) { s->f = x * FINE; s->on = 1; }
    s->f = toward(s->f, x * FINE, (big)tsn * taud, (big)taun * tsd + (big)tsn * taud);
    return seek(s->f, FINE);
}
static i64 ramp(i64 ud, i64 tsn, i64 tsd, i64 un, i64 ut, i64 dn, i64 dt, St *s, i64 x) {
    i64 up = below((big)un * tsn * ud * FINE, (big)ut * tsd), down = below((big)dn * tsn * ud * FINE, (big)dt * tsd), g = x * FINE;
    if (g > s->f) s->f = g - s->f > up ? s->f + up : g; else s->f = s->f - g > down ? s->f - down : g;
    return seek(s->f, FINE);
}

static int kernel(int a) {                                              /* the sine of a turn as the compiled code has it, by symmetry from one quarter */
    if (a >= 32768) return -kernel(a - 32768);
    if (a > 16384) return kernel(32768 - a);
    int s = (a * a + 8192) / 16384;
    long long t = -284;
    t = 5207 + ((s * t + 8192) >> 14); t = -42330 + ((s * t + 8192) >> 14); t = 102943 + ((s * t + 8192) >> 14);
    return (int)((a * t + 16384) >> 15);
}
static i64 clip(i64 v, i64 lo, i64 hi) { return v < lo ? lo : v > hi ? hi : v; }
static void turned(i64 lo, i64 hi, big a, big b, big den, int th, i64 *o) { /* a and b over den */
    big c = kernel((th + 16384) & 65535), s = kernel(th);
    o[0] = clip(seek(a * c + b * s, den * FINE), lo, hi);
    o[1] = clip(seek(b * c - a * s, den * FINE), lo, hi);
}
/* the classical space vector: the sector, the times of its two edges, the rest shared by both zero vectors */
static void sectors(long double al, long double be, long double bus, long double *o) {
    long double len = hypotl(al, be), th = atan2l(be, al), pi = acosl(-1.0L), k = sqrtl(3.0L) * len / bus;
    if (th < 0) th += 2 * pi;
    int n = (int)(th / (pi / 3)); if (n > 5) n = 5;
    long double x = th - n * pi / 3, t1 = k * sinl(pi / 3 - x), t2 = k * sinl(x), t0 = 1 - t1 - t2;
    static const int first[6] = {4, 6, 2, 3, 1, 5};                     /* the switches of vector n, a is bit 2 */
    for (int j = 0; j < 3; j++) { int bit = 4 >> j; o[j] = t0 / 2 + (first[n] & bit ? t1 : 0) + (first[(n + 1) % 6] & bit ? t2 : 0); }
}
static uint32_t remainder_of(const uint8_t *m, int n, uint32_t poly, int w, uint32_t init, int low_first) {
    /* long division of the bits: the message with `init` added to its first w bits and w zeros behind it */
    static uint8_t b[8 * 600 + 32]; int len = 8 * n + w; memset(b, 0, sizeof b);
    for (int i = 0; i < 8 * n; i++) b[i] = low_first ? m[i / 8] >> (i % 8) & 1 : m[i / 8] >> (7 - i % 8) & 1;
    for (int i = 0; i < w; i++) b[i] ^= init >> (w - 1 - i) & 1;
    for (int i = 0; i < 8 * n; i++) if (b[i]) for (int j = 0; j <= w; j++) b[i + j] ^= j == 0 ? 1 : poly >> (w - j) & 1;
    uint32_t r = 0; for (int i = len - w; i < len; i++) r = r << 1 | b[i];
    if (low_first) { uint32_t q = 0; for (int i = 0; i < w; i++) q |= (r >> i & 1) << (w - 1 - i); r = q; }
    return r;
}

/* ---- f32, in the arithmetic of the machine ---- */
static float from(uint32_t b) { float f; memcpy(&f, &b, 4); return f; }
static float one(float x) { return x > 1 ? 1 : x < -1 ? -1 : x; }
static float quarter(float x, int k) {
    float t = x * 0.636619747f; int n = (int)lround((double)t); float m = (float)n;
    float r = (x - m * 1.57078552f) - m * 1.08043341e-05f, s = r * r, v; int q = ((n + k) % 4 + 4) % 4;
    if (q & 1) v = 1.0f - (0.5f * s - (s * s) * ((2.44377297e-05f * s + -0.00138873619f) * s + 0.0416666456f));
    else v = r + (r * s) * ((-0.00019514632f * s + 0.00833215564f) * s + -0.166666552f);
    return q & 2 ? -v : v;
}
static float ratio(float z) {
    float b = 0; if (z > 0.414213568f) { z = (z - 1.0f) / (z + 1.0f); b = 0.785398185f; }
    float s = z * z; return b + (z + (z * s) * (((0.0805347711f * s + -0.138776079f) * s + 0.199777037f) * s + -0.333329499f));
}
static float at2(float y, float x) {
    float ax = fabsf(x), ay = fabsf(y), a; if (ax == 0 && ay == 0) return 0;
    a = ratio(ax < ay ? ax / ay : ay / ax);
    if (ax < ay) a = x < 0 ? 1.57079637f + a : 1.57079637f - a; else if (x < 0) a = 3.14159274f - a;
    return y < 0 ? -a : a;
}
typedef struct { float w, x, y, z; } Quat;
static void euler(Quat p, float *o) {
    float c = 1.0f - 2.0f * (p.y * p.y + p.z * p.z), s = 2.0f * (p.w * p.z + p.x * p.y);
    o[0] = at2(2.0f * (p.w * p.x + p.y * p.z), 1.0f - 2.0f * (p.x * p.x + p.y * p.y)); o[1] = at2(2.0f * (p.w * p.y - p.z * p.x), sqrtf(c * c + s * s)); o[2] = at2(s, c);
}
static Quat whole(float w, float x, float y, float z) { float k = 1.5f - 0.5f * (((w * w + x * x) + y * y) + z * z); Quat q = {one(w * k), one(x * k), one(y * k), one(z * k)}; return q; }
static Quat join(Quat a, Quat b) {
    return whole(a.w * b.w - ((a.x * b.x + a.y * b.y) + a.z * b.z), (a.w * b.x + b.w * a.x) + (a.y * b.z - a.z * b.y),
                 (a.w * b.y + b.w * a.y) + (a.z * b.x - a.x * b.z), (a.w * b.z + b.w * a.z) + (a.x * b.y - a.y * b.x));
}
static Quat turn(Quat q, const float *r, float half) {
    float x = r[0] * half, y = r[1] * half, z = r[2] * half;
    return whole(q.w - ((q.x * x + q.y * y) + q.z * z), q.x + (q.w * x + (q.y * z - q.z * y)), q.y + (q.w * y + (q.z * x - q.x * z)), q.z + (q.w * z + (q.x * y - q.y * x)));
}
static void rot(Quat q, const float *v, float *o) {
    float x = (q.y * v[2] - q.z * v[1]) * 2.0f, y = (q.z * v[0] - q.x * v[2]) * 2.0f, z = (q.x * v[1] - q.y * v[0]) * 2.0f;
    o[0] = (v[0] + x * q.w) + (q.y * z - q.z * y); o[1] = (v[1] + y * q.w) + (q.z * x - q.x * z); o[2] = (v[2] + z * q.w) + (q.x * y - q.y * x);
}
/* the matrix of a quaternion of any length, in double */
static void matrix(Quat q, double m[3][3]) {
    double w = q.w, x = q.x, y = q.y, z = q.z, n = w * w + x * x + y * y + z * z;
    double a[3][3] = {{w*w+x*x-y*y-z*z, 2*(x*y-w*z), 2*(x*z+w*y)}, {2*(x*y+w*z), w*w-x*x+y*y-z*z, 2*(y*z-w*x)}, {2*(x*z-w*y), 2*(y*z+w*x), w*w-x*x-y*y+z*z}};
    for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) m[i][j] = a[i][j] / n;
}
static double length(Quat q) { return sqrt((double)q.w * q.w + (double)q.x * q.x + (double)q.y * q.y + (double)q.z * q.z); }

/* ---- one line for each call of the reference ---- */
static int near_f(float a, float b) { return a == b; }
static void cases(void) {
    static char line[1 << 16]; static long count[128];
    while (fgets(line, sizeof line, stdin)) {
        char *p = line + 1; i64 v[700]; int n = 0; char *q;
        for (; n < 700; n++) { v[n] = strtoll(p, &q, 10); if (q == p) break; p = q; }
        int k = line[0]; count[k]++; seen++;
        float f[24]; for (int i = 0; i < n && i < 24; i++) f[i] = from((uint32_t)v[i]);
        if (k == 'P') {
            Cfg c; memcpy(&c, v, sizeof c); St s = {v[16], v[17], v[18]}; i64 u = pid(&c, &s, v[19], v[20], (int)v[21], v[22]);
            if (u != v[23] || s.i != v[24] || s.on != v[26] || (s.on && s.f != v[25])) TELL("pid: %lld:%lld:%lld, the reference %lld:%lld:%lld in %s", (long long)u, (long long)s.i, (long long)s.f, (long long)v[23], (long long)v[24], (long long)v[25], line);
        } else if (k == 'L') {
            St s = {0, v[4], v[5]}; i64 y = filter(v[0], v[1], v[2], v[3], &s, v[6]);
            if (y != v[7] || s.f != v[8]) TELL("lowpass: %lld:%lld in %s", (long long)y, (long long)s.f, line);
        } else if (k == 'R') {
            St s = {0, v[7], 1}; i64 y = ramp(v[0], v[1], v[2], v[3], v[4], v[5], v[6], &s, v[8]);
            if (y != v[9] || s.f != v[10]) TELL("rate_limit: %lld:%lld in %s", (long long)y, (long long)s.f, line);
        } else if (k == 'C') {
            i64 rest = v[0] * v[0] - v[1] * v[1], c = v[2];
            if (rest <= 0 ? c != 0 : c < 0 || c * c > rest || (c + 1) * (c + 1) <= rest) TELL("circle_rest %s", line);
        } else if (k == 'Q') { if (v[1] < 0 || v[1] * v[1] > v[0] || (v[1] + 1) * (v[1] + 1) <= v[0]) TELL("isqrt %s", line);
        } else if (k == 'K' || k == 'V') {
            i64 o[2]; int th = (int)v[4];
            if (k == 'K') turned(v[0], v[1], (big)v[2] << 24, (big)(v[2] + 2 * v[3]) * 9686330, (big)1 << 24, th, o); else turned(v[0], v[1], v[2], v[3], 1, (65536 - th) & 65535, o);
            if (o[0] != v[5] || o[1] != v[6]) TELL("%s: %lld,%lld in %s", k == 'K' ? "clarke_park" : "inv_park", (long long)o[0], (long long)o[1], line);
            long double pi = acosl(-1.0L), t = th * pi / 32768, a = v[2], b = k == 'K' ? (v[2] + 2 * v[3]) / sqrtl(3.0L) : v[3], x, y, tol = 0.51L + hypotl(a, b) * 4.3e-5L;
            if (k == 'K') { x = a * cosl(t) + b * sinl(t); y = b * cosl(t) - a * sinl(t); } else { x = a * cosl(t) - b * sinl(t); y = a * sinl(t) + b * cosl(t); }
            if ((x >= v[0] && x <= v[1] && fabsl(x - v[5]) > tol) || (y >= v[0] && y <= v[1] && fabsl(y - v[6]) > tol)) TELL("%s is %.3Lf, %.3Lf in truth: %s", k == 'K' ? "clarke_park" : "inv_park", x, y, line);
        } else if (k == 'S') {
            long double o[3]; sectors((long double)v[3] / v[0], (long double)v[4] / v[0], (long double)v[1] / v[2], o);
            for (int j = 0; j < 3; j++) { long double w = o[j] < 0 ? 0 : o[j] > 1 ? 1 : o[j]; if (fabsl(w * 10000 - v[5 + j]) > 0.501L) TELL("svm: phase %d is %.4Lf by sectors in %s", j, w * 10000, line); }
        } else if (k == 'I') {
            int m = (int)v[0]; i64 *xs = v + 1, *ys = xs + m, x = ys[m], some = ys[m + 1], y = ys[m + 2];
            int inside = x >= xs[0] && x <= xs[m - 1];
            if (some != inside) { TELL("interp: none is wrong in %s", line); continue; }
            if (!inside) continue;
            int j = m - 1; while (j > 1 && xs[j - 1] >= x) j--;          /* from the right */
            i64 w = xs[j] - xs[j - 1]; big up = (big)(x - xs[j - 1]) * (ys[j] - ys[j - 1]);
            if (!nearest(up, w, (big)y - ys[j - 1])) TELL("interp: %lld in %s", (long long)y, line);
        } else if (k == '8' || k == 'M') {
            uint8_t m[600]; int len = (int)v[2]; for (int i = 0; i < len; i++) m[i] = (uint8_t)v[3 + i];
            uint32_t r = k == '8' ? remainder_of(m, len, (uint32_t)v[0], 8, (uint32_t)v[1], 0) : remainder_of(m, len, 0x8005, 16, 0xFFFF, 1);
            if (r != (uint32_t)v[3 + len]) TELL("crc: 0x%X in %s", r, line);
        } else if (k == 'N') {                                           /* den lo hi len bytes.. ok n */
            int len = (int)v[3], i = 0, digits = 0, behind = -1, neg = 0, good = 1; big t = 0, ten = 1; i64 ok = v[4 + len], got = v[5 + len];
            i64 *c = v + 4;
            if (len && (c[0] == '-' || c[0] == '+')) { neg = c[0] == '-'; i = 1; }
            for (; i < len; i++) {
                if (c[i] == '.' && digits && behind < 0 && v[0] > 1) { behind = 0; continue; }
                if (c[i] < '0' || c[i] > '9') { good = 0; break; }
                digits++; if (behind >= 0) { behind++; ten *= 10; }
                t = t * 10 + (c[i] - '0'); if (t > 9999999999LL || behind > 10) { good = 0; break; }
            }
            if (!digits || behind == 0) good = 0;
            if (good) { i64 r = seek((neg ? -t : t) * v[0], ten); if (r < v[1] || r > v[2]) good = 0; else if (ok && r != got) TELL("number: %lld in %s", (long long)r, line); }
            if (good != ok) TELL("number: %s in %s", good ? "is one" : "is none", line);
        } else if (k == 'F') {                                           /* which, arguments and results as bits */
            float *a = f + 1, o[4]; int w = (int)v[0], m = 1, at = 1;
            Quat p = {a[0], a[1], a[2], a[3]}, q = {a[4], a[5], a[6], a[7]};
            if (w == 0 || w == 1) o[0] = quarter(a[0], w);
            else if (w == 2) { o[0] = at2(a[0], a[1]); at = 2; }
            else if (w == 3) o[0] = sqrtf(a[0]);
            else if (w == 4) { p = join(p, q); memcpy(o, &p, 16); m = 4; at = 8; }
            else if (w == 5) { p = turn(p, a + 4, a[7]); memcpy(o, &p, 16); m = 4; at = 8; }
            else if (w == 6) { rot(p, a + 4, o); m = 3; at = 7; }
            else if (w == 7) { euler(p, o); m = 3; at = 4; }
            else if (w == 8) { o[0] = sqrtf((a[0] * a[0] + a[1] * a[1]) + a[2] * a[2]); at = 3; }
            else if (w == 9) { o[0] = (a[0] * a[3] + a[1] * a[4]) + a[2] * a[5]; at = 6; }
            else { o[0] = a[1] * a[5] - a[2] * a[4]; o[1] = a[2] * a[3] - a[0] * a[5]; o[2] = a[0] * a[4] - a[1] * a[3]; m = 3; at = 6; }
            for (int j = 0; j < m; j++) if (!near_f(o[j], a[at + j])) { TELL("f32 function %d: %.9g, the reference %.9g in %s", w, o[j], a[at + j], line); break; }
        } else TELL("what is %s", line);
    }
    printf("cases:");
    for (int k = 0; k < 128; k++) if (count[k]) printf(" %c %ld", k, count[k]);
    printf("; %ld calls, %ld wrong\n", seen, bad);
}

/* ---- the promises of the page, with the functions above ---- */
static uint64_t seed;
static uint64_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed; }
static i64 in(i64 lo, i64 hi) { return lo + (i64)(rnd() % (uint64_t)(hi - lo + 1)); }
static double unif(void) { return (double)(rnd() >> 11) / 9007199254740992.0; }
static void promises(long rounds) {
    long pids = 0, filters = 0, ramps = 0, quats = 0; double worst_len = 0, worst_turn = 0, worst_rot = 0;
    for (long n = 0; n < rounds; n++) {
        /* a controller with small types, so that a run of 60 calls sees every corner */
        int small = n % 2; i64 half = small ? 8 : 32768;
        Cfg c = {1, 1, in(1, 50), in(1, 1000), in(0, 300), 100, in(0, 3000), 10, n % 3 ? 0 : in(1, 200), 1000, in(0, 20), 100, 0, 1, 0, 1};
        c.lon = in(-half, half - 2); c.hin = in(c.lon + 1, half - 1);
        St s = {0, 0, 0}; i64 lo = c.lon * FINE, hi = c.hin * FINE;
        i64 one_step = seek((big)c.kin * c.tsn * FINE, (big)c.kid * c.tsd); if (c.kin && !one_step) c.kin = 0;
        for (int t = 0; t < 60; t++) {
            i64 r = in(-half, half - 1), y = in(-half, half - 1), room = in(-1, half - 1); int has = lo <= 0 && hi >= 0 && t % 4 == 3;
            i64 L = lo, H = hi; if (has) { i64 m = room > 0 ? room * FINE : 0; if (H > m) H = m; if (L < -m) L = -m; }
            i64 was = clip(s.i, L, H); int first = !s.on;
            i64 u = pid(&c, &s, r, y, has, room); pids++;
            if (u * FINE < L || u * FINE > H) TELL("pid: the output %lld leaves %lld..%lld", (long long)u, (long long)L, (long long)H);
            if (s.i < L || s.i > H) TELL("pid: the integral leaves the limits");
            i64 p = seek((big)c.kpn * (r - y) * FINE, c.kpd);
            if (!c.kdn) {
                if (p + was > H && s.i > was) TELL("pid: the integral grows while the output is held at its upper limit");
                if (p + was < L && s.i < was) TELL("pid: the integral falls while the output is held at its lower limit");
                if (r < y && p <= -FINE && u * FINE > H - FINE && u * FINE > L) TELL("pid: the error is below zero and the output stays at the upper limit");
                if (r > y && p >= FINE && u * FINE < L + FINE && u * FINE < H) TELL("pid: the error is above zero and the output stays at the lower limit");
                if (c.kin && r > y && p + was <= H && s.i <= was && was < H) TELL("pid: an error above zero does not move the integral");
            } else if (first) { i64 want = seek(clip(p + was, L, H), FINE); if (u != want) TELL("pid: the first call has a D part"); }
        }
        /* a low-pass reaches its goal, never passes it, and is within (1 - k)^n of it */
        St f = {0, 0, 0}; i64 tsn = in(1, 20), taun = in(0, 2000), x0 = in(-half, half - 1), x = in(-half, half - 1); double k = (double)tsn / (double)(tsn + taun);
        filter(tsn, 1000, taun, 1000, &f, x0); i64 before = f.f, goal = x * FINE; double gap = fabs((double)(goal - f.f));
        long need = k >= 1 ? 1 : (long)ceil(log(2.0 * fmax(gap, 1) / FINE) / -log1p(-k)); if (need < 1) need = 1;
        for (long t = 1; t <= need + 1; t++) {
            i64 y = filter(tsn, 1000, taun, 1000, &f, x);
            if ((goal >= before) != (f.f >= before) && f.f != before) TELL("lowpass: it goes the wrong way");
            if ((goal > before && f.f > goal) || (goal < before && f.f < goal)) TELL("lowpass: it passes its goal");
            gap *= 1 - k; if (fabs((double)(goal - f.f)) > gap + 1e-3) TELL("lowpass: after %ld calls it is too far away", t);
            if (t > need && y != x) TELL("lowpass: after %ld calls it is not at its goal", t);
            before = f.f; filters++;
        }
        /* a ramp is never faster than asked and arrives */
        St g = {0, 0, 0}; i64 un = in(1, 4000), dn = in(1, 4000), den = small ? 100000 : 100, last = 0; big top = (big)un * FINE, bot = (big)dn * FINE;
        if (top >= den && bot >= den) for (int t = 0; t < 50; t++) {
            i64 b = g.f, y = ramp(1, 1, 1, un, den, dn, den, &g, x = t % 17 ? x : in(-half, half - 1)); ramps++;
            if ((big)(g.f - b) * den > top || (big)(b - g.f) * den > bot) TELL("rate_limit: faster than asked");
            if ((y - last - 1) * den > un || (last - y - 1) * den > dn) TELL("rate_limit: the output jumps by %lld", (long long)(y - last));
            if (g.f == b && b != x * FINE) TELL("rate_limit: it stands still before its goal");
            if ((x * FINE > b && g.f > x * FINE) || (x * FINE < b && g.f < x * FINE)) TELL("rate_limit: it passes its goal");
            last = y;
        }
        /* the circle: with d first and q inside the rest, the voltage never leaves it, and three duties fit when the circle does */
        i64 r = in(0, 20000), d = in(-r, r), rest = r * r - d * d, q = (i64)sqrtl((long double)rest); while (q * q > rest) q--; while ((q + 1) * (q + 1) <= rest) q++;
        if (d * d + q * q > r * r) TELL("circle: outside");
        long double o[3]; sectors(d, q, r * sqrtl(3.0L) + 1e-9L, o); for (int j = 0; j < 3; j++) if (o[j] < -1e-9L || o[j] > 1 + 1e-9L) TELL("svm: a duty of %Lf inside the circle", o[j]);
    }
    /* a quaternion that turns for a long time: its length, and what one call may be wrong */
    Quat q = {1, 0, 0, 0}; long steps = rounds * 40; float rate[3] = {0, 0, 0}; const float half = 0.0005f;
    for (long t = 0; t < steps; t++) {
        if (t % 100 == 0) for (int j = 0; j < 3; j++) rate[j] = (float)((2 * unif() - 1) * 28);
        Quat b = q; q = turn(q, rate, half); quats++;
        double off = fabs(length(q) - 1); if (off > worst_len) worst_len = off;
        double h[3] = {(double)rate[0] * half, (double)rate[1] * half, (double)rate[2] * half}, a = sqrt(h[0]*h[0] + h[1]*h[1] + h[2]*h[2]), s = a > 0 ? sin(a) / a : 1, cw = cos(a), e[4];
        double bw = b.w, bx = b.x, by = b.y, bz = b.z, l = length(b);
        e[0] = (bw*cw - s*(bx*h[0] + by*h[1] + bz*h[2])) / l; e[1] = (bx*cw + s*(bw*h[0] + by*h[2] - bz*h[1])) / l; e[2] = (by*cw + s*(bw*h[1] + bz*h[0] - bx*h[2])) / l; e[3] = (bz*cw + s*(bw*h[2] + bx*h[1] - by*h[0])) / l;
        double lq = length(q), dot = fabs((q.w*e[0] + q.x*e[1] + q.y*e[2] + q.z*e[3]) / lq), dx = 2 * sqrt(fmax(0, (1 - dot) * (1 + dot)));
        if (dx - 2 * a * a * a / 3 > worst_turn) worst_turn = dx - 2 * a * a * a / 3;
        if (t % 7 == 0) { float v[3] = {(float)(unif() * 200 - 100), (float)(unif() * 200 - 100), (float)(unif() * 200 - 100)}, w[3]; double m[3][3]; matrix(q, m); rot(q, v, w);
            double len = sqrt((double)v[0]*v[0] + (double)v[1]*v[1] + (double)v[2]*v[2]); for (int i = 0; i < 3; i++) { double tr = m[i][0]*v[0] + m[i][1]*v[1] + m[i][2]*v[2], er = fabs(tr - w[i]) / len; if (er > worst_rot) worst_rot = er; } }
    }
    double worst_join = 0, worst_angle = 0, worst_pitch = 0;
    for (long t = 0; t < steps / 8; t++) {
        double u[8], l1 = 0, l2 = 0; for (int i = 0; i < 8; i++) u[i] = 2 * unif() - 1;
        if (t % 2) {                                                     /* straight up or down, almost */
            double ro = u[0] * M_PI_2, pi = copysign(M_PI_4 - pow(10, -7 * unif()) / 2, u[1]), ya = u[2] * M_PI_2, a = cos(ro), b = sin(ro), c = cos(pi), d = sin(pi), e = cos(ya), f = sin(ya);
            u[0] = a*c*e + b*d*f; u[1] = b*c*e - a*d*f; u[2] = a*d*e + b*c*f; u[3] = a*c*f - b*d*e;
        }
        for (int i = 0; i < 4; i++) { l1 += u[i] * u[i]; l2 += u[i + 4] * u[i + 4]; }
        if (l1 < 0.01 || l2 < 0.01) continue;
        l1 = sqrt(l1); l2 = sqrt(l2); Quat a = {(float)(u[0]/l1), (float)(u[1]/l1), (float)(u[2]/l1), (float)(u[3]/l1)}, b = {(float)(u[4]/l2), (float)(u[5]/l2), (float)(u[6]/l2), (float)(u[7]/l2)}, c = join(a, b);
        double ma[3][3], mb[3][3], mc[3][3]; matrix(a, ma); matrix(b, mb); matrix(c, mc); if (fabs(length(c) - 1) > worst_len) worst_len = fabs(length(c) - 1);
        for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) { double w = 0; for (int k = 0; k < 3; k++) w += ma[i][k] * mb[k][j]; if (fabs(w - mc[i][j]) > worst_join) worst_join = fabs(w - mc[i][j]); }
        float o[3]; euler(a, o); worst_pitch = fmax(worst_pitch, fabs(o[1] - atan2(-ma[2][0], hypot(ma[0][0], ma[1][0]))));
        double cr = cos(o[0]), sr = sin(o[0]), cp = cos(o[1]), sp = sin(o[1]), cy = cos(o[2]), sy = sin(o[2]);
        double r[3][3] = {{cy*cp, cy*sp*sr - sy*cr, cy*sp*cr + sy*sr}, {sy*cp, sy*sp*sr + cy*cr, sy*sp*cr - cy*sr}, {-sp, cp*sr, cp*cr}};
        if (cp > 0.02) for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++) { double w = fabs(r[i][j] - ma[i][j]) * cp; if (w > worst_angle) worst_angle = w; }
    }
    if (worst_join > 1e-6) TELL("join: wrong by %.3g", worst_join);
    if (worst_angle > 1e-6 || worst_pitch > 5e-7) TELL("angles: wrong by %.3g, the pitch by %.3g", worst_angle, worst_pitch);
    if (worst_len > 3e-7) TELL("quaternion: length off by %.3g", worst_len);
    if (worst_turn > 5e-7) TELL("quaternion: one turn wrong by %.3g rad", worst_turn);
    if (worst_rot > 8e-7) TELL("rotate: wrong by %.3g of the length", worst_rot);
    printf("promises: pid %ld, lowpass %ld, rate_limit %ld, turn %ld calls; quaternion: length within %.2g of 1, a turn within %.2g rad beside a^3/12, rotate within %.2g, join within %.2g, angles within %.2g, pitch %.2g; %ld broken\n",
           pids, filters, ramps, quats, worst_len, worst_turn, worst_rot, worst_join, worst_angle, worst_pitch, bad);
}

static void floats(uint32_t stride, uint32_t first) {
    double es = 0, ec = 0, er = 0, e; float top = 0; long n = 0;
    for (uint32_t b = first; b <= 0x42C80000u; b += stride) { float x = from(b), s = quarter(x, 0), c = quarter(x, 1); n++;
        e = fabs(s - sin((double)x)); es = fmax(es, e); e = fabs(c - cos((double)x)); ec = fmax(ec, e); top = fmaxf(top, fmaxf(fabsf(s), fabsf(c)));
        if (b % 4096 == 0 && (quarter(-x, 0) != -s || quarter(-x, 1) != c)) TELL("sin and cos of -%.9g", x); }
    printf("floats: sin, cos on %ld values from 0 to 100: %.3g, %.3g, never above %.9g\n", n, es, ec, top); n = 0;
    for (uint32_t b = first; b <= 0x3F800000u; b += stride) { float z = from(b); double t = atan((double)z); n++;
        /* the four ways on from the ratio, each as at2 goes on */
        float a = ratio(z);
        er = fmax(er, fabs(a - t)); er = fmax(er, fabs((double)(1.57079637f - a) - (M_PI_2 - t)));
        er = fmax(er, fabs((double)(1.57079637f + a) - (M_PI_2 + t))); er = fmax(er, fabs((double)(3.14159274f - a) - (M_PI - t))); }
    printf("floats: atan2 on %ld ratios in four octants: %.3g\n", n, er);
    double e2 = 0; for (long i = 0; i < 20000000 / (stride > 1000 ? 10 : 1); i++) { float y = from((uint32_t)rnd()), x = from((uint32_t)rnd()); if (!isfinite(x) || !isfinite(y)) continue; if (i % 2) { x = (float)(unif() * 2 - 1); y = (float)(unif() * 2 - 1); }
        e2 = fmax(e2, fabs(at2(y, x) - atan2((double)y, (double)x))); }
    printf("floats: atan2 on random pairs: %.3g; %ld wrong\n", e2, bad);
    if (es > 8e-8 || ec > 8e-8 || top > 1 || er > 3e-7 || e2 > 3e-7) { bad++; printf("floats: an error is above the bound of the page\n"); }
}

int main(int n, char **v) {
    seed = 88172645463325252ull;
    for (int i = 2; i < n; i++) seed += strtoull(v[i], 0, 10) * 2654435761u * (uint64_t)i;
    if (n > 1 && !strcmp(v[1], "cases")) cases();
    else if (n > 3 && !strcmp(v[1], "promises")) promises(atol(v[3]));
    else if (n > 3 && !strcmp(v[1], "floats")) floats((uint32_t)atol(v[2]), (uint32_t)atol(v[3]));
    else { puts("cases | promises <seed> <rounds> | floats <stride> <first>"); return 2; }
    return bad > 0;
}
