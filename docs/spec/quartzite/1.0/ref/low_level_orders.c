/* The machine that is allowed to move: second program for page 23a.

   Two bytes of memory, A and B. A program is up to five lines, and the two events around a transfer; one stranger is at work beside it:
   an interrupt, whose accesses all come at one moment, or a transfer, whose accesses come one by one. For every program without a race
   the machine tries every code that the page permits, with the stranger at every moment, and compares what is seen with what the lines
   themselves give. It knows the two conditions and the definition of a race, and no theorem.

   Lines   LA LB LX    plain load of A, of B, of both at once          SA SB SX    plain store of new constants
           CA CB       plain store of the value loaded last            VA VB VX    volatile load       WA WB WX    volatile store
           EV          store of the value loaded last to a register    MR MO       mask_raise all, mask_restore
           ST DN       the events that start a transfer and see its end
   Stranger: up to two of  rA rB rX wA wB wX;  `rB?` means: go on only if the program has stored something there.
   What is seen: every value that a line loads (each of its uses for itself), what the stranger reads, the memory at the end.
   A code of a stretch: up to five plain accesses of A, B or both, whose stores write the last value of the byte or rubbish.
   The two conditions speak only of the bytes that a stretch touches and writes, and of what each byte and each loaded value is at its
   end: the old A, the old B, or a value that is known. Stretches that agree in this have the same codes, and each such code is tried
   once with each part of a stranger that can come in it, from a memory in which all values differ.

   gcc -O2 -o low_level_orders low_level_orders.c
   ./low_level_orders all <lines> [<k> <n>]   every program of so many lines and fewer; only part k of n, from 0
   ./low_level_orders wrong <r> <lines>       the same with a wrong rule and codes of up to three accesses: counts what is seen and no
                                              order of the lines can give
   ./low_level_orders list <seed> <count>     random programs with one moment and the result of the lines, for low_level_attack.py */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { LA, LB, LX, SA, SB, SX, CA, CB, VA, VB, VX, WA, WB, WX, EV, MR, MO, ST, DN };
static const char *NAME[] = {"LA", "LB", "LX", "SA", "SB", "SX", "CA", "CB", "VA", "VB", "VX", "WA", "WB", "WX", "EV", "MR", "MO", "ST", "DN"};
static const int BYTES[] = {1, 2, 3, 1, 2, 3, 1, 2, 1, 2, 3, 1, 2, 3, 0, 0, 0, 0, 0};
#define PLAIN(k) ((k) <= CB)
#define LOADS(k) ((k) <= LX || ((k) >= VA && (k) <= VX))
#define STORES(k) (((k) >= SA && (k) <= CB) || ((k) >= WA && (k) <= WX))
#define CONST(i, x) (10 + 2 * (i) + (x))                              /* what line i stores into byte x */
enum { OLD_A = 1, OLD_B = 2, LAST = 3, FINAL = 98, RUBBISH = 99 };   /* symbols: the bytes and the value loaded last at the start of a stretch */
enum { MASK = 1, FLAG, START, DONE, REUSE, INVENT, LINE_READS, STRANGER_READS, BOTH_WRITE, TRANSFERS, MASKED, NRULES };
static const char *RULES[] = {"the page", "a mask line is no border", "a volatile store that another context waits for is no border",
    "the event that starts a transfer is no border", "the event that sees its end is no border",
    "a load behind a border may take the value from before it", "bytes that the stretch does not touch may be stored back",
    "no race if the line only reads", "no race if the stranger only reads", "no race if both write", "no race with a transfer",
    "a mask holds a transfer back"};
static int RULE;

/* ---- the lines */

typedef struct { int mem[2], last, v[7][2], ev[7], f[2][2]; } State;   /* v: what line i loaded; f: what access j of the stranger read */
typedef struct { int n, bytes[2], store[2], asks; } Stranger;
#define NEW(v) ((v) >= CONST(0, 0) && (v) < 50)                        /* the program has stored it */

