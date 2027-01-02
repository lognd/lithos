/* Second program for page 12: one processor whose time goes on by one, with levels, ceilings and transactions. It knows no equation.
   It reads programs with the numbers of response_times.py, and lets every release do at random what its lines allow: how it cuts its
   work, which waits it takes and how long, when it signals, when an interrupt comes, what the wire does. Runs that came near a number
   are kept and changed a little. It says which release or transaction lasted longer than its number. R counts from the moment at which a
   release was ready, or its starter with it: see `tied`.
   Made and called by response_times_attack.py, which writes what this program reads.

   usage: response_times_attack <random runs> <changed runs> [<program> <kind> <context> <k>]  < programs
          the last four print the worst run of one number: kind 0 is R, 1 is J + R (from the moment it was due), 2 is W of transaction k */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { CONTEXTS = 16, STEPS = 200, DRAWS = 40, QUEUE = 64, TOP = 1 << 20, NEVER = 1 << 30 };
enum { RUN, OPEN, CLOSE, TAKE, GIVE, WAIT, WAIT_IN, SIGNAL, TICK, END };                                    /* the steps of a release */
/* What makes a context ready: the hardware, a signal of its starter, every so many ticks, an edge whose line the tick opens again, an
   event whose starts keep a distance by the tick, an interrupt that releases ask for, itself (the background). */
enum { SOURCE, STARTED, BEAT, LINE, HELD, DRIVER, LOOP };

typedef struct { int c, w, ceiling, waits, bound; } Transaction;
typedef struct {
    char name[16];
    int back, level, C, T, J, n, q, known, starter, line, bound[2], causes, cause[8][2], waits, wait[8], sections, section[8][2], transactions;
    Transaction t[6];
    int is_tick, unbound;                       /* T of a started row is 0, unless the tick starts it; a cause that has no number brings its interrupts about */
} Context;
typedef struct { int what, a, b; } Step;
typedef struct { long ready, since, due; } Release;                              /* since: from when R counts */
typedef struct {
    int kind, active, stacked, waiting, waiting_in, at, left, steps, ceilings, ceiling[8], releases, pending, coming, drawn;
    long until, ends_at, came_back, taken[6], next, dues[8];
    Release now, queue[QUEUE], soon[QUEUE];
    Step step[STEPS];
    uint64_t r;
    int may[8], behind, style, events, opens, open, latched, modes;                                          /* drivers; lines and starts */
    long patience, event[QUEUE], edge, last;
} State;

static Context C[CONTEXTS];
static State S[CONTEXTS];
static int N, horizon, idle, masks, tick_row, stack[CONTEXTS], depth, asleep, waking, asked, trace, ticks, mode, wish;
static long now;
typedef struct { uint64_t release[CONTEXTS][DRAWS], all; int offset[CONTEXTS]; } Genome;                     /* everything that is drawn in a run */
static Genome g;
static long worst[CONTEXTS][2], worst_w[CONTEXTS][6];

static uint64_t mix(uint64_t x) { x += 0x9e3779b97f4a7c15u; x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9u; x = (x ^ (x >> 27)) * 0x94d049bb133111ebu; return x ^ (x >> 31); }
static uint64_t draw(uint64_t *r) { *r += 0x9e3779b97f4a7c15u; return mix(*r); }
static int below(uint64_t *r, int n) { return n <= 0 ? 0 : (int)(draw(r) % (uint64_t)n); }
static int often(uint64_t *r, int percent) { return below(r, 100) < percent; }
static int part(int whole, int each) { return (whole + each - 1) / each; }
#define SAY(...) do { if (trace) { printf("  %5ld  ", now); printf(__VA_ARGS__); printf("\n"); } } while (0)

/* ---- what one release does -------------------------------------------------------------------------------------------------- */
static void put(State *s, int what, int a, int b) { if (s->steps < STEPS - 1) s->step[s->steps++] = (Step){what, a, b}; }

