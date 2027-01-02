/* Second program for page 14: pins with a latch, a timer and a pull, bridges, memory that a reset keeps. It carries out the steps that
   panic_path.py gives, one by one, and at every place lets a handler run, a second fault stop the core, or the interrupt that nothing
   masks start the path again. It knows no order of the steps. Made and called by panic_path_attack.py. */
#include <stdio.h>
#include <string.h>

enum { STACK, MASK, BREAK, LEVEL, DRIVE, TAKE, LOOK, UNMARK, WRITE, SUM, STARTS, MARK, RESET, S_MARK, S_SUM, S_COUNT, S_TELL, S_CLEAR };
enum { HARM_PIN = 1, HARM_GLITCH = 2, HARM_BRIDGE = 4, HARM_LATE = 8, HARM_RECORD = 16, HARM_GONE = 32, HARM_NO_RESET = 64, HARM_ARM = 128, HARM_STACK = 256, HARM_TOUCH = 512, HARM_COUNT = 1024 };
static int np, nb, ns, cpu, wants_record, nw;
static int kind[8], safe[8], op[64], a[64], b[64];                      /* kind of a pin: 0 the program sets it, 1 a timer, 2 the arm pin of a one-shot, 3 waived */
static unsigned long long seed;
static int rnd(int n) { seed = seed * 6364136223846793005ULL + 1442695040888963407ULL; return (int)((seed >> 33) % (unsigned)n); }

static int by_timer[8], set_up[8], latch[8], tim[8], enable[8], closed[8], masked, resets;       /* the machine */
static unsigned mem[16], sum_kept, running, words[3][16]; static int mark, starts, covers, untold, own_stack;    /* what a reset keeps; the stack of the program may be full */
/* A pin that was never set up is held by the pull of its net. One that was driven and is let go floats: its pull takes too long for a gate. */
static int pad(int p) { return !set_up[p] ? safe[p] : by_timer[p] ? tim[p] : enable[p] ? latch[p] : -1; }
static unsigned crc(unsigned c, unsigned v) {                            /* CRC-32 of IEEE 802.3 over the four bytes of a word */
    for (int i = 0; i < 4; i++) { c ^= v >> 8 * i & 255; for (int q = 0; q < 8; q++) c = c & 1 ? c >> 1 ^ 0xEDB88320u : c >> 1; }
    return c;
}
static unsigned crc_of(void) { unsigned c = ~0u; for (int w = 0; w < nw; w++) c = crc(c, mem[w]); if (covers) c = crc(c, starts); return ~c; }
static void causes(void) {                                              /* 0: an old record; 1, 2: two causes of this program, much alike */
    for (int w = 0; w < 16; w++) {
        words[1][w] = w == 0 ? 1 + rnd(9) : w == 1 ? rnd(12) : w == 2 ? rnd(256) : 0x08000000u + rnd(1 << 16);
        words[2][w] = w == 0 ? words[1][0] % 9 + 1 : w == 1 || w == 3 ? rnd(12) : words[1][w];
        words[0][w] = rnd(1 << 30);
    }
}