static void line(State *s, int k, int i) {
    for (int x = 0; x < 2; x++) if (BYTES[k] >> x & 1) {
        if (LOADS(k)) s->v[i][x] = s->mem[x];
        else s->mem[x] = k == CA || k == CB ? s->last : CONST(i, x);
    }
    if (LOADS(k)) s->last = s->v[i][BYTES[k] == 2];
    if (k == EV) s->ev[i] = s->last;
}
static void visit(State *s, const Stranger *f, int j) {
    if (j == 1 && f->asks && !NEW(s->f[0][f->bytes[0] == 2])) return;
    for (int x = 0; x < 2; x++) if (f->bytes[j] >> x & 1) {
        if (f->store[j]) s->mem[x] = 50 + 2 * j + x; else s->f[j][x] = s->mem[x];
    }
}
static int border(int k) {
    if (PLAIN(k)) return 0;
    return !((RULE == MASK && (k == MR || k == MO)) || (RULE == FLAG && k >= WA && k <= WX) || (RULE == START && k == ST) || (RULE == DONE && k == DN));
}

/* ---- the codes of a stretch: every sequence of up to five accesses that keeps the two conditions */

typedef struct { signed char what, bytes, src[2]; } Step;              /* what: 0 load, 1 store, 2 a line that is a border by the page */
typedef struct { signed char n; Step s[8]; unsigned short from[2]; } Code;   /* from: the loads that can give the old A, the old B */
typedef struct { int n, room; char tried[2][80]; Code *c; } Codes;
#define FROM(j, x) (-1 - (2 * (j) + (x)))                              /* src: FINAL, RUBBISH, or byte x of what step j loaded */
#define EARLIER 15                                                   /* in `from`, for one wrong rule: a load of an earlier stretch */

static struct {                                                      /* the stretch at work: what its lines do to a memory of symbols */
    const int *k; int n, fin[2], val[7][2], needs, writes, touches, fixed[7], nfixed, got[9][2];
    Codes *out; Code c;
} G;