/* a time in at most `parts` pieces */
static int pieces(uint64_t *r, int total, int parts, int out[]) {
    int n = 0;
    for (; total > 0 && parts > 0; parts--) { int d = parts == 1 ? total : 1 + below(r, total); out[n++] = d; total -= d; }
    return n;
}

/* n items in any order, and units of work before, between and behind them; some work follows every wait, else the wait is left out */
static int arrange(uint64_t *r, int item[][2], int n, int gap[], int units) {
    for (int k = n - 1; k > 0; k--) { int j = below(r, k + 1), a = item[k][0], b = item[k][1]; item[k][0] = item[j][0]; item[k][1] = item[j][1]; item[j][0] = a; item[j][1] = b; }
    int style = below(r, 4);
    memset(gap, 0, 48 * sizeof(int));
    for (int u = 0; u < units; u++) gap[style == 0 ? below(r, n + 1) : style == 1 ? 0 : style == 2 ? n : u ? n : 0]++;
    while (n > 0 && !gap[n] && item[n - 1][0] == WAIT) {
        int from = -1;
        for (int k = 0; k < n; k++) if (gap[k]) from = k;
        if (from >= 0) gap[from]--, gap[n]++; else n--;
    }
    return n;
}

static void put_section(State *s, uint64_t *r, const int section[2], int signal) {                          /* signal: a row, or -1 */
    int first = signal < 0 ? section[0] : below(r, section[0] + 1);
    put(s, OPEN, section[1], 0);
    if (first) put(s, RUN, first, 0);
    if (signal >= 0) put(s, SIGNAL, signal, 0);
    if (section[0] - first) put(s, RUN, section[0] - first, 0);
    put(s, CLOSE, 0, 0);
}

/* in some runs a starter signals only in every second, third or fourth release, as one that counts parts of a block */
static int nth(int j) { uint64_t x = mix(g.all ^ (uint64_t)j * 131 ^ 0x17); return x % 7 ? 1 : 2 + (int)(x / 7 % 3); }

