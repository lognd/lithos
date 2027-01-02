/* Second program for page 7b: a clock, two pins, the words of the runtime, a tick handler that counts, and a task that does one line after
   the other. No formula: every pin is moved by the piece of code that moves it on a board, and how many ticks a time needs is tried out.
   It reads the programs that one_shot_attack.py makes and prints for each the results in the form of one_shot.py; `short` if a shot or a
   hold time was too short on a board whose tick is as fast as its band allows. */
#include <stdio.h>

enum { ARM, WAIT, FIRE, DISARM, END };
enum { IDLE, ARMED, FIRING };
typedef long long T;
static int kind[64]; static T a[64];
static int pin[2], pieces[2]; static T since[2], from[2][64], to[2][64];  /* 0 the arm pin, 1 the fire pin */

static void set(int p, int level, T t) {
    if (level && !pin[p]) since[p] = t;
    if (!level && pin[p] && t > since[p]) from[p][pieces[p]] = since[p], to[p][pieces[p]++] = t;
    pin[p] = level;
}
/* so many ticks that n of them, the first one at once, last d when each is shorter by the band */
static T count(T d, T tick, T band) { T n = 0; while (n * tick * 10000 < d * (10000 + band)) n++; return n + 1; }

int main(void) {
    int n, sw, stays; T tick, band, start, mode, fault;
    while (scanf("%d %lld %lld %lld %d %lld %d %lld", &n, &tick, &band, &start, &sw, &mode, &stays, &fault) == 8) {
        for (int k = 0; k < n; k++) if (scanf("%d %lld", &kind[k], &a[k]) != 2) return 2;
        int state = IDLE, used = 0, pc = 0, open = 0, left = 0, asked = 0, changed = 0, reset = 0, too_short = 0; T more = 0, begin = start, at = -1, change = -1, want = 0;
        pin[0] = pin[1] = pieces[0] = pieces[1] = 0;
        printf("\n");
        for (T t = 0, next; ; t = next) {
            if (t == fault) { set(0, 0, t), set(1, 0, t), reset = 1; break; }
            if (t % tick == 0) {
                if ((state == ARMED || state == FIRING) && --more == 0) {
                    if ((t - since[state == FIRING]) * 10000 < want * (10000 + band)) too_short = 1;
                    set(0, 0, t), set(1, 0, t), state = IDLE;
                }
                if (mode >= 0 && t >= mode) asked = 1;
                if (asked && (!open || stays) && !changed) changed = 1, change = t;
            }
            for (;;) {                                                   /* what the task does at this time; `at`: when the line began */
                if (!open && pc < n && t >= begin && (!asked || stays)) open = 1;
                if (!open) break;
                int go = at < 0;
                if (go) at = t;
                if (kind[pc] == END) { printf("%lld\n", t); open = left = 0, begin = t + a[pc]; }
                else if (left) printf("skipped\n");
                else if (kind[pc] == WAIT) { if (t < at + a[pc]) break; printf("\n"); }
                else if (kind[pc] == ARM) {
                    if (used) { printf("Used %lld\n", t); left = 1; }
                    else { more = count(want = a[pc], tick, band), state = ARMED, set(0, 1, t); printf("ok %lld\n", t); }
                } else if (kind[pc] == DISARM) { set(0, 0, t), state = IDLE; printf("%lld\n", t); }
                else if (go && state != ARMED) { set(0, 0, t), left = 1; printf("Lapsed %lld\n", t); }
                else {
                    if (go) used = 1, state = FIRING, more = count(want = a[pc], tick, band), set(1, 1, t);
                    if (state == FIRING) break;                          /* it waits for the tick, which opens the pins */
                    printf("ok %lld\n", t);
                }
                pc++, at = -1;
            }
            if (!open && (pc == n || (changed && !stays)) && (mode < 0 || changed) && t > fault) break;
            next = (t / tick + 1) * tick;                                /* the next time at which something can happen */
            if (at >= 0 && kind[pc] == WAIT && at + a[pc] > t && at + a[pc] < next) next = at + a[pc];
            if (!open && begin > t && begin < next) next = begin;
            if (!open && !asked && state == IDLE && pc < n && begin > next && (mode < 0 || mode > begin) && (fault < 0 || fault > begin)) next = begin;      /* nothing to do for hours */
            if (fault > t && fault < next) next = fault;
        }
        for (int k = pc; k < n; k++) if (k == pc && reset && at >= 0) printf("reset %lld\n", fault); else printf("-\n");
        for (int p = 0; p < 2; p++) {
            printf("= %s", p ? "fire" : "arm");
            for (int k = 0; k < pieces[p] && (p || !sw); k++) printf(" %lld..%lld", from[p][k], to[p][k]);
            printf(pieces[p] && (p || !sw) ? "\n" : " -\n");
        }
        if (mode >= 0 && changed) printf("= mode %lld\n", change); else if (mode >= 0) printf("= mode -\n");
        if (too_short) printf("short\n");
        printf(".\n");
    }
    return 0;
}