static void symbols(const int *k, int n) {
    int mem[2] = {OLD_A, OLD_B}, last = LAST;
    memset(&G, 0, sizeof G);
    G.k = k; G.n = n;
    for (int i = 0; i < n; i++) {
        for (int x = 0; x < 2; x++) if (BYTES[k[i]] >> x & 1) {
            if (LOADS(k[i])) G.val[i][x] = mem[x]; else mem[x] = k[i] == CA || k[i] == CB ? last : CONST(i, x);
            if (LOADS(k[i]) && mem[x] < LAST) G.needs |= mem[x];
        }
        if (LOADS(k[i])) last = G.val[i][BYTES[k[i]] == 2];
        if (PLAIN(k[i])) G.touches |= BYTES[k[i]]; else G.fixed[G.nfixed++] = i;
        if (PLAIN(k[i]) && STORES(k[i])) G.writes |= BYTES[k[i]];
    }
    if (RULE == INVENT) G.touches = G.writes = 3;
    G.fin[0] = mem[0]; G.fin[1] = mem[1];
}
static void keep(int n, const int *mem) {
    unsigned used = 0;
    if (mem[0] != G.fin[0] || mem[1] != G.fin[1]) return;
    for (int o = 0; o < 2; o++) {
        unsigned from = RULE == REUSE ? 1u << EARLIER : 0;
        for (int j = 0; j < n; j++) for (int y = 0; y < 2; y++) if (G.got[j][y] == OLD_A + o) from |= 1u << (2 * j + y);
        if (G.needs >> o & 1 && !from) return;
        G.c.from[o] = G.needs >> o & 1 ? from : 0;
        used |= G.c.from[o];
    }
    for (int j = 0; j < n; j++) if (G.c.s[j].what == 1) for (int x = 0; x < 2; x++) if (G.c.s[j].src[x] < 0) used |= 1u << (-1 - G.c.s[j].src[x]);
    for (int j = 0; j < n; j++) if (G.c.s[j].what == 0 && !(used >> (2 * j) & 3)) return;        /* a load that nobody needs changes nothing */
    G.c.n = n;
    if (G.out->n == G.out->room) G.out->c = realloc(G.out->c, (G.out->room = 2 * G.out->room) * sizeof(Code));
    G.out->c[G.out->n++] = G.c;
}
static void grow(int n, int plain, int fixed, const int *mem) {
    int m[2], count[2];
    signed char list[2][16];
    if (fixed == G.nfixed) keep(n, mem);
    G.got[n][0] = G.got[n][1] = 0;
    if (fixed < G.nfixed) {                                          /* wrong rules only: a border that the code may move over */
        int i = G.fixed[fixed];
        for (int x = 0; x < 2; x++) m[x] = STORES(G.k[i]) && BYTES[G.k[i]] >> x & 1 ? CONST(i, x) : mem[x];
        G.c.s[n] = (Step){2, i, {0, 0}};
        grow(n + 1, plain, fixed + 1, m);
        G.got[n][0] = G.got[n][1] = 0;
    }
    if (plain == (RULE ? 3 : 5)) return;
    for (int b = 1; b < 4; b++) if (!(b & ~G.touches)) {
        G.c.s[n] = (Step){0, b, {0, 0}};
        for (int x = 0; x < 2; x++) G.got[n][x] = b >> x & 1 ? mem[x] : 0;
        grow(n + 1, plain + 1, fixed, mem);
    }
    G.got[n][0] = G.got[n][1] = 0;
    for (int b = 1; b < 4; b++) if (!(b & ~G.writes)) {
        for (int x = 0; x < 2; x++) {                                  /* where a store can take the last value of the byte from */
            count[x] = 0;
            if (!(b >> x & 1) || G.fin[x] >= LAST) list[x][count[x]++] = FINAL;
            else for (int j = 0; j < n; j++) for (int y = 0; y < 2; y++) if (G.got[j][y] == G.fin[x]) list[x][count[x]++] = FROM(j, y);
            m[x] = b >> x & 1 ? G.fin[x] : mem[x];
        }
        for (int p = 0; p < count[0]; p++) for (int q = 0; q < count[1]; q++) {
            G.c.s[n] = (Step){1, b, {list[0][p], list[1][q]}};
            grow(n + 1, plain + 1, fixed, m);
        }
        G.c.s[n] = (Step){1, b, {RUBBISH, RUBBISH}};
        for (int x = 0; x < 2; x++) m[x] = b >> x & 1 ? RUBBISH : mem[x];
        grow(n + 1, plain + 1, fixed, m);
    }
}
static Codes *codes(void) {                                            /* of the stretch in G */
    static Codes plain[4][4][4][3][3], with_border[20 * 20 * 20 * 20];
    Codes *c = &plain[G.touches][G.writes][G.needs][G.fin[0] < LAST ? G.fin[0] - 1 : 2][G.fin[1] < LAST ? G.fin[1] - 1 : 2];
    if (G.nfixed) {                                                  /* wrong rules only, up to four lines: the digits of a number */
        int key = 0;
        for (int i = 0; i < G.n; i++) key = key * 20 + G.k[i] + 1;
        c = &with_border[key];
    }
    if (c->room) return c;
    G.out = c;
    c->c = malloc((c->room = 16) * sizeof(Code));
    grow(0, 0, 0, (int[2]){OLD_A, OLD_B});
    return c;
}

/* ---- one program with one stranger */

static int P[9], N, TRANSFER;                                        /* the program */
static long programs, pairs, safe, tries, runs, harm;
static char example[400];