static void write_script(int i) {
    Context *c = &C[i]; State *s = &S[i]; uint64_t *r = &s->r;
    int most = c->back ? c->C + 4 + below(r, 40) : c->C, room = most <= 1 || often(r, 85) ? most : 1 + below(r, most), lazy = often(r, 15);
    int item[48][2], n = 0, gap[48], work[6], cut[16], signal[24][2], signals = 0;
    s->steps = s->at = s->left = s->ceilings = s->waiting = s->waiting_in = 0;
    for (int k = 0; k < c->transactions; k++)
        if (room > 0 && c->t[k].c > 0 && often(r, lazy ? 40 : 88)) {
            int m = c->t[k].c < room ? c->t[k].c : room;
            work[k] = often(r, 75) ? m : 1 + below(r, m), room -= work[k], item[n][0] = TAKE, item[n++][1] = k;
        }
    for (int again = 0; again < 2; again++)                                                                  /* a loop can come to a lock twice */
        for (int k = 0; k < c->sections; k++)
            if (n < 30 && c->section[k][0] <= room && often(r, again ? 15 : lazy ? 40 : 88)) room -= c->section[k][0], item[n][0] = OPEN, item[n++][1] = k;
    int sum = 0, parts = c->waits;
    for (int k = 0; k < c->waits; k++) sum += c->wait[k];
    if (often(r, 55)) {                                                                                      /* the waits as they stand in the lines */
        for (int k = 0; k < c->waits; k++) if (c->wait[k] && often(r, lazy ? 50 : 93)) item[n][0] = WAIT, item[n++][1] = often(r, 75) ? c->wait[k] : 1 + below(r, c->wait[k]);
    } else {                                                                                                 /* another way: as many, together as long */
        int m = pieces(r, often(r, 60) ? sum : below(r, sum + 1), parts, cut);
        for (int k = 0; k < m; k++) item[n][0] = WAIT, item[n++][1] = cut[k];
    }
    n = arrange(r, item, n, gap, room);
    if (!n && !gap[0]) gap[0] = 1;
    for (int j = 0; j < N; j++)
        if (C[j].starter == i && !C[j].T && often(r, 94) && s->releases % nth(j) == 0 && signals < 24) signal[signals][0] = often(r, 45) ? n : often(r, 40) ? 0 : below(r, n + 1), signal[signals++][1] = j;
    int tick_at = !c->is_tick ? -1 : often(r, 45) ? n : often(r, 50) ? 0 : below(r, n + 1);
    for (int k = 0; k <= n; k++) {
        int before = often(r, k == n ? 70 : 50) ? gap[k] : below(r, gap[k] + 1), inside = k < n && item[k][0] != WAIT && often(r, 40), last = -1;
        if (before) put(s, RUN, before, 0);
        if (tick_at == k) put(s, TICK, 0, 0);
        if (!inside) for (int m = 0; m < signals; m++) if (signal[m][0] == k) put(s, SIGNAL, signal[m][1], 0);
        if (gap[k] - before) put(s, RUN, gap[k] - before, 0);
        if (k == n) break;
        int what = item[k][1];
        if (item[k][0] == WAIT) put(s, WAIT, what, 0);
        if (item[k][0] == OPEN) {
            if (inside) for (int m = 0; m < signals; m++) if (signal[m][0] == k) { if (last >= 0) put(s, SIGNAL, last, 0); last = signal[m][1]; }
            put_section(s, r, c->section[what], last);
        }
        if (item[k][0] == TAKE) {
            Transaction *t = &c->t[what];
            int in[24][2], m = 0, rest = work[what], space[48], first = often(r, 50);
            for (int x = 0; x < c->sections; x++) if (c->section[x][0] <= rest && often(r, 35)) rest -= c->section[x][0], in[m][0] = OPEN, in[m++][1] = x;
            int count = pieces(r, often(r, 82) ? t->w : below(r, t->w + 1), t->waits, cut);
            for (int x = 0; x < count; x++) in[m][0] = WAIT, in[m++][1] = cut[x];
            m = arrange(r, in, m, space, rest);
            put(s, TAKE, t->ceiling, what);
            if (inside && first) for (int x = 0; x < signals; x++) if (signal[x][0] == k) put(s, SIGNAL, signal[x][1], 0);
            for (int x = 0; x <= m; x++) {
                if (space[x]) put(s, RUN, space[x], 0);
                if (x == m) break;
                if (in[x][0] == WAIT) put(s, WAIT_IN, in[x][1], 0);
                else put_section(s, r, c->section[in[x][1]], -1);
            }
            if (inside && !first) for (int x = 0; x < signals; x++) if (signal[x][0] == k) put(s, SIGNAL, signal[x][1], 0);
            put(s, GIVE, 0, what);
        }
    }
    put(s, END, 0, 0);
}

/* ---- the processor ------------------------------------------------------------------------------------------------------------- */
static int system_level(void) {
    int most = -9;
    for (int k = 0; k < depth; k++) {
        State *s = &S[stack[k]];
        if (C[stack[k]].level > most) most = C[stack[k]].level;
        for (int c = 0; c < s->ceilings; c++) if (s->ceiling[c] > most) most = s->ceiling[c];
    }
    return most;
}
static void leave(int i) { for (int k = 0; k < depth; k++) if (stack[k] == i) { for (; k < depth - 1; k++) stack[k] = stack[k + 1]; depth--; break; } S[i].stacked = 0; }
static void ready(int i, long due, long since) { State *s = &S[i]; if (s->pending < QUEUE) s->queue[s->pending++] = (Release){now, since, due}; SAY("%s is ready", C[i].name); }
/* one job with its starter, which lies at or above it and never waits outside a transaction: R counts from the moment that one was ready */
static int tied(int i) { return C[C[i].starter].level >= C[i].level && !C[C[i].starter].waits; }
static int stopped(int i, int m) { return m >= 0 && S[i].modes && !(S[i].modes >> m & 1); }                  /* does mode m stop it */

