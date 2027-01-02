/* The second program for page 9a of quartzite 1.0. It works in whole numbers and tries every corner: each end of every range with each other one. The
   converter that runs, and the one that a timer starts, are registers that are written clock by clock.
   usage: gcc -O2 -o readings_attack readings_attack.c -lm
          readings_attack < questions of readings.py       the same questions, one line of answer for each
          readings_attack circuits <seed> <n>              n circuits out of parts inside their limits: does each reading hold the true value? */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef __int128 big;
static char word[2][60][64]; static int words[2];
#define E6 1000000

static const char *given(const char *key) { for (int k = 1; k + 1 < words[0]; k++) if (!strcmp(word[0][k], key)) return word[0][k + 1]; return "0"; }
static long micro(const char *t) { return lround(atof(t) * E6); }            /* millionths */
static void range(const char *t, long *out) { const char *d = strstr(t, ".."); out[0] = micro(t); out[1] = d ? micro(d + 2) : out[0]; }

/* a / b in millionths, rounded down, up or to nearest */
static long down(big a, big b) { big q = a / b; return (long)(q - (a % b != 0 && a < 0)); }
static void six(long n) {
    char t[40]; long m = n < 0 ? -n : n;
    sprintf(t, "%s%ld.%06ld", n < 0 ? "-" : "", m / E6, m % E6);
    for (char *e = t + strlen(t) - 1; *e == '0'; e--) *e = 0;
    if (t[strlen(t) - 1] == '.') t[strlen(t) - 1] = 0;
    printf("%s", t);
}
static void show(big lo, big hi, big b) { six(down(lo, b)); printf(" to "); six(-down(-hi, b)); printf(", nominal "); six(down(lo + hi + b, 2 * b)); printf("\n"); }

static void chain(long count) {
    long N = 1L << atoi(given("bits")), v[2], k[2], s[2], off = micro(given("off")), zero = micro(given("zero")), offset = micro(given("offset"));
    const char *beyond = given("beyond"); int below = !strcmp(beyond, "below") || !strcmp(beyond, "both"), above = !strcmp(beyond, "above") || !strcmp(beyond, "both");
    range(given("vref"), v); range(given("scale"), k); range(given("share"), s);
    /* shares in units of 1 / (2 N 10^6) */
    big low = (big)(2 * count - 1) * E6, high = (big)(2 * count + 2) * E6, b = (big)2 * N * E6 * E6;           /* value in millionths = x * v * k / b */
    if (below && low - 2 * off <= (big)2 * N * s[0]) { printf("none\n"); return; }
    if (above && high + 2 * off >= (big)2 * N * s[1]) { printf("none\n"); return; }
    big lo = 0, hi = 0, least = 0, most = 0;
    for (int c = 0; c < 8; c++) {
        big f = (big)v[c & 1] * k[c >> 1 & 1], z = (big)2 * N * zero;
        big x = ((c & 4 ? high : low) - z) * f, y = ((big)2 * N * s[c >> 2] - z) * f;
        if (!c || x < lo) lo = x;
        if (!c || x > hi) hi = x;
        if (!c || y < least) least = y;
        if (!c || y > most) most = y;
    }
    lo -= (big)offset * b; hi += (big)offset * b;
    if (!below && lo < least) lo = least;
    if (!above && hi > most) hi = most;
    if (lo > hi) printf("none\n"); else show(lo, hi, b);
}

static void wiper(long count) {
    long N = 1L << atoi(given("bits")), off = micro(given("off")); big lo = (big)(2 * count - 1) * E6 - 2 * off, hi = (big)(2 * count + 2) * E6 + 2 * off;
    if (lo < 0) lo = 0;
    if (hi > (big)2 * N * E6) hi = (big)2 * N * E6;
    show(lo * 1, hi * 1, (big)2 * N);
}

static void ntc(long count) {
    long N = 1L << atoi(word[0][3]), off = micro(word[0][5]), r[2]; int ground = !strcmp(word[0][1], "low"); range(word[0][7], r);
    int first = 9; big push = 0, volt = 1; if (!strcmp(word[0][8], "leak")) { long v[2]; push = micro(word[0][9]); range(word[0][11], v); volt = v[0]; first = 13; }
    long warmer = -1000 * (long)E6, colder = -warmer; int w = 0, c = 0;
    for (int k = first; k < words[0]; k++) {
        long x[2], t = micro(word[0][k]); range(strchr(word[0][k], '/') + 1, x);
        int all_more = 1, all_less = 1;                                      /* of this temperature every pair of resistors gives a larger share, or a smaller one */
        for (int q = 0; q < 4; q++) {
            big up = ground ? x[q & 1] : r[q >> 1], sum = (big)x[q & 1] + r[q >> 1], d = push ? push * x[q & 1] * r[q >> 1] / volt / ((big)1000000 * 1000000) + 1 : 0;                            /* share = up / sum */
            if ((up - d) * 2 * N * E6 <= ((big)(2 * count + 2) * E6 + 2 * off) * sum) all_more = 0;
            if ((up + d) * 2 * N * E6 >= ((big)(2 * count - 1) * E6 - 2 * off) * sum) all_less = 0;
        }
        if (ground ? all_more : all_less) { w = 1; if (t > warmer) warmer = t; }
        if (ground ? all_less : all_more) { c = 1; if (t < colder) colder = t; }
    }
    if (w && c) show(warmer, colder, 1); else printf("none\n");
}