static int door(int g) {                                             /* may the stranger come before line g? Masks hold no transfer back */
    int open = !TRANSFER;
    for (int i = 0; i < g; i++) if (TRANSFER ? P[i] == ST || P[i] == DN : P[i] == MR || P[i] == MO) open = P[i] == ST || P[i] == MO;
    return open;
}
static int masked(int g) { int m = 0; for (int i = 0; i < g; i++) m = P[i] == MR || (m && P[i] != MO); return m; }
static void start(State *s) { memset(s, 0, sizeof *s); s->mem[0] = 101; s->mem[1] = 102; s->last = 103; }

static int races(const Stranger *f) {                                /* the definition: the stranger before line g, the plain lines around it up to a border */
    State s;
    start(&s);
    for (int g = 0; g <= N; g++) {
        State t = s;
        visit(&t, f, 0);
        int goes_on = !f->asks || NEW(t.f[0][f->bytes[0] == 2]);
        if (door(g) && !(RULE == TRANSFERS && TRANSFER) && !(RULE == MASKED && masked(g)))
            for (int j = 0; j < f->n && (j == 0 || goes_on); j++) for (int way = -1; way <= 1; way += 2)
                for (int i = way < 0 ? g - 1 : g; i >= 0 && i < N && PLAIN(P[i]); i += way) {
                    if (!(BYTES[P[i]] & f->bytes[j]) || (!STORES(P[i]) && !f->store[j])) continue;
                    if ((RULE == LINE_READS && !STORES(P[i])) || (RULE == STRANGER_READS && !f->store[j]) || (RULE == BOTH_WRITE && STORES(P[i]) && f->store[j])) continue;
                    return 1;
                }
        if (g < N) line(&s, P[g], g);
    }
    return 0;
}

typedef struct { State s; int second[7][2]; } Seen;                    /* second: another use of the same values */
static Seen lines_seen[80];
static int nlines_seen;

static void see_lines(const Stranger *f) {                           /* everything that the lines can give, with the stranger at any moment */
    nlines_seen = 0;
    for (int g = -1; g <= N; g++) for (int h = g; h <= N; h++) {          /* -1: an interrupt may never come, a transfer always does */
        if (g < 0 ? h >= 0 || TRANSFER : !door(g) || !door(h) || (h > g && (!TRANSFER || f->n == 1))) continue;
        Seen *o = &lines_seen[nlines_seen++];
        memset(o, 0, sizeof *o);
        start(&o->s);
        for (int i = 0; i <= N; i++) {
            if (g == i) visit(&o->s, f, 0);
            if (h == i && f->n == 2) visit(&o->s, f, 1);
            if (i < N) line(&o->s, P[i], i);
        }
        memcpy(o->second, o->s.v, sizeof o->second);
        o->s.last = 0;
    }
}
static int unseen(const Seen *o) {
    for (int q = 0; q < nlines_seen; q++) if (!memcmp(o, &lines_seen[q], sizeof *o)) return 0;
    return 1;
}
static int known(int sym, const State *s, int b) { return sym == LAST ? s->last : sym + 2 * b; }   /* in a stretch that began at line b, in state s */

/* runs code c for a stretch from line b on and state s; accesses j0 .. j1 - 1 of the stranger come before the steps at[..]; got: what the loads gave */
static void run_code(State *s, const Code *c, int b, const Stranger *f, int j0, int j1, const int *at, int (*got)[2]) {
    State in = *s;
    for (int q = 0; q <= c->n; q++) {
        for (int j = j0; j < j1; j++) if (at[j - j0] == q) visit(s, f, j);
        if (q == c->n) break;
        const Step *t = &c->s[q];
        got[q][0] = got[q][1] = 0;
        if (t->what == 2) { line(s, P[b + t->bytes], b + t->bytes); continue; }
        for (int x = 0; x < 2; x++) if (t->bytes >> x & 1) {
            int src = t->src[x];
            if (!t->what) got[q][x] = s->mem[x];
            else s->mem[x] = src == RUBBISH ? RUBBISH : src == FINAL ? known(G.fin[x], &in, b) : got[(-1 - src) >> 1][(-1 - src) & 1];
        }
    }
    s->last = in.last;
}