static void finish(int i) {
    State *s = &S[i]; long length = now - s->now.since, from_due = now - s->now.due;
    s->active = 0; leave(i);
    if (length > worst[i][0]) worst[i][0] = length;
    if (from_due > worst[i][1]) worst[i][1] = from_due;
    SAY("%s ends after %ld, %ld after it was due", C[i].name, length, from_due);
    if (C[i].back) s->next = now + (often(&s->r, 60) ? 0 : below(&s->r, 12));
    for (int h = 0; h < N; h++) for (int k = 0; k < C[h].causes; k++) if (C[h].cause[k][0] == i) {         /* what it asked for and did not come yet */
        S[h].behind += S[h].may[k], S[h].may[k] = 0;
        if (S[h].behind > C[h].q) S[h].behind = C[h].q;
    }
}
static int can_run(int i, int level) { State *s = &S[i]; return !s->stacked && C[i].level > level && (s->active ? !s->waiting : s->pending > 0); }

/* now(): the number of the last tick that is due, also when its handler still waits; one of this very instant counts or not */
static int ticks_due(int tick) {
    long t = now - g.offset[tick];
    if (t > 0 && t % C[tick].T == 0 && mix(g.all ^ (uint64_t)now * 53) & 1) t--;
    return t < 0 ? -1 : (int)(t / C[tick].T);
}

static void dispatch(void) {
    for (;;) {
        int level = system_level(), best = -1; long since = 0;
        for (int i = 0; i < N; i++) if (can_run(i, level)) {
            long t = S[i].active ? S[i].came_back : S[i].queue[0].ready;                                     /* of one level: the oldest first, or any */
            int first = g.all >> 3 & 1 ? t < since : (int)(mix(g.all ^ (uint64_t)now * 31 ^ (uint64_t)i * 977) & 1);
            if (best < 0 || C[i].level > C[best].level || (C[i].level == C[best].level && first)) best = i, since = t;
        }
        if (best < 0) return;
        State *s = &S[best];
        if (!s->active) {
            s->now = s->queue[0];
            for (int k = 1; k < s->pending; k++) s->queue[k - 1] = s->queue[k];
            s->pending--, s->active = 1, s->r = g.release[best][s->releases++ % DRAWS];
            write_script(best);
            if (s->kind == LINE) s->open = 0, s->edge = NEVER, s->opens = ticks_due(C[best].line) + part(C[best].T, C[C[best].line].T) + 1;      /* the entry closes the line (10.5) */
            for (int h = 0; h < N; h++) for (int k = 0; k < C[h].causes; k++) if (C[h].cause[k][0] == best) {
                S[h].may[k] = C[h].cause[k][1], S[h].style = below(&s->r, 6), S[h].patience = now + below(&s->r, 16), asked = 1;
            }
            SAY("%s starts", C[best].name);
        } else SAY("%s comes back", C[best].name);
        s->stacked = 1, stack[depth++] = best;
    }
}

/* the tick handler has come to its work: it counts, releases what is due, opens lines, lets starts go, changes the mode */
static void tick(int me) {
    ticks++;
    if (wish != mode) {
        int busy = 0;
        for (int i = 0; i < N; i++) if (stopped(i, wish) && (S[i].active || S[i].pending)) busy = 1;
        if (!busy) { mode = wish; SAY("mode %d", mode); }
    }
    for (int i = 0; i < N; i++) if ((S[i].waiting || S[i].waiting_in) && S[i].ends_at && S[i].ends_at <= S[me].now.due) {    /* it is ready at once */
        S[i].until = now, S[i].ends_at = 0;
        if (S[i].waiting) S[i].waiting = 0, S[i].came_back = now;
    }
    for (int i = 0; i < N; i++) {
        State *s = &S[i]; int off = stopped(i, mode) || stopped(i, wish); long due = S[me].now.due;
        if (s->kind == LINE && C[i].line == me && !s->open && !s->active && !s->pending && !off && ticks >= s->opens) s->open = 1, s->edge = now + (often(&s->r, 70) ? 0 : below(&s->r, C[i].T + 1));
        if (off) s->latched = 0;                                                                             /* what came for a stopped context is forgotten (10b.3) */
        if (C[i].starter != me || off) continue;
        int now_due = s->kind == BEAT ? ticks % (C[i].T / C[me].T) == s->drawn && mix(g.all ^ (uint64_t)ticks * 77 ^ (uint64_t)i) % 9 : s->kind == HELD && s->latched && due >= s->last + C[i].T;
        if (now_due) s->latched = 0, s->last = due, ready(i, due, tied(i) ? S[me].now.since : now);        /* a start that waited is due at the tick that gives it */
    }
}