static void trigger(void) {
    long mega = atol(given("clock")), off = lround(atof(given("off")) * 1e4), period = atol(given("period")), convert = atol(given("convert")), n = atol(given("channels"));
    if (period <= n * convert) { printf("refused: the results need %ld clocks and the events come every %ld\n", n * convert, period); return; }
    if (!strcmp(word[1][0], "read")) {
        long event[40] = {0}, until = n * convert + atol(word[1][1]);
        for (long t = 1, now = 0, c = 0, left = convert; t <= until; t++) {
            if (c < n && --left == 0) { event[c++] = now; left = convert; }
            if (t % period == 0) { now++; c = 0; left = convert; }
        }
        for (long c = 0; c < n; c++) printf("%s%ld", c ? " " : "", event[c]);
        printf("\n"); return;
    }
    long first = 0;                                                          /* how many clocks behind the last result the first of the next event is written, less one conversion */
    for (long t = n * convert; t % period; t++) first++;
    double room = first / (mega * (1 + off / 1e6));
    if (words[1] == 1) { printf("%.6gus\n", room); return; }
    /* a time of a clocks at the fast end: a / (mega (1 + off)) us, in whole numbers */
    if ((big)micro(word[1][1]) * mega * (E6 + off) <= (big)first * E6 * E6) printf("fits\n"); else printf("refused: %.6gus\n", room);
}

static void continuous(void) {
    long turn = atol(word[0][2]), a = words[0] > 4 ? atol(word[0][4]) : -1, b = words[0] > 4 ? atol(word[0][5]) : -1, left = turn, result = 0; int fresh = 0, next = 1;
    long waits = -1;
    for (long t = 0; next < words[1]; t++) {
        if (t > 0 && !(a >= 0 && t > a && t <= b) && --left == 0) { result++; fresh = 1; left = turn; }
        if (a >= 0 && t == b) { fresh = 0; left = turn; }
        for (;;) {
            if (next >= words[1]) break;
            if (waits < 0 && atol(word[1][next]) <= t) waits = turn;
            if (waits < 0) break;
            if (fresh) { printf("%s%ld@%ld", next > 1 ? " " : "", result, t); fresh = 0; }
            else if (waits == 0) printf("%stimeout@%ld", next > 1 ? " " : "", t);
            else { waits--; break; }
            next++; waits = -1;
        }
    }
    printf("\n");
}

/* the clock looks at each release that is open; what the next event writes over is marked */
static void release(void) {
    int plain = !strcmp(word[0][1], "plain"), errors = 0, allowed = atoi(given("count")); long limit = atol(given("deadline")), period = atol(given("period"));
    for (int k = 1; k < words[1]; k++) {
        long n = atol(word[1][k]), next = limit; int here = 0, old = 0;
        if (k > 1) printf(" ");
        for (long t = 1; t <= n; t++) if (t == next + 1) {                   /* still open behind it */
            here++; errors++; next += period;
            if (!plain || !allowed || errors >= allowed) { printf("panic@%ld\n", next - period); return; }
            old = !plain;
        }
        if (!here) errors = 0;
        if (old) printf("mixed"); else if (!here) printf("ok"); else if (here == 1) printf("error"); else printf("%d errors", here);
    }
    printf("\n");
}

/* ---- circuits ------------------------------------------------------------------------------------------------------------------------------------------ */
static unsigned long long s_ = 88172645463325252ull;
static double u(double a, double b) { s_ ^= s_ << 13; s_ ^= s_ >> 7; s_ ^= s_ << 17; return a + (b - a) * ((s_ >> 11) * (1.0 / 9007199254740992.0)); }
static double either(double a, double b) { return u(0, 1) < .3 ? a : u(0, 1) < .4 ? b : u(a, b); }

