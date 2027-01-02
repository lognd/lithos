/* The second program for the rates and times of pages 9, 9a and 9b of quartzite 1.0. It computes nothing in advance: it tries every setting of the block,
   one after the other, in whole numbers, and keeps the best.
   usage: gcc -O2 -o rates_attack rates_attack.c
          rates_attack < questions of rates.py         the same questions, one line of answer for each */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef __int128 big;
enum { M = 1000000 };                                                        /* shares are counted in millionths */

static char word[80][40];
static long top[70000], bottom[70000], numbers;                              /* a list of numbers as fractions */
static long clock_;                                                          /* hertz */
static big slow, fast_;                                                      /* the clock at its ends, a million times */

static double size_of(const char *u) {
    static const struct { const char *name; double size; } units[] = {{"Hz", 1}, {"kHz", 1e3}, {"MHz", 1e6}, {"s", 1e12}, {"ms", 1e9}, {"us", 1e6}, {"ns", 1e3}, {"%", M / 100}};
    for (unsigned k = 0; k < sizeof units / sizeof *units; k++) if (!strcmp(u, units[k].name)) return units[k].size;
    exit(3);
}
static long whole(const char *t) { char *unit; double x = strtod(t, &unit); return (long)(x * (*unit ? size_of(unit) : 1) + 0.5); }        /* hertz, picoseconds, millionths */

static void list(int from, int to) {
    numbers = 0;
    for (int k = from; k < to; k++) {
        long a, b, step = 1;
        if (strstr(word[k], "..")) {
            if (sscanf(word[k], "%ld..%ld/%ld", &a, &b, &step) < 2) exit(3);
            for (; a <= b; a += step) { top[numbers] = a; bottom[numbers++] = 1; }
        } else if (sscanf(word[k], "%ld/%ld", &a, &b) == 2) { top[numbers] = a; bottom[numbers++] = b; }
        else { top[numbers] = (long)(strtod(word[k], 0) * 2 + 0.5); bottom[numbers++] = 2; }
    }
}

/* a question about an interval: its ends and twice its middle, all times a million */
static big low, high, twice;
static void around(int at, int n, long free_) {
    char *dots = strstr(word[at], "..");
    if (dots) {
        *dots = 0;
        low = (big)whole(word[at]) * M; high = (big)whole(dots + 2) * M; twice = low + high;
    } else {
        long x = whole(word[at]), o = n > at + 2 ? whole(word[at + 2]) : free_;
        low = (big)x * (M - o); high = (big)x * (M + o); twice = (big)x * 2 * M;
    }
}
static big size(big x) { return x < 0 ? -x : x; }

/* a / b with six digits, divided once */
static void say(big a, big b, const char *unit) { printf("%.6g%s", (double)((long double)a / (long double)b), unit); }
static void hertz(big a, big b) { a >= b * 1000000 ? say(a, b * 1000000, "MHz") : a >= b * 1000 ? say(a, b * 1000, "kHz") : say(a, b, "Hz"); }
static void seconds(big a, big b) { a >= b ? say(a, b, "s") : a * 1000 >= b ? say(a * 1000, b, "ms") : a * 1000000 >= b ? say(a * 1000000, b, "us") : say(a * 1000000000, b, "ns"); }