/* A limit is counted in ticks: the last tick that is due within the wait ends it, but only when its handler gets to run. */
static void begin_wait(int i, int length) {
    State *s = &S[i];
    s->until = now + length, s->ends_at = 0;
    if (tick_row < 0 || (g.all >> 9 & 1) || system_level() >= C[tick_row].level || C[i].level >= C[tick_row].level) return;
    long since = now + length - C[tick_row].J - g.offset[tick_row], due = g.offset[tick_row] + since / C[tick_row].T * C[tick_row].T;
    if (since >= 0 && due > now) s->ends_at = due, s->until = NEVER;
}

/* one step that takes no time; 0 when the context needs time or waits inside its transaction */
static int advance(int i) {
    State *s = &S[i];
    if (s->waiting_in) { if (s->until > now) return 0; s->waiting_in = 0; SAY("%s goes on in its transaction", C[i].name); }
    if (s->left) return 0;
    Step *p = &s->step[s->at++];
    switch (p->what) {
    case RUN: s->left = p->a; break;
    case OPEN: s->ceiling[s->ceilings++] = masks ? TOP : p->a; SAY("%s opens a section, ceiling %d", C[i].name, masks ? TOP : p->a); break;
    case CLOSE: s->ceilings--; SAY("%s closes its section", C[i].name); break;
    case TAKE: s->ceiling[s->ceilings++] = p->a; s->taken[p->b] = now; SAY("%s begins transaction %d, ceiling %d", C[i].name, p->b, p->a); break;
    case GIVE: {
        long d = now - s->taken[p->b];
        s->ceilings--;
        if (d > worst_w[i][p->b]) worst_w[i][p->b] = d;
        SAY("%s ends transaction %d after %ld", C[i].name, p->b, d);
        break; }
    case WAIT: begin_wait(i, p->a); s->waiting = 1; leave(i); SAY("%s waits %d", C[i].name, p->a); break;
    case WAIT_IN: begin_wait(i, p->a); s->waiting_in = 1; SAY("%s waits %d in its transaction", C[i].name, p->a); break;
    case SIGNAL: SAY("%s signals %s", C[i].name, C[p->a].name); if (!stopped(p->a, mode) && !stopped(p->a, wish)) ready(p->a, s->now.due, tied(p->a) ? s->now.since : now); break;
    case TICK: tick(i); break;
    default: finish(i);
    }
    return 1;
}
/* what follows the last unit of some work belongs to the same instant: nothing that comes now is before it */
static void close_up(int i) {
    State *s = &S[i];
    while (s->stacked && stack[depth - 1] == i && !s->left && !s->waiting_in) {
        int what = s->step[s->at].what;
        if (what == RUN || what == OPEN || what == TAKE || what == WAIT || what == WAIT_IN) return;
        advance(i);
        if (what == END) return;
    }
}

