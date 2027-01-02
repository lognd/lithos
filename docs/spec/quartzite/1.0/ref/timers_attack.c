/* The second program for the timers of pages 9 and 9c of quartzite 1.0. It has no formula for a pulse: it is the block, moment by moment. A counter with a
   holding register behind the compare value, a repetition counter, two counters for the dead time, a switch for all outputs with its latch; a counter
   that runs down to the next pulse of a motor; an interrupt flag for the edges of an encoder.
   usage: gcc -O2 -o timers_attack timers_attack.c
          timers_attack < questions of timers.py         the same questions, one line of answer for each
          timers_attack shafts <seed> <n>                n random shafts behind a handler: is the count the place of the shaft? */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { LINES = 80, WORDS = 16 };
static char text[LINES][200], word[LINES][WORDS][24], said[4000];
static int words[LINES], lines;

static const char *given(const char *key, const char *other) { for (int k = 0; k + 1 < words[0]; k++) if (!strcmp(word[0][k], key)) return word[0][k + 1]; return other; }
static int has(const char *key) { for (int k = 0; k < words[0]; k++) if (!strcmp(word[0][k], key)) return 1; return 0; }
static void say(const char *what, const char *value) { strcat(said, " | "); strcat(said, what); strcat(said, " "); strcat(said, value); }
static void number(char *to, long a) { sprintf(to + strlen(to), " %ld", a); }

/* a trace of one output: the moments at which it goes on and off */
typedef struct { char out[4000]; int on, since; } Trace;
static void trace(Trace *w, int on, int t) {
    if (on && !w->on) w->since = t;
    if (!on && w->on) sprintf(w->out + strlen(w->out), " %d-%d", w->since, t);
    w->on = on;
}

/* A gate that its output drives is empty within the dead time. One whose output was switched off with all others is taken as worse: as if nothing but the
   pull of the board emptied it, it conducts for `fall` clocks more. `both`: two gates at once. */
static void timer(long until) {
    int center = !strcmp(word[0][1], "center"), pair = has("dead"), brk = has("break"), dead = atoi(given("dead", "0")), repeat = atoi(given("repeat", "1"));
    long count = atol(given("count", "0")), full = (1L << atoi(given("bits", "16"))) - 1, most = (long)(atof(given("max", "100%")) / 100 * count + 1e-9);
    if (count + center > full) { printf("refused: the counter ends at %ld\n", full - center); return; }
    long fall = atol(given("fall", "0")), hold_off = has("fall") ? fall + dead : 0, asleep = 0, upper = 0, lower = 0; int mark = 0, both = 0, let = 0;
    long cnt = center ? count : 0, compare = 0, hold = 0, rep = 0, high = 0, low = 1 << 20;
    int down = center, outputs = !pair && !brk, pulled = 0, latch = 0, gone = 0, next = 1;
    static Trace p, n; static char updates[4000]; memset(&p, 0, sizeof p); memset(&n, 0, sizeof n); *updates = 0;
    for (long t = 0; t < until; t++) {
        if (center ? down && cnt == count : cnt == 0) {                      /* the end of a period */
            if (rep == 0) { compare = hold; rep = repeat; number(updates, t); }
            rep--;
        }
        for (; next < lines - 1 && atol(word[next][0]) == t; next++) {
            const char *w = word[next][1], *v = word[next][2];
            if (mark && (*w == 'e' || *w == 't' || !strcmp(w, "disable"))) { mark = 0; asleep = hold_off; }
            if (!strcmp(w, "duty")) { long x = (long)floor(atof(v) * count / 100 + 0.5 + 1e-9); hold = x > most ? most : x; if (hold == count) hold = full; }
            else if (!strcmp(w, "line")) pulled = !strcmp(v, "low");
            else if (!strcmp(w, "disable")) { if (outputs) asleep = hold_off; outputs = 0; }
            else if (!strcmp(w, "panic")) { outputs = 0; gone = 1; }
            else if (!strcmp(w, "tripped")) say("tripped", latch ? "yes" : "no");
            else if (!strcmp(w, "enable")) {
                int was = latch;
                latch = 0;
                if (pulled && brk) latch = 1;                                /* the level sets it again at once */
                if (gone || asleep > 0) latch = was | latch;
                outputs = !latch && !gone && asleep <= 0;
                say("enable", outputs ? "yes" : "no");
            }
            if (pulled && brk) { latch = 1; if (outputs) mark = 1; outputs = 0; }
        }
        int ref = center && down ? cnt <= compare : cnt < compare;
        if (ref) { high++; low = 0; } else { low++; high = 0; }
        int first = outputs && high > dead, second = outputs && pair && low > dead;
        trace(&p, first, t); trace(&n, second, t);
        if (let && !outputs) { if (upper > 0) upper = fall + 1; if (lower > 0) lower = fall + 1; }
        let = outputs; upper = first ? dead + 1 : upper - 1; lower = second ? dead + 1 : lower - 1;
        both |= upper > 0 && lower > 0;
        asleep--;
        if (!center) cnt = cnt + 1 == count ? 0 : cnt + 1;
        else if (down) { if (--cnt == 0) down = 0; }
        else if (++cnt == count) down = 1;
    }
    trace(&p, 0, until); trace(&n, 0, until);
    printf("out%s", p.out); if (pair) printf(" | out_n%s", n.out);
    printf("%s | update%s%s\n", said, updates, both ? " | both gates conduct" : "");
}