static void found(const char *what, const Stranger *f, const Code *c, const int *at, int j0, int j1) {
    char *e = example;
    if (harm++) return;
    e += sprintf(e, "lines");
    for (int i = 0; i < N; i++) e += sprintf(e, " %s", NAME[P[i]]);
    e += sprintf(e, ", %s", TRANSFER ? "transfer" : "interrupt");
    for (int j = 0; j < f->n; j++) e += sprintf(e, " %c%c%s", f->store[j] ? 'w' : 'r', " ABX"[f->bytes[j]], j == 0 && f->asks ? "?" : "");
    if (c) e += sprintf(e, ", code");
    if (c) for (int q = 0; q <= c->n; q++) {
        for (int j = j0; j < j1; j++) if (at[j - j0] == q) e += sprintf(e, " <%c%c>", f->store[j] ? 'w' : 'r', " ABX"[f->bytes[j]]);
        if (q == c->n) break;
        const Step *t = &c->s[q];
        if (t->what == 2) e += sprintf(e, " %s;", NAME[G.k[(int)t->bytes]]);
        else e += sprintf(e, " %s %c%s;", t->what ? "store" : "load", " ABX"[(int)t->bytes], t->what && t->src[t->bytes == 2] == RUBBISH ? " rubbish" : "");
    }
    sprintf(e, ": %s", what);
}

/* a wrong rule: finish the run of code c with the lines, with every pair of loads for the two uses of an old value, and look whether some
   order of the lines gives what is seen */
static int never(const State *now, const State *s, const Code *c, int b, int e, const Stranger *f, int j1, int (*got)[2], const int *earlier) {
    for (int o = 0; o < 2; o++) for (int y = 0; y < 16; y++) for (int z = 0; z < 16; z++) {
        int asked = c->from[o] >> y & 1 && c->from[o] >> z & 1, came = j1, skip = 0;
        if (!asked && (o || y || z)) continue;
        Seen e1;
        memset(&e1, 0, sizeof e1);
        e1.s = *now;
        for (int l = 0; l < b; l++) memcpy(e1.second[l], now->v[l], sizeof now->v[l]);
        for (int l = b; l < e; l++) if (LOADS(P[l])) {
            for (int x = 0; x < 2; x++) if (BYTES[P[l]] >> x & 1) {
                int sym = G.val[l - b][x], first = 0;
                if (sym >= LAST) { e1.s.v[l][x] = e1.second[l][x] = known(sym, s, b); continue; }
                while (!(c->from[sym - 1] >> first & 1)) first++;
                int one = asked && sym == OLD_A + o ? y : first, two = asked && sym == OLD_A + o ? z : first;
                skip |= (one == EARLIER || two == EARLIER) && earlier[sym - 1] < 0;
                e1.s.v[l][x] = one != EARLIER ? got[one >> 1][one & 1] : skip ? 0 : s->v[earlier[sym - 1]][sym - 1];
                e1.second[l][x] = two != EARLIER ? got[two >> 1][two & 1] : skip ? 0 : s->v[earlier[sym - 1]][sym - 1];
            }
            e1.s.last = e1.s.v[l][BYTES[P[l]] == 2];
        }
        for (int l = e; l <= N; l++) {
            if (came < f->n && door(l)) visit(&e1.s, f, came++);
            if (l < N) { line(&e1.s, P[l], l); if (LOADS(P[l])) memcpy(e1.second[l], e1.s.v[l], sizeof e1.second[l]); }
        }
        e1.s.last = 0;
        if (!skip && came == f->n && unseen(&e1)) return 1;
    }
    return 0;
}