static void interrupts(int i) {                                                                              /* of a driver: asked for by its causes, at most n in any T */
    Context *c = &C[i]; State *s = &S[i];
    uint64_t r = mix(g.all ^ (uint64_t)(now * 7919 + i * 131));
    for (int k = 0; k < 9 && s->coming < QUEUE; k++) {
        int open = 0, from = -1;
        for (int m = 0; m < c->causes; m++) if (s->may[m] > 0) open += s->may[m], from = m;
        if (!open && !s->behind && !c->unbound) return;
        if (s->style == 1 && !often(&r, 50)) return;
        if (s->style == 2 && !often(&r, 15)) return;
        if (s->style == 3 && now < s->patience) return;
        if (s->style >= 4 && open && !often(&r, 8)) return;                                                  /* they come when the release has ended .. */
        if (s->style == 5 && !open && !often(&r, 12)) return;                                                /* .. and not soon */
        if (s->events >= c->n && s->event[(s->events - c->n) % QUEUE] + c->T > now) return;
        if (s->behind > 0 && (from < 0 || often(&r, 60))) s->behind--; else if (from >= 0) s->may[from]--; else if (!c->unbound) return;
        s->event[s->events++ % QUEUE] = now;
        s->soon[s->coming++] = (Release){now + (c->J <= 0 ? 0 : often(&r, 50) ? c->J : below(&r, c->J + 1)), 0, now};
    }
}
static void arrivals(int i) { State *s = &S[i]; for (int k = 0; k < s->coming; k++) if (s->soon[k].ready <= now) { ready(i, s->soon[k].due, now); s->soon[k--] = s->soon[--s->coming]; } }
static void settle(void) {
    for (int k = 0; k < 5000; k++) {
        dispatch();
        if (asked) { asked = 0; for (int i = 0; i < N; i++) if (S[i].kind == DRIVER) interrupts(i), arrivals(i); continue; }   /* what a release asks for can come at once */
        if (!depth || !advance(stack[depth - 1])) return;
    }
}

/* ---- what comes from outside ---------------------------------------------------------------------------------------------------- */
static void sources(int i) {                                                                                 /* at most n due in any T, each ready up to J later */
    Context *c = &C[i]; State *s = &S[i];
    while (s->next <= now && s->coming < QUEUE) {
        uint64_t r = mix(g.release[i][s->drawn++ % DRAWS] ^ 0x55);
        long due = s->next, late = c->J <= 0 ? 0 : often(&r, 40) ? c->J : often(&r, 60) ? 0 : below(&r, c->J + 1);
        if (!stopped(i, mode) && !stopped(i, wish)) s->soon[s->coming++] = (Release){due + late, 0, due};
        for (int k = 0; k < c->n - 1; k++) s->dues[k] = s->dues[k + 1];
        s->dues[c->n - 1] = due;
        s->next = s->dues[0] + c->T > due ? s->dues[0] + c->T : due;
        if (!c->is_tick && !often(&r, 82)) s->next += below(&r, c->T + 1);
    }
}
static void outside(void) {
    if (ticks >= 0 && mix(g.all ^ (uint64_t)now * 1299709) % 40 == 0 && (g.all >> 6 & 3) == 0) wish = !mode; /* somebody asks for the other mode */
    for (int i = 0; i < N; i++) {
        State *s = &S[i];
        if (s->kind == LOOP) { if (s->next <= now && !s->active && !s->pending) ready(i, now, now), s->next = NEVER; continue; }
        if (s->kind == SOURCE) sources(i);
        if (s->kind == DRIVER) interrupts(i);
        if (s->kind == LINE && s->open && s->edge <= now && !s->active && !s->pending) s->edge = NEVER, ready(i, now, now);
        if (s->kind == HELD && !s->latched && !stopped(i, mode) && !stopped(i, wish) && mix(g.all ^ (uint64_t)(now * 104729 + i)) % 100 < (g.all >> 8 & 1 ? 60 : 9)) {
            if (now >= s->last + C[i].T && !s->active && !s->pending) s->last = now, ready(i, now, now); else s->latched = 1;
        }
        arrivals(i);
    }
    for (int i = 0; i < N; i++) if (S[i].waiting && S[i].until <= now) S[i].waiting = 0, S[i].came_back = now;
}