/* offset, slope and a curve, together never more than `error` counts, the steps at halves or at whole counts; the sample adds up to `sample` counts */
static int converter(double share, double error, double sample) {
    double x = share < 0 ? 0 : share > 1 ? 1 : share, a = u(0, 1), b = u(0, 1), c = u(0, 1), t = (a + b + c) / error, half = u(0, 1) < .5 ? .5 : 0;
    double d = (u(0, 1) < .5 ? -a : a) / t + (u(0, 1) < .5 ? -b : b) / t * x + (u(0, 1) < .5 ? -c : c) / t * sin(6.283185307 * floor(u(1, 9)) * x);
    long n = (long)floor(x * 4096 + d + u(-sample, sample) + half);
    return n < 0 ? 0 : n > 4095 ? 4095 : (int)n;
}

static void circuits(long n) {
    const double V0 = 3.3 * .98, V1 = 3.3 * 1.02, error = 7, sample = .25, off = error + sample;
    long wrong = 0, none = 0, over = 0, overs = 0; double widest = 0;
    for (long i = 0; i < n; i++) {                                           /* a divider of two times 10 kohm, up to 8 V: more than the pin can show */
        double a = 1e4 * either(.99, 1.01), b = 1e4 * either(.99, 1.01), vr = either(V0, V1), leak = u(-5e-8, 5e-8), v = u(0, 1) < .3 ? u(0, .5) : u(0, 8);
        int k = converter((v / a + leak) / (1 / a + 1 / b) / vr, error, sample);
        if (k + 1 + off >= 4096) { none++; continue; }
        double lo = (k - .5) / 4096, hi = (k + 1.) / 4096, up = 1 + 1.01 / .99, dn = 1 + .99 / 1.01, o = 10.1e3 * 5e-8 + off * V1 / 4096 * up;
        lo = fmax(0, lo * (lo < 0 ? V1 * up : V0 * dn) - o); hi = hi * V1 * up + o;
        if (v < lo - 1e-12 || v > hi + 1e-12) wrong++;
    }
    printf("%ld dividers: %ld readings are none, %ld do not hold the true value\n", n, none, wrong);
    wrong = none = 0;
    for (long i = 0; i < n; i++) {                                           /* 1 mohm, gain 20, both directions; the amplifier stops up to 150 mV before its supplies, its sheet says 150 mV */
        double r = 1e-3 * either(.99, 1.01), g = 20 * either(.995, 1.005), vr = either(V0, V1), vo = u(-5e-5, 5e-5), cur = u(-200, 200), stop = either(0, .15);
        double out = vr / 2 + (cur * r + vo) * g, first = .15 / V0, last = 1 - .15 / V0; int clipped = out < stop || out > vr - stop;
        out = out < stop ? stop : out > vr - stop ? vr - stop : out;
        int k = converter(out / vr, error, sample); overs += clipped;
        if ((k - .5 - off) / 4096 <= first || (k + 1 + off) / 4096 >= last) { none++; continue; }
        over += clipped;
        double lo = (k - .5) / 4096 - .5, hi = (k + 1.) / 4096 - .5, f0 = V0 / (1.01e-3 * 20.1), f1 = V1 / (.99e-3 * 19.9), o = 5e-5 / .99e-3 + off / 4096 * f1;
        lo = lo * (lo < 0 ? f1 : f0) - o; hi = hi * (hi < 0 ? f0 : f1) + o;
        if (cur < lo || cur > hi) wrong++;
        if (hi - lo > widest) widest = hi - lo;
    }
    printf("%ld shunts, %ld of them overdriven: %ld readings are none, %ld of the overdriven ones are a value, %ld do not hold the true value; the widest has %.1f A\n", n, overs, none, over, wrong, widest);
}

int main(int argc, char **argv) {
    if (argc == 4) { s_ += strtoull(argv[2], 0, 10) * 2654435761u; circuits(atol(argv[3])); return 0; }
    char line[4000]; int at = 0;
    while (fgets(line, sizeof line, stdin)) {
        words[at] = 0;
        for (char *p = strtok(line, " \n"); p; p = strtok(0, " \n")) strncpy(word[at][words[at]++], p, 63);
        if (!words[at]) continue;
        if (!at) { at = 1; continue; }
        at = 0;
        const char *kind = word[0][0]; long count = atol(words[1] > 1 ? word[1][1] : "0");
        if (!strcmp(kind, "chain")) chain(count); else if (!strcmp(kind, "wiper")) wiper(count); else if (!strcmp(kind, "ntc")) ntc(count);
        else if (!strcmp(kind, "release")) release(); else if (!strcmp(kind, "trigger")) trigger(); else continuous();
    }
    return 0;
}