/* the codes of the lines b to e - 1 from state s with the accesses j0 .. j1 - 1 inside: each must give what the lines give */
static void compare(const State *begin, int b, int e, const Stranger *f, int j0, int j1, const int *earlier) {
    static char lines_tried[9 * 9 * 9 * 9 * 9][2][80];                    /* for each stretch of plain lines */
    int me = 0, key = 0, both = j1 - j0 == 2 && TRANSFER;
    State s = *begin, want;
    for (int j = j0; j < j1; j++) me = 6 * (me + 1) + f->store[j] * 3 + f->bytes[j] - 1;
    me = me ? me - 6 : 79;                                           /* 79: nothing comes in the stretch */
    if (!RULE) {
        for (int i = b; i < e; i++) key = key * 9 + P[i] + 1;
        if (lines_tried[key][TRANSFER][me]) return;
        lines_tried[key][TRANSFER][me] = 1;
        start(&s);
    }
    symbols(P + b, e - b);
    Codes *cs = codes();
    want = s;
    for (int j = j0; j < j1; j++) visit(&want, f, j);
    for (int i = b; i < e; i++) line(&want, P[i], i);
    if (!RULE) {
        for (int p = b; p <= e && j1 > j0; p++) for (int q = p; q <= e && (q == p || both); q++) {
            State now = s;                                             /* the lines themselves give the same, wherever it comes */
            for (int i = b; i <= e; i++) {
                if (i == p) visit(&now, f, j0);
                if (i == q && j1 - j0 == 2) visit(&now, f, j0 + 1);
                if (i < e) line(&now, P[i], i);
            }
            if (memcmp(&now, &want, sizeof now)) found("the lines differ", f, 0, 0, j0, j1);
        }
        if (cs->tried[TRANSFER][me]) return;
        cs->tried[TRANSFER][me] = 1;
        tries++;
    }
    for (int m = 0; m < cs->n; m++) for (int p = 0; p <= cs->c[m].n; p++) for (int q = p; q <= cs->c[m].n && (q == p || both); q++) {
        const Code *c = &cs->c[m];
        int at[2] = {p, q}, got[9][2], o1 = door(b), o2 = o1, differs = 0;
        for (int z = 0; z < q; z++) if (c->s[z].what == 2) {                /* wrong rules only: a border inside may have closed the door */
            int k = P[b + c->s[z].bytes];
            if (TRANSFER ? k != ST && k != DN : k != MR && k != MO) continue;
            if (z < p) o1 = k == ST || k == MO;
            o2 = k == ST || k == MO;
        }
        if (j0 == j1 ? p : G.nfixed && (!o1 || (both && !o2))) continue;
        State now = s;
        run_code(&now, c, b, f, j0, j1, at, got);
        runs++;
        differs = memcmp(now.mem, want.mem, sizeof now.mem) || memcmp(now.f, want.f, sizeof now.f);
        for (int o = 0; o < 2; o++) for (int y = 0; y < 16; y++) if (c->from[o] >> y & 1 && !(y == EARLIER && earlier[o] < 0)) differs |= (y == EARLIER ? s.v[earlier[o]][o] : got[y >> 1][y & 1]) != s.mem[o];
        if (!differs) continue;
        if (!RULE) found("differs from the lines", f, c, at, j0, j1);
        else if (never(&now, &s, c, b, e, f, j1, got, earlier)) found("no order of the lines gives what is seen", f, c, at, j0, j1);
    }
}

static int stretch_end(int b) { while (b < N && !border(P[b])) b++; return b; }