static void run(void) {
    memset(S, 0, N * sizeof *S), memset(worst, 0, sizeof worst), memset(worst_w, 0, sizeof worst_w);
    depth = asleep = asked = mode = wish = 0, waking = -1, ticks = -1;
    for (int i = 0; i < N; i++) {
        Context *c = &C[i]; State *s = &S[i]; uint64_t r = mix(g.all ^ (uint64_t)i * 7 ^ 0x99);
        s->next = g.offset[i], s->r = r, s->last = -NEVER, s->edge = NEVER;
        for (int k = 0; k < 8; k++) s->dues[k] = -NEVER;
        s->kind = c->back ? LOOP : c->causes ? DRIVER : c->line >= 0 ? LINE : c->starter < 0 ? SOURCE : !c->T ? STARTED : c->T % C[c->starter].T == 0 && often(&r, 75) ? BEAT : HELD;
        if (s->kind == BEAT) s->drawn = below(&r, c->T / C[c->starter].T);
        if ((g.all >> 6 & 3) == 0 && !c->back && !c->is_tick && s->kind != STARTED && !c->causes) s->modes = 1 + below(&r, 3);
    }
    for (now = 0; now < horizon; now++) {
        if (!asleep && mix(g.all ^ (uint64_t)now) & 128) settle();                                           /* the processor is just quicker than what comes now, or not */
        outside();
        if (asleep) {                                                                                        /* its clock stands still: `idle` units until anything runs */
            int wanted = depth && S[stack[depth - 1]].waiting_in && S[stack[depth - 1]].until <= now;
            for (int i = 0, level = system_level(); i < N; i++) wanted |= can_run(i, level);
            if (waking < 0 && wanted) { uint64_t r = mix(g.all ^ (uint64_t)now * 31337); waking = often(&r, 75) ? idle : 1 + below(&r, idle); SAY("the core wakes"); }
            if (waking > 0) { waking--; continue; }
            if (waking < 0) continue;
            asleep = 0, waking = -1;
        }
        settle();
        if (!depth || S[stack[depth - 1]].waiting_in) { asleep = idle > 0; continue; }
        int i = stack[depth - 1];
        S[i].left--, now++, close_up(i), now--;
    }
    now = horizon;
    for (int i = 0; i < N; i++) if (!C[i].back) {                                                            /* what is still open and already longer than its number */
        State *s = &S[i]; Release *o = s->active ? &s->now : s->pending ? &s->queue[0] : NULL;
        if (o && now - o->since > C[i].bound[0] && now - o->since > worst[i][0]) worst[i][0] = now - o->since;
    }
}