static void steps(long until) {
    long period = 1000000 / atol(given("rate", "1")), setup = atol(given("setup", "0")), left = 0, wait = -1; /* left: of the running pulse; wait: for the direction */
    unsigned made = 0, target = 0; int counted = 1, moving = 0, back = 0, want = 0, turn = 0, next = 1;
    static char pulses[20000]; *pulses = 0;
    for (long t = 0; t < until; t++) {
        for (;;) {                                                           /* the block, then one call, then the block again */
            if (left == 0) {
                if (turn) { turn = 0; back = want; wait = moving ? setup : -1; char b[30]; sprintf(b, "%ld", t); say(back ? "back" : "forward", b); }
                if (moving && wait <= 0) { number(pulses, t); made++; left = period; wait = -1; if (counted && made == target) moving = 0; }
            }
            if (next >= lines - 1 || atol(word[next][0]) != t) break;
            const char *w = word[next][1], *v = words[next] > 2 ? word[next][2] : ""; next++;
            if (!strcmp(w, "rate")) period = 1000000 / atol(v);
            else if (!strcmp(w, "done")) { char b[30]; sprintf(b, "%u", made); say("done", b); }
            else if (!strcmp(w, "stop_after")) { counted = 1; target = made + (unsigned)strtoul(v, 0, 10); }
            else if (!strcmp(w, "stop_at")) { counted = 1; target = (unsigned)strtoul(v, 0, 10); if ((int)(target - made) < 0) target = made; }
            else {                                                           /* start, or start_endless */
                int to = strcmp(v, "back") == 0, same = !has("setup") || to == (turn ? want : back);
                if (moving && !same) { say("start", "no"); continue; }
                if (*w == 'e') counted = 0;
                if (counted && target == made) { say("start", "no"); continue; }
                say("start", "yes");
                if (!moving && !same) { turn = 1; want = to; }
                moving = 1;
            }
            if (moving && counted && target == made) { moving = turn = 0; wait = -1; }
        }
        if (left) left--;
        if (wait > 0) wait--;
    }
    printf("pulses%s%s\n", pulses, said);
}

static void encoder(long until) {
    int a = atoi(given("a", "0")), b = atoi(given("b", "0")), last = a, flag = 0, next = 1; long entry = atol(given("entry", "0")), reading = atol(given("read", "0")) - entry, count = 0;
    long waits = -1, runs = -1;                                              /* how long the order has stood, how long the handler still runs */
    for (long t = 0; t < until; t++) {
        for (; next < lines - 1 && atol(word[next][0]) == t; next++) {
            int v = atoi(word[next][2]);
            if (*word[next][1] == 'a') { if (v != a && !flag) { flag = 1; waits = entry; } a = v; } else b = v;
        }
        for (;;) {
            if (runs == 0) { if (a != last) { count += a != b ? 1 : -1; last = a; } runs = -1; }
            if (runs < 0 && flag && waits <= 0) { flag = 0; runs = reading; if (runs == 0) continue; }
            break;
        }
        if (waits > 0) waits--;
        if (runs > 0) runs--;
    }
    printf("count %ld\n", count);
}