static int base;                                                         /* the starts since the older panic */
static void begin(void) {
    causes();
    for (int p = 0; p < np; p++) {
        set_up[p] = rnd(8) > 0; by_timer[p] = kind[p] == 1; latch[p] = rnd(2); tim[p] = rnd(2);
        enable[p] = kind[p] != 1 || cpu != 1 || rnd(2);
    }
    own_stack = 0;
    for (int t = 0; t < nb; t++) closed[t] = 1;
    masked = 0; resets = 0; mark = 0;
    int old = rnd(3);                                                   /* the record of an older panic, noise with or without a mark */
    starts = rnd(4) ? rnd(256) : 254 + rnd(2);
    for (int w = 0; w < nw; w++) mem[w] = old == 0 ? words[0][w] : (unsigned)rnd(1 << 30) * 3u;
    sum_kept = old == 0 ? crc_of() : (unsigned)rnd(1 << 30) * 3u;
    if (old != 1) mark = 1;
    base = old == 0 ? starts : 0;
    untold = rnd(2);                                                     /* what the note of the start says (15.3): no program has been told */
}
static void handler(void) {                                              /* what any handler may do, at its worst */
    for (int p = 0; p < np; p++) if (set_up[p]) { latch[p] = !safe[p]; tim[p] = !safe[p]; }
    for (int t = 0; t < nb; t++) closed[t] = 1;
}
static int all_safe(void) { for (int p = 0; p < np; p++) if (kind[p] != 3 && pad(p) != safe[p]) return 0; return 1; }
static int all_open(void) { for (int t = 0; t < nb; t++) if (closed[t]) return 0; return 1; }
static int step(int s, int cause) {                                       /* gives the harm that one can see at once */
    int harm = !own_stack && op[s] > BREAK ? HARM_STACK : 0, before[8];
    for (int p = 0; p < np; p++) before[p] = pad(p);
    if (op[s] == STACK) own_stack = 1;
    if (op[s] == MASK) masked = 1;
    if (op[s] == BREAK) closed[a[s]] = 0;
    for (int p = 0; p < np; p++) {
        if (op[s] == LEVEL && (a[s] >> p & 1)) latch[p] = 1;
        if (op[s] == LEVEL && (b[s] >> p & 1)) latch[p] = 0;
        if (op[s] == DRIVE && (a[s] >> p & 1)) enable[p] = 1;
        if (op[s] == TAKE && (a[s] >> p & 1)) by_timer[p] = 0, set_up[p] = 1;
    }
    if (op[s] == UNMARK) mark = 0, untold = 0;
    if (op[s] == WRITE) { if (a[s] == 0) running = ~0u; mem[a[s]] = words[cause][a[s]]; running = crc(running, mem[a[s]]); }
    if (op[s] == SUM) sum_kept = ~running;
    if (op[s] == STARTS) { starts = 0; if (covers) running = crc(running, 0); }
    if (op[s] == MARK) mark = 1;
    if (op[s] == RESET) resets = 1;
    for (int p = 0; p < np; p++) if (pad(p) != before[p]) {
        if (kind[p] == 3) harm |= HARM_TOUCH;
        if (kind[p] < 2) for (int q = 0; q < np; q++) if (kind[q] == 2 && pad(q) != safe[q]) harm |= HARM_ARM;    /* a channel moves that is still armed */
    }
    return harm;
}
static int since, told_starts;                                           /* the starts behind the path that got as far as the record; the number that the last one told */
static int start(int first, int cut) {                                   /* a later start, or one that is cut off in front of a step: the cause it tells, 3 the older panic, 0 none, -1 a mixture, -2 cut off */
    int told = 0, counted = 0;
    for (int s = first; s < ns; s++) {
        if (s == cut) return -2;
        if (op[s] == S_MARK && !mark) return told;
        if (op[s] == S_SUM && crc_of() != sum_kept) return told;
        if (op[s] == S_COUNT) { since++, counted = 1; if (starts < 255) starts++; }
        if (op[s] == S_TELL) {
            told = -1, told_starts = starts, since += !counted;
            for (int c = 0; c <= 2; c++) { int same = 1; for (int w = 0; w < nw; w++) same &= mem[w] == words[c][w]; if (same) told = c ? c : 3; }
        }
        if (op[s] == S_CLEAR) mark = 0;
    }
    return told;
}
/* one run of the path: a handler in front of step h, a second start in front of step i, the core stops in front of step k (of the second pass, if there is one) */
static int life(int h, int i, int k) {
    int harm = 0, stopped = 0, first = ns, was[8], cause = 1, passed = 0, made = 0, kept = 0;
    unsigned long long keep = seed;
    begin();
    for (int s = 0; s < ns; s++) if (op[s] >= S_MARK) { first = s; break; }
    for (int p = 0; p < np; p++) was[p] = pad(p) == safe[p];
    for (int pass = 0; pass < (i >= 0 ? 2 : 1) && !stopped; pass++) {
        for (int s = 0; s <= first && !stopped; s++) {
            if (pass == 0 && h == s && !masked) { handler(); for (int p = 0; p < np; p++) was[p] = pad(p) == safe[p]; }
            if (pass == 0 && i == s) { cause = 2; break; }
            if (k == s && pass == (i >= 0)) { stopped = 1; break; }
            if (s == first) break;
            if (op[s] >= LOOK) { passed = 1; if (!all_safe()) harm |= HARM_PIN; if (!all_open()) harm |= HARM_BRIDGE; }
            if (op[s] == LOOK && mark && crc_of() == sum_kept && (starts == 0 || untold)) {
                if (!kept) kept = made ? made : 3;
                while (op[s] != RESET && s < first - 1) s++;
            }
            if (op[s] == MARK && !made) made = cause;
            harm |= step(s, cause);
            if (resets) { stopped = 2; break; }
            for (int p = 0; p < np; p++) if (kind[p] != 3) { int now = pad(p) == safe[p]; if (was[p] && !now) harm |= HARM_GLITCH; was[p] = now; }
        }
    }
    if (passed && !all_safe()) harm |= HARM_PIN;                         /* and so they stay until the watchdog comes */
    if (passed && !all_open()) harm |= HARM_BRIDGE;
    if (!stopped) harm |= HARM_NO_RESET;
    if (wants_record) {
        since = 0;
        int dip = rnd(4) == 0, first_told = -3;
        if (dip) {                                                      /* a short loss of power: one bit, or two, of the words and their CRC */
            int w = rnd(nw + 1), q = rnd(32), two = rnd(2), v = rnd(nw + 1), x = rnd(32);
            *(w < nw ? &mem[w] : &sum_kept) ^= 1u << q;
            if (two && (v != w || x != q)) *(v < nw ? &mem[v] : &sum_kept) ^= 1u << x;
        }
        for (int m = 0; m < 4; m++) {                                   /* four starts, some of them cut off */
            int t = start(first, m < 3 && rnd(3) == 0 ? first + rnd(ns - first) : -1);
            if (t == -2) continue;
            int now = (t == 3 ? base : 0) + since;
            if (dip ? t != 0 : t == -1 || (stopped != 1 && t != (kept ? kept : made ? made : cause))) harm |= HARM_RECORD;
            if (first_told != -3 && t != first_told) harm |= HARM_GONE;
            if (!dip && t > 0 && told_starts != (now < 255 ? now : 255)) harm |= HARM_COUNT;
            first_told = t;
        }
    }
    seed = keep + 0x9E3779B97F4A7C15ULL;
    return harm;
}