/* ---- the search ----------------------------------------------------------------------------------------------------------------- */
static void new_genome(uint64_t *r) {
    for (int i = 0; i < N; i++) { for (int k = 0; k < DRAWS; k++) g.release[i][k] = draw(r); g.offset[i] = below(r, C[i].T > 0 && !C[i].back ? C[i].T + 1 : 20); }
    g.all = draw(r);
}
static void change(uint64_t *r) {
    for (int n = 1 + below(r, 3); n; n--) {
        int i = below(r, N);
        switch (below(r, 8)) {
        case 0: g.offset[i] = below(r, C[i].T > 0 && !C[i].back ? C[i].T + 1 : 20); break;
        case 1: case 2: g.offset[i] += below(r, 7) - 3; if (g.offset[i] < 0) g.offset[i] = 0; break;
        case 3: g.all = (g.all & 1023) | (draw(r) & ~1023ull); break;                                        /* keeps the kind of the run */
        case 4: if (often(r, 25)) g.all = draw(r); break;
        default: g.release[i][below(r, 12)] = draw(r);
        }
    }
}
static int number(void) { int x; if (scanf("%d", &x) != 1) { fprintf(stderr, "bad input\n"); exit(2); } return x; }
static int read_program(int *id) {
    if (scanf(" P %d %d %d %d %d", id, &horizon, &idle, &masks, &N) != 5) return 0;
    if (N > CONTEXTS) { fprintf(stderr, "too many contexts\n"); exit(2); }
    memset(C, 0, sizeof C);
    for (int i = 0; i < N; i++) {
        Context *c = &C[i];
        if (scanf(" %15s", c->name) != 1) exit(2);
        c->back = number(), c->level = number(), c->C = number(), c->T = number(), c->J = number(), c->n = number(), c->q = number(), c->known = number();
        c->starter = number(), c->line = number(), c->bound[0] = number(), c->bound[1] = number();
        c->causes = number(); for (int k = 0; k < c->causes; k++) c->cause[k][0] = number(), c->cause[k][1] = number();
        c->waits = number(); for (int k = 0; k < c->waits; k++) c->wait[k] = number();
        c->sections = number(); for (int k = 0; k < c->sections; k++) c->section[k][0] = number(), c->section[k][1] = number();
        c->transactions = number(); for (int k = 0; k < c->transactions; k++) c->t[k] = (Transaction){number(), number(), number(), number(), number()};
    }
    tick_row = -1;
    for (int i = 0; i < N; i++) {
        int t = C[i].line >= 0 ? C[i].line : C[i].T && !C[i].back ? C[i].starter : -1;
        if (t >= 0) C[t].is_tick = 1, tick_row = t;
        for (int k = 0; k < C[i].causes; k++) if (!C[C[i].cause[k][0]].known) C[i].unbound = 1;
    }
    return 1;
}
int main(int n, char **a) {
    static struct { int kind, i, k, bound; long most; Genome best; } want[CONTEXTS * 8];
    if (n != 3 && n != 7) { fprintf(stderr, "usage: response_times_attack <random runs> <changed runs> [<program> <kind> <context> <k>]  < programs\n"); return 2; }
    int runs = atoi(a[1]), changes = atoi(a[2]), id, only = n > 6 ? atoi(a[3]) : -1;
    long numbers = 0, reached = 0, near = 0, over = 0;
    while (read_program(&id)) {
        int wanted = 0; uint64_t r = mix((uint64_t)id * 1000003 + 7);
        if (only >= 0 && id != only) continue;
        for (int i = 0; i < N; i++) {
            for (int kind = 0; kind < 2; kind++) if (C[i].bound[kind] > 0) {
                want[wanted].kind = kind, want[wanted].i = i, want[wanted].k = 0, want[wanted++].bound = C[i].bound[kind];
            }
            for (int k = 0; k < C[i].transactions; k++) if (C[i].t[k].bound > 0) want[wanted].kind = 2, want[wanted].i = i, want[wanted].k = k, want[wanted++].bound = C[i].t[k].bound;
        }
        for (int w = 0; w < wanted; w++) want[w].most = -1;
        for (int m = 0; m < runs + changes * wanted; m++) {                                                  /* first at random, then around the best run of each number */
            if (m < runs) new_genome(&r);
            else { int w = (m - runs) / changes; if (want[w].most > want[w].bound) continue; g = want[w].best; change(&r); }
            run();
            for (int w = 0; w < wanted; w++) {
                long v = want[w].kind == 2 ? worst_w[want[w].i][want[w].k] : worst[want[w].i][want[w].kind];
                if (v >= want[w].most) want[w].most = v, want[w].best = g;
            }
        }
        for (int w = 0; w < wanted; w++) {
            static const char *kind[] = {"R", "J+R", "W"};
            numbers++, reached += want[w].most == want[w].bound, near += want[w].most * 10 >= want[w].bound * 9L;
            if (want[w].most > want[w].bound) over++, printf("OVER %d %s %s %d: %ld, its number is %d\n", id, kind[want[w].kind], C[want[w].i].name, want[w].k, want[w].most, want[w].bound);
            if (only >= 0 && want[w].kind == atoi(a[4]) && want[w].i == atoi(a[5]) && want[w].k == atoi(a[6])) {
                g = want[w].best, trace = 1, run(), trace = 0;
                printf("%s of %s: %ld, its number is %d\n", kind[want[w].kind], C[want[w].i].name, want[w].most, want[w].bound);
            }
        }
    }
    printf("numbers %ld, reached %ld, within a tenth %ld, over %ld\n", numbers, reached, near, over);
    return over ? 1 : 0;
}