static void rate(long least, long most, int duties) {
    int found = -1; long count = 0; big gap_top = 0, gap_bottom = 1;
    for (int k = 0; duties && k < numbers; k++) {                            /* the best of all counts, also of one that the counter does not reach */
        long n = 0; big a = 0, b = 1;
        for (long m = 1; m <= most + 1; m++) { big p = (big)top[k] * m, x = size(2 * M * (big)clock_ * bottom[k] - twice * p); if (!n || x * b <= a * p) { n = m; a = x; b = p; } }
        big p = (big)top[k] * n;
        if (n < least || n > most || slow * bottom[k] < low * p || fast_ * bottom[k] > high * p) continue;
        if (found < 0 || (big)top[k] * bottom[found] < (big)top[found] * bottom[k]) { found = k; count = n; }
    }
    if (found >= 0) goto answer;
    for (int strict = 1; strict >= 0 && found < 0; strict--) {
        for (int k = 0; k < numbers; k++) for (long n = least; n <= most; n++) {
            big period = (big)top[k] * n, fast = (big)clock_ * bottom[k];                                       /* the rate is fast / period */
            if (strict && (slow * bottom[k] < low * period || fast_ * bottom[k] > high * period)) continue;
            big a = size(2 * M * fast - twice * period), b = period;
            int better = found < 0 || a * gap_bottom < gap_top * b;
            if (duties && strict && found >= 0 && found != k) {                                                /* the steps go first */
                if ((big)top[k] * bottom[found] < (big)top[found] * bottom[k]) { found = k; count = n; gap_top = a; gap_bottom = b; }
                continue;
            }
            if (!better && a * gap_bottom == gap_top * b) {
                big same = (big)top[k] * bottom[found] - (big)top[found] * bottom[k];
                better = same < 0 || (same == 0 && n > count);
            }
            if (better) { found = k; count = n; gap_top = a; gap_bottom = b; }
        }
        if (strict && found < 0) {
            if (low * fast_ > high * slow) {
                big a = (big)clock_ * M - slow, b = fast_ - (big)clock_ * M;
                printf("refused: the clock alone is off by up to %.2f%%\n", (double)(a > b ? a : b) / (double)clock_ / 1e4);
                return;
            }
            printf("refused: the nearest is ");
        }
    }
answer:
    printf("divide %ld", top[found] / (bottom[found] == 2 && top[found] % 2 == 0 ? 2 : 1));
    if (bottom[found] > 2) printf("/%ld", bottom[found]);
    printf(", count %ld: ", count);
    big period = (big)top[found] * count * M;
    hertz(slow * bottom[found], period);
    if (slow != fast_) { printf(" to "); hertz(fast_ * bottom[found], period); }
    printf("\n");
}

static void length(int at_least) {
    int found = -1;
    if (at_least) { low = (big)whole(word[2]) * M; high = -1; }
    for (int strict = 1; strict >= 0 && found < 0; strict--) {
        for (int k = 0; k < numbers; k++) {
            big c = (big)top[k] * 1000000 * M * M, f = (big)clock_ * bottom[k];                                 /* picoseconds, times a million, at the exact clock */
            if (strict && (c * M < low * fast_ * bottom[k] || (high >= 0 && c * M > high * slow * bottom[k]))) continue;
            int better = found < 0;
            if (!better) {
                big longer = (big)top[k] * bottom[found] - (big)top[found] * bottom[k];
                if (at_least) better = strict ? longer < 0 : longer > 0;
                else {
                    big g = size(2 * c - twice * f), h = size(2 * (big)top[found] * 1000000 * M * M - twice * clock_ * bottom[found]);
                    g *= bottom[found]; h *= bottom[k];                                                         /* clock_ is in both */
                    better = g < h || (g == h && longer > 0);
                }
            }
            if (better) found = k;
        }
        if (strict && found < 0) printf("refused: the %s is ", at_least ? "longest" : "nearest");
    }
    double c = (double)top[found] / bottom[found];
    if (c == (long)c) printf("%ld clocks: ", (long)c); else printf("%.1f clocks: ", c);
    seconds((big)top[found] * M, (big)bottom[found] * fast_);
    if (slow != fast_) { printf(" to "); seconds((big)top[found] * M, (big)bottom[found] * slow); }
    printf("\n");
}