int main(void) {
    int id; long programs = 0, harmed = 0, lives = 0, count[11] = {0};
    while (scanf("%d %d %d %d %d %d %d", &id, &cpu, &np, &nb, &ns, &wants_record, &nw) == 7) {
        for (int p = 0; p < np; p++) if (scanf("%d %d", &kind[p], &safe[p]) != 2) return 2;
        for (int s = 0; s < ns; s++) if (scanf("%d %d %d", &op[s], &a[s], &b[s]) != 3) return 2;
        seed = 977 + 31ULL * id;
        int at_sum = ns, at_starts = ns;
        for (int s = 0; s < ns; s++) { if (op[s] == SUM) at_sum = s; if (op[s] == STARTS) at_starts = s; }
        covers = at_starts < at_sum;                                     /* does the CRC cover `starts`? */
        int harm = 0, last = -1;
        for (int s = 0; s < ns; s++) if (op[s] == BREAK) last = s;
        int broken[8] = {0}; for (int s = 0; s < ns; s++) if (op[s] == BREAK) broken[a[s]] = 1;
        for (int t = 0; t < nb; t++) if (!broken[t]) harm |= HARM_BRIDGE;
        if (last > nb + 1) harm |= HARM_LATE;                            /* nothing but the stack and the mask stands before the last break store */
        int end = ns; for (int s = 0; s < ns; s++) if (op[s] >= S_MARK) { end = s; break; }
        for (int again = 0; again < 3; again++) harm |= life(-1, -1, -1), lives++;
        for (int k = 0; k <= end; k++) {
            harm |= life(k, -1, -1); harm |= life(-1, -1, k); lives += 2;
            if (cpu < 2) for (int m = 0; m <= end; m++) harm |= life(-1, k, m), lives++;
            for (int m = 0; m <= end; m++) harm |= life(m, -1, k), lives++;
        }
        programs++; harmed += harm != 0;
        for (int q = 0; q < 11; q++) count[q] += harm >> q & 1;
        if (harm && harmed <= 1) { printf("harm %d in program %d:", harm, id); for (int s = 0; s < ns; s++) printf(" %d(%d,%d)", op[s], a[s], b[s]); printf("\n"); }
    }
    printf("programs %ld, lives %ld, programs with harm %ld (pin not safe %ld, safe pin left its level %ld, bridge closed %ld, break too late %ld, record wrong %ld, record gone %ld, starts wrong %ld, no reset %ld, fire pin before the arm pin %ld, no stack %ld, waived pin touched %ld)\n",
           programs, lives, harmed, count[0], count[1], count[2], count[3], count[4], count[5], count[10], count[6], count[7], count[8], count[9]);
    return 0;
}