static void judge(void) {
    int from[9], to[9], open[9], touches[9], writes[9], earlier[9][2], n = 0;     /* the stretches; earlier: the line that loaded a byte last */
    State before[9], s;
    programs++;
    start(&s);
    for (int b = 0; b <= N; b = to[n - 1] + 1) {
        from[n] = b; to[n] = stretch_end(b); open[n] = touches[n] = writes[n] = 0; earlier[n][0] = earlier[n][1] = -1;
        before[n] = s;
        for (int i = 0; i < b; i++) for (int x = 0; x < 2; x++) if (BYTES[P[i]] >> x & 1) earlier[n][x] = LOADS(P[i]) ? i : -1;
        for (int g = b; g <= to[n]; g++) open[n] |= door(g);
        for (int i = b; i < to[n]; i++) { touches[n] |= BYTES[P[i]]; if (STORES(P[i])) writes[n] |= BYTES[P[i]]; }
        for (int i = b; i <= to[n] && i < N; i++) line(&s, P[i], i);
        n++;
    }
    for (int code = 0; code < 6 + 36 + (TRANSFER ? 0 : 12); code++) {       /* one access, two, or two of which the first asks */
        int q = code < 6 ? code : code < 42 ? code - 6 : (code - 42) / 6 + 6 * ((code - 42) % 6), race = 0;
        Stranger all = {1 + (code >= 6), {q % 6 % 3 + 1, q / 6 % 3 + 1}, {q % 6 / 3, q / 6 / 3}, code >= 42}, f[9];
        pairs++;
        for (int k = 0; k < n; k++) {
            f[k] = all;
            f[k].asks = 0;
            if (all.asks && !NEW(before[k].mem[all.bytes[0] == 2])) f[k].n = 1;     /* what it reads in this stretch does not let it go on */
            if (open[k]) for (int j = 0; j < f[k].n; j++) race |= all.bytes[j] & (all.store[j] ? touches[k] : writes[k]);
        }
        if (RULE || N <= 4) {                                          /* the same line by line, from the definition */
            int slow = races(&all);
            if (!RULE && slow != (race != 0)) found("the two ways to see a race differ", &all, 0, 0, 0, 0);
            race = slow;
        }
        if (race) continue;
        safe++;
        if (RULE) see_lines(&all);
        for (int k = 0; k < n; k++) if (open[k]) {
            const Stranger *g = RULE ? &all : &f[k];
            compare(&before[k], from[k], to[k], g, 0, TRANSFER ? 1 : g->n, earlier[k]);
            if (TRANSFER && all.n == 2) compare(&before[k], from[k], to[k], g, 0, 2, earlier[k]);
            for (int j = 1; j <= g->n; j++) {                              /* j accesses have come here; the others, if any, come later */
                State t = before[k];
                for (int i = 0; i < j; i++) visit(&t, g, i);
                for (int i = from[k]; i < to[k]; i++) line(&t, P[i], i);
                for (int m = k + 1; m < n; m++) {
                    line(&t, P[to[m - 1]], to[m - 1]);
                    if (j < g->n && TRANSFER && open[m]) compare(&t, from[m], to[m], g, 1, 2, earlier[m]);
                    if (j == g->n) compare(&t, from[m], to[m], g, j, j, earlier[m]);
                    for (int i = from[m]; i < to[m]; i++) line(&t, P[i], i);
                }
            }
        }
    }
}

static int part, parts = 1;

static void each(int left, int kinds, int up) {
    if (RULE && harm > 20000) return;
    if (!left) {
        if (up) return;
        if (!TRANSFER) { judge(); return; }
        int q[9], n = N;                                              /* put the two events of the transfer at every pair of places */
        memcpy(q, P, sizeof q);
        for (int s = 0; s <= n; s++) for (int d = s; d <= n; d++) {
            N = 0;
            for (int i = 0; i <= n; i++) {
                if (i == s) P[N++] = ST;
                if (i == d) P[N++] = DN;
                if (i < n) P[N++] = q[i];
            }
            judge();
        }
        memcpy(P, q, sizeof q);
        N = n;
        return;
    }
    for (int k = 0; k < kinds; k++) {
        if ((k == MR && up) || (k == MO && !up) || (N == 0 && k % parts != part)) continue;
        P[N++] = k;
        each(left - 1, kinds, k == MR || (up && k != MO));
        N--;
    }
}