static void can(long a1, long b1, long a2, long b2, long jump, long want) {
    char *dots = strstr(word[3], "..");
    *dots = 0;
    long from = whole(word[3]), to = whole(dots + 2), best_d = 0, best_n = 0, best_p = 0;
    big bt = 0, bb = 1, at = 0, ab = 1, ot = 0, ob = 1;                                                         /* best key, allowed, own, as fractions */
    for (int k = 0; k < numbers; k++) for (long s1 = a1; s1 <= b1; s1++) for (long p2 = a2; p2 <= b2; p2++) {
        long d = top[k] / bottom[k], n = 1 + s1 + p2, p1 = s1 - 1, j = p2 < jump ? p2 : jump, p = p1 < p2 ? p1 : p2;
        big all = (big)want * d * n;                                                                            /* the clock that it would need */
        if ((big)clock_ * M > all * (M + 20000) || (big)clock_ * M < all * (M - 20000)) continue;
        if ((big)(1 + s1) * M < (big)from * n || (big)(1 + s1) * M > (big)to * n) continue;
        big xt = p, xb = 2 * (13 * n - p2);
        if ((big)j * xb < xt * 20 * n) { xt = j; xb = 20 * n; }
        big up = size(fast_ - all * M), down = size(slow - all * M), own = up > down ? up : down;
        big t = own * xb - xt * all * M, b = all * M * xb;
        if (!best_d || t * bb < bt * b || (t * bb == bt * b && (d < best_d || (d == best_d && p2 > best_p)))) {
            best_d = d; best_n = n; best_p = p2; bt = t; bb = b; at = xt; ab = xb; ot = own; ob = all * M;
        }
    }
    if (!best_d) { printf("refused: no setting has this rate and its sample there\n"); return; }
    if (bt > 0) printf("refused: the best is ");
    printf("divide %ld, %ld quanta, %ld before the sample, jump %ld: allows %.2f%%, is off by %.2f%%\n", best_d, best_n, best_n - best_p, best_p < jump ? best_p : jump,
           (double)at / (double)ab * 100, (double)ot / (double)ob * 100);
}

int main(void) {
    char line[400];
    static char kept[400];
    long least = 0, most = 0, seg[5] = {0};
    while (fgets(line, sizeof line, stdin)) {
        int n = 0;
        strcpy(kept, line);
        for (char *p = strtok(kept, " \n"); p && n < 80; p = strtok(0, " \n")) strncpy(word[n++], p, 39);
        if (!n) continue;
        if (!strcmp(word[0], "clock")) { 
            char *dots = strstr(word[1], "..");
            if (dots) { *dots = 0; long a = whole(word[1]), b = whole(dots + 2); if ((a + b) % 2) return 3; clock_ = (a + b) / 2; slow = (big)a * M; fast_ = (big)b * M; }
            else {
                clock_ = whole(word[1]);
                long down = 0, up = 0;
                if (n == 4) { up = whole(word[3] + (*word[3] == '+')); down = *word[2] == '-' ? whole(word[2] + 1) : up; }
                slow = (big)clock_ * (M - down); fast_ = (big)clock_ * (M + up);
            }
        }
        else if (!strcmp(word[0], "divide") || !strcmp(word[0], "clocks")) list(1, n);
        else if (!strcmp(word[0], "count")) sscanf(word[1], "%ld..%ld", &least, &most);
        else if (!strcmp(word[0], "can")) {
            list(2, 3);
            if (sscanf(word[4], "%ld..%ld", seg, seg + 1) != 2 || sscanf(word[6], "%ld..%ld", seg + 2, seg + 3) != 2) return 3;
            seg[4] = atol(word[8]);
        } else if (!strcmp(word[0], "rate") || !strcmp(word[0], "pwm")) { around(1, n, 20000); rate(least, most, word[0][0] == 'p'); }
        else if (!strcmp(word[0], "time")) { around(1, n, 20000); length(0); }
        else if (!strcmp(word[0], "at")) length(1);
        else if (!strcmp(word[0], "bitrate")) can(seg[0], seg[1], seg[2], seg[3], seg[4], whole(word[1]));
        else return 3;
    }
    return 0;
}