/* ---- a shaft that turns, stops, shakes and turns back ---------------------------------------------------------------------------------------------- */
static unsigned long long s = 1;
static double u(double a, double b) { s ^= s << 13; s ^= s >> 7; s ^= s << 17; return a + (b - a) * ((s >> 11) * (1.0 / 9007199254740992.0)); }
static long place(double x) { return (long)floor(x); }                       /* edges of A lie at whole x, those of B at `phase` behind them */

static int shaft(double late, double edge, int spikes) {                     /* late: the longest answer, as a share of the time that B holds */
    double phase = u(0, 1) < .5 ? edge * 2 : 1 - edge * 2, x = u(.05, .95) * phase, v = 0, top = 1, goal = 0;     /* top speed: one edge of A in a unit of time */
    double hold = edge * 2, dt = .002, rest = 0, runs = -1, waits = -1;
    long first = place(x), count = 0; int a = first & 1, last = a, flag = 0;
    for (long k = 0; k < 30000; k++) {
        if (u(0, 1) < .0004) goal = u(0, 1) < .3 ? 0 : u(0, 1) < .4 ? (u(0, 1) < .5 ? top : -top) : u(-top, top);
        if (k > 25000) goal = 0;                                             /* at the end it rests, and the handler gets its time */
        if (v == 0 && goal != 0 && rest < hold) rest += dt; else { v = goal; rest = 0; }                       /* the last spike lies one deadline in front of the start */
        x += v * dt;
        int spike = spikes && v == 0 && rest == 0 && k < 28000 && u(0, 1) < .02, now = (int)(place(x) & 1) ^ spike;
        int b = (int)(place(x - phase) & 1);
        if (now != a) { a = now; if (!flag) { flag = 1; waits = late >= 0 ? u(0, late * hold) : 0; } }
        if (flag && runs < 0 && (waits -= dt) <= 0) { flag = 0; if (a != last) { count += a != b ? 1 : -1; last = a; } }
    }
    return count == place(x) - first;
}

int main(int argc, char **argv) {
    if (argc == 4) {
        long n = atol(argv[3]), wrong[4] = {0}; s = atol(argv[2]) * 2654435761u + 7;
        for (long k = 0; k < n; k++) {
            double edge = k % 2 ? .25 : u(.08, .25);
            wrong[0] += !shaft(.95, edge, 0); wrong[1] += !shaft(.95, edge, 1); wrong[2] += !shaft(2.2, edge, 0); wrong[3] += !shaft(4, edge, 0);
        }
        printf("%ld shafts each: wrong counts %ld with an answer inside the deadline, %ld with spikes at rest too, %ld with one up to 2.2 times as late, %ld up to 4 times\n", n, wrong[0], wrong[1], wrong[2], wrong[3]);
        return wrong[0] || wrong[1] || !wrong[2] || !wrong[3];
    }
    char line[200];
    while (fgets(line, sizeof line, stdin)) {
        if (*line != '\n') {
            strcpy(text[lines], line); words[lines] = 0;
            for (char *p = strtok(text[lines], " \n"); p; p = strtok(0, " \n")) strncpy(word[lines][words[lines]++], p, 23);
            lines++;
        }
        if (lines && !strcmp(word[lines - 1][0], "until")) {
            long until = atol(word[lines - 1][1]); *said = 0;
            if (*word[0][0] == 't') timer(until); else if (*word[0][0] == 's') steps(until); else encoder(until);
            lines = 0;
        } else if (lines == 1 && !strcmp(word[0][0], "encoder") && !strcmp(word[0][1], "edge")) {
            double line_ = 2e6 / atof(word[0][4]), hold = atof(word[0][2]) / 100 * line_;
            printf("deadline %.6gus, edges of a %.6gus apart\n", hold, 2 * hold); lines = 0;
        }
    }
    return 0;
}