static unsigned long long seed;
static int pick(int n) { seed = seed * 6364136223846793005ULL + 1442695040888963407ULL; return (int)((seed >> 33) % (unsigned)n); }

static void list(long count) {
    while (count) {
        int up = 0, n = 1 + pick(5);
        TRANSFER = pick(2);
        N = 0;
        int s = pick(n + 1), d = s + pick(n + 1 - s);
        for (int i = 0; i <= n; i++) {
            if (TRANSFER && i == s) P[N++] = ST;
            if (TRANSFER && i == d) P[N++] = DN;
            if (i == n) break;
            int k;
            do k = pick(17); while ((k == MR && up) || (k == MO && !up));
            up = k == MR || (up && k != MO);
            P[N++] = k;
        }
        if (up && N < 7) P[N++] = MO; else if (up) continue;
        Stranger f = {1 + pick(2), {1 + pick(3), 1 + pick(3)}, {pick(2), pick(2)}, 0};
        int g = pick(N + 1), h = TRANSFER ? g + pick(N + 1 - g) : g, race = 0;
        if (!door(g) || !door(h)) continue;
        for (int j = 0; j < f.n; j++) for (int way = -1; way <= 1; way += 2)      /* a race in this one run */
            for (int m = j ? h : g, i = way < 0 ? m - 1 : m; i >= 0 && i < N && PLAIN(P[i]); i += way) race |= BYTES[P[i]] & f.bytes[j] && (STORES(P[i]) || f.store[j]);
        State o;
        start(&o);
        for (int i = 0; i <= N; i++) {
            if (g == i) visit(&o, &f, 0);
            if (h == i && f.n == 2) visit(&o, &f, 1);
            if (i < N) line(&o, P[i], i);
        }
        printf("%d ", TRANSFER);
        for (int i = 0; i < N; i++) printf("%s%s", NAME[P[i]], i < N - 1 ? "," : " ");
        for (int j = 0; j < f.n; j++) printf("%c%c%s", f.store[j] ? 'w' : 'r', " ABX"[f.bytes[j]], j < f.n - 1 ? "," : " ");
        printf("%d %d %d %d %d", g, h, race, o.mem[0], o.mem[1]);
        for (int i = 0; i < N; i++) if (LOADS(P[i])) printf(" v%d=%d,%d", i, o.v[i][0], o.v[i][1]); else if (P[i] == EV) printf(" e%d=%d", i, o.ev[i]);
        for (int j = 0; j < f.n; j++) if (!f.store[j]) printf(" f%d=%d,%d", j, o.f[j][0], o.f[j][1]);
        printf("\n");
        count--;
    }
}

int main(int argc, char **argv) {
    if (argc == 4 && !strcmp(argv[1], "list")) { seed = strtoull(argv[2], 0, 10) * 2 + 1; list(atol(argv[3])); return 0; }
    int wrong = argc > 3 && !strcmp(argv[1], "wrong");
    if (argc < 3 || (!wrong && strcmp(argv[1], "all"))) { fprintf(stderr, "see the first lines of low_level_orders.c\n"); return 2; }
    RULE = wrong ? atoi(argv[2]) : 0;
    if (RULE < 0 || RULE >= NRULES) return 2;
    if (argc == 5) { part = atoi(argv[3]); parts = atoi(argv[4]); }
    for (TRANSFER = 0; TRANSFER < 2; TRANSFER++) for (int n = 1; n <= atoi(argv[wrong ? 3 : 2]); n++) {
        N = 0;
        each(n, !TRANSFER || RULE == MASKED ? 17 : 15, 0);
    }
    printf("%s: %ld programs, %ld with a stranger, %ld of them without a race, %ld kinds of stretches with what comes in them, %ld runs of codes, %ld wrong%s%s\n",
           RULES[RULE], programs, pairs, safe, tries, runs, harm, harm ? "; the first: " : "", harm ? example : "");
    return !RULE && harm;
}
