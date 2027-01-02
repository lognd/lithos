/* Larger random programs for page 23a: three contexts, one above the other, and a transfer, all at work on four bytes of memory.

   Each context has up to eight lines: plain loads and stores of one, two or four bytes, some of them only if a loaded byte is odd (that
   is a branch), copies, volatile accesses, events of a register, mask_raise all and mask_restore. A random schedule says in which stretch
   of which context an interrupt or an access of the transfer comes; interrupts are interrupted themselves. The program then runs twice:
   first the lines, where all that comes in a stretch comes at its start; then a code of each stretch, where it comes anywhere in the
   same stretch. If the first run has no race, both must show the same. That is a little more than the page promises, which speaks of
   programs in which no run has a race; it is what the proof shows.

   A code is made from the lines by random changes: two steps change places, a step goes, comes twice, is split or joined, a value is
   taken from another load, rubbish is stored first. A change stays if the code keeps the two conditions; that is tried from many
   memories, with nobody else at work.

   gcc -O2 -o low_level_nest low_level_nest.c
   ./low_level_nest <seed> <programs> [border]    with `border` the machine forgets that mask lines are borders: it has to be caught */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { LOAD, STORE, VLOAD, VSTORE, EVENT, UP, DOWN };
#define BYTES 4
#define CONTEXTS 3
#define OUTER 100                                                    /* a value from line r - OUTER of an earlier stretch */
#define MOST 24
typedef struct { signed char what, mask, id, cond, cbyte, src[BYTES], sbyte[BYTES]; unsigned char konst[BYTES]; } Step;   /* cond, src: -1 none, else a load */
typedef struct { int n, next; Step s[MOST]; signed char out[2][8], outbyte[2][8][BYTES]; signed char outsrc[2][8][BYTES]; } Code;
typedef unsigned char Byte;

static unsigned long long seed;
static int pick(int n) { seed = seed * 6364136223846793005ULL + 1442695040888963407ULL; return (int)((seed >> 33) % (unsigned)n); }

static Step L[CONTEXTS][8];                                          /* the lines */
static int NL[CONTEXTS], FORGETS;
static struct { int bytes, store; Byte konst[BYTES]; } T[4];
static int NT;

/* ---- one stretch: lines b to e - 1 of context c as a code */

static void as_code(int c, int b, int e, Code *k) {
    memset(k, 0, sizeof *k);
    memset(k->outsrc, -1, sizeof k->outsrc);
    for (int i = b; i < e; i++) {
        Step s = L[c][i];
        s.id = i - b;
        for (int x = 0; x < BYTES; x++) if (s.src[x] >= 0) s.src[x] = s.src[x] >= b ? s.src[x] - b : s.src[x] + OUTER;
        if (s.cond >= 0) s.cond = s.cond >= b ? s.cond - b : s.cond + OUTER;
        if (s.what == LOAD) for (int u = 0; u < 2; u++) for (int x = 0; x < BYTES; x++) if (s.mask >> x & 1) { k->outsrc[u][i - b][x] = i - b; k->outbyte[u][i - b][x] = x; }
        k->s[k->n++] = s;
    }
    k->next = e - b;
}
typedef struct { Byte m[BYTES]; int touched, written; } Mem;

static Byte value(int ref, int x, Byte (*reg)[BYTES], Byte (*outer)[BYTES]) { return ref >= OUTER ? outer[ref - OUTER][x] : reg[ref][x]; }
static void step(const Step *s, Mem *m, Byte (*reg)[BYTES], Byte (*outer)[BYTES]) {
    int does = s->cond < 0 || (value(s->cond, s->cbyte, reg, outer) & 1);
    if (s->what == LOAD) memset(reg[s->id], 0, BYTES);
    if (!does) return;
    m->touched |= s->mask;
    if (s->what == STORE) m->written |= s->mask;
    for (int x = 0; x < BYTES; x++) if (s->mask >> x & 1) {
        if (s->what == LOAD) reg[s->id][x] = m->m[x];
        else m->m[x] = s->src[x] < 0 ? s->konst[x] : value(s->src[x], s->sbyte[x], reg, outer);
    }
}
/* the two conditions, from memories chosen at random */
static int keeps(const Code *a, const Code *b, int lines, int tries) {
    static Byte ra[128][BYTES], rb[128][BYTES], outer[8][BYTES];
    for (int t = 0; t < tries; t++) {
        Mem ma = {{0}, 0, 0}, mb;
        for (int x = 0; x < BYTES; x++) ma.m[x] = pick(256);
        for (int l = 0; l < 8; l++) for (int x = 0; x < BYTES; x++) outer[l][x] = pick(256);
        memset(ra, 0, sizeof ra); memset(rb, pick(256), sizeof rb);      /* a value that no load has given yet can be anything */
        mb = ma;
        for (int q = 0; q < a->n; q++) step(&a->s[q], &ma, ra, outer);
        for (int q = 0; q < b->n; q++) step(&b->s[q], &mb, rb, outer);
        if (memcmp(ma.m, mb.m, BYTES) || mb.touched & ~ma.touched || mb.written & ~ma.written) return 0;
        for (int u = 0; u < 2; u++) for (int l = 0; l < lines; l++) for (int x = 0; x < BYTES; x++) if (a->outsrc[0][l][x] >= 0)
            if (value(a->outsrc[0][l][x], a->outbyte[0][l][x], ra, outer) != value(b->outsrc[u][l][x], b->outbyte[u][l][x], rb, outer)) return 0;
    }
    return 1;
}
static void put(Code *k, int at, Step s) { memmove(k->s + at + 1, k->s + at, (k->n - at) * sizeof(Step)); k->s[at] = s; k->n++; }
static void drop(Code *k, int at) { memmove(k->s + at, k->s + at + 1, (k->n - at - 1) * sizeof(Step)); k->n--; }

static void change(Code *k, int lines) {
    int n = k->n, q = n ? pick(n) : 0;
    if (!n) return;
    switch (pick(8)) {
    case 0: case 1: if (q + 1 < n) { Step s = k->s[q]; k->s[q] = k->s[q + 1]; k->s[q + 1] = s; } break;
    case 2: drop(k, q); break;
    case 3: if (n < MOST - 1) { Step s = k->s[q]; if (s.what == LOAD) s.id = k->next++; put(k, pick(n + 1), s); } break;
    case 4: if (n < MOST - 1 && k->s[q].what == STORE) {
        Step s = k->s[q];
        for (int x = 0; x < BYTES; x++) { s.src[x] = -1; s.konst[x] = pick(256); }
        put(k, pick(q + 1), s);
    } break;
    case 5: {                                                          /* a value from another load */
        int j = pick(n), y = pick(BYTES), x = pick(BYTES), l = pick(lines), u = pick(2);
        if (k->s[j].what != LOAD) break;
        if (pick(2)) { if (k->outsrc[u][l][x] >= 0) { k->outsrc[u][l][x] = k->s[j].id; k->outbyte[u][l][x] = y; } }
        else if (k->s[q].what == STORE && k->s[q].src[x] >= 0) { k->s[q].src[x] = k->s[j].id; k->s[q].sbyte[x] = y; }
        else if (k->s[q].cond >= 0) { k->s[q].cond = k->s[j].id; k->s[q].cbyte = y; }
        break;
    }
    case 6: {                                                          /* split */
        Step s = k->s[q], t = s;
        int part = s.mask & (1 + pick(14));
        if (n == MOST - 1 || !part || part == s.mask) break;
        s.mask = part; t.mask &= ~part;
        if (s.what == LOAD) {
            t.id = k->next++;
            for (int u = 0; u < 2; u++) for (int l = 0; l < lines; l++) for (int x = 0; x < BYTES; x++)
                if (k->outsrc[u][l][x] == s.id && t.mask >> k->outbyte[u][l][x] & 1) k->outsrc[u][l][x] = t.id;
            for (int p = 0; p < n; p++) {
                for (int x = 0; x < BYTES; x++) if (k->s[p].what == STORE && k->s[p].src[x] == s.id && t.mask >> k->s[p].sbyte[x] & 1) k->s[p].src[x] = t.id;
                if (k->s[p].cond == s.id && t.mask >> k->s[p].cbyte & 1) k->s[p].cond = t.id;
            }
        }
        k->s[q] = s;
        put(k, q + 1, t);
        break;
    }
    case 7: if (q + 1 < n) {                                              /* join */
        Step *s = &k->s[q], *t = &k->s[q + 1];
        if (s->what != STORE || t->what != STORE || s->mask & t->mask || s->cond != t->cond || s->cbyte != t->cbyte) break;
        for (int x = 0; x < BYTES; x++) if (t->mask >> x & 1) { s->src[x] = t->src[x]; s->sbyte[x] = t->sbyte[x]; s->konst[x] = t->konst[x]; }
        s->mask |= t->mask;
        drop(k, q + 1);
    } break;
    }
}

/* ---- a run */

static struct { int what[4], n; } COMES[CONTEXTS][9];                    /* what comes in stretch s of context c: a context, or 10 for the next access of the transfer */
static Code CODES[CONTEXTS][9];
static int AT[CONTEXTS][9][4];                                        /* before which step it comes */
static struct { int plain_r, plain_w, other_r, other_w, busy; } NOW[CONTEXTS];
static Mem MEM;
static int RACE, LOG[600], NLOG, NEXT_T;

static void touch(int c, int mask, int store) {                          /* c: who touches the bytes, CONTEXTS: the transfer */
    for (int d = 0; d < CONTEXTS; d++) if (NOW[d].busy && d != c) { if (store) NOW[d].other_w |= mask; else NOW[d].other_r |= mask; }
}
static void run(int c, int moved);

static void arrive(int c, int s, int i, int moved) {
    int k = COMES[c][s].what[i];
    if (k < 10) { run(k, moved); return; }
    if (NEXT_T == NT) return;
    int t = NEXT_T++;
    touch(CONTEXTS, T[t].bytes, T[t].store);
    for (int x = 0; x < BYTES; x++) if (T[t].bytes >> x & 1) { if (T[t].store) MEM.m[x] = T[t].konst[x]; else LOG[NLOG++] = 1000 + MEM.m[x]; }
}
static void run(int c, int moved) {
    static Byte V[CONTEXTS][8][BYTES], REG[CONTEXTS][128][BYTES];
    memset(V[c], 0, sizeof V[c]);
    LOG[NLOG++] = 5000 + c;
    for (int b = 0, s = 0; b <= NL[c]; s++) {
        int e = b;
        Code plain, *k = &plain;
        while (e < NL[c] && L[c][e].what < VLOAD) e++;
        as_code(c, b, e, &plain);
        if (moved) k = &CODES[c][s];
        memset(&NOW[c], 0, sizeof NOW[c]);
        NOW[c].busy = 1;
        for (int q = 0; q <= k->n; q++) {
            for (int i = 0; i < COMES[c][s].n; i++) if ((moved ? AT[c][s][i] : 0) == q) arrive(c, s, i, moved);
            if (q == k->n) break;
            MEM.touched = MEM.written = 0;
            step(&k->s[q], &MEM, REG[c], V[c]);
            if (MEM.touched) touch(c, MEM.touched, MEM.written != 0);
            NOW[c].plain_r |= MEM.touched & ~MEM.written; NOW[c].plain_w |= MEM.written;
        }
        if ((NOW[c].plain_r | NOW[c].plain_w) & NOW[c].other_w || NOW[c].plain_w & NOW[c].other_r) RACE = 1;
        NOW[c].busy = 0;
        for (int u = 0; u < 2; u++) for (int l = b; l < e; l++) for (int x = 0; x < BYTES; x++) if (k->outsrc[u][l - b][x] >= 0) {
            Byte v = value(k->outsrc[u][l - b][x], k->outbyte[u][l - b][x], REG[c], V[c]);
            LOG[NLOG++] = v;                                             /* both uses are seen */
            if (u == 1) V[c][l][x] = v;
        }
        if (e < NL[c]) {
            Step *l = &L[c][e];
            LOG[NLOG++] = 2000 + 10 * e + l->what;
            NOW[c].busy = 1; NOW[c].plain_r = NOW[c].plain_w = NOW[c].other_r = NOW[c].other_w = 0;
            if (l->what == VLOAD || l->what == VSTORE) touch(c, l->mask, l->what == VSTORE);
            for (int x = 0; x < BYTES; x++) if (l->mask >> x & 1) {
                if (l->what == VLOAD) LOG[NLOG++] = V[c][e][x] = MEM.m[x];
                else if (l->what == VSTORE) MEM.m[x] = l->src[x] < 0 ? l->konst[x] : V[c][l->src[x]][l->sbyte[x]];
                else if (l->what == EVENT && l->src[x] >= 0) LOG[NLOG++] = V[c][l->src[x]][l->sbyte[x]];
            }
            NOW[c].busy = 0;
        }
        b = e + 1;
    }
    LOG[NLOG++] = 6000 + c;
}

/* ---- programs and schedules */

static int some_mask(void) { static const int m[] = {1, 2, 4, 8, 3, 12, 15, 1, 2, 4}; return m[pick(10)]; }

static void make(void) {
    int used[CONTEXTS] = {1, 0, 0}, transfers = 0;
    NT = pick(4);
    for (int t = 0; t < NT; t++) { T[t].bytes = some_mask(); T[t].store = pick(2); for (int x = 0; x < BYTES; x++) T[t].konst[x] = pick(256); }
    for (int c = 0; c < CONTEXTS; c++) {
        int up = 0, region = pick(3) ? 15 : some_mask();                  /* some contexts keep to a part of the memory: else few programs have no race */
        NL[c] = 1 + pick(8);
        for (int i = 0; i < NL[c]; i++) {
            Step *s = &L[c][i];
            int loads[8], nl = 0;
            memset(s, 0, sizeof *s);
            for (int j = 0; j < i; j++) if (L[c][j].what == LOAD || L[c][j].what == VLOAD) loads[nl++] = j;
            do s->what = "0001112233456"[pick(13)] - '0'; while ((s->what == UP && up) || (s->what == DOWN && !up));
            up = s->what == UP || (up && s->what != DOWN);
            s->mask = s->what >= UP ? 0 : some_mask();
            if (s->mask & region) s->mask &= region;
            s->cond = nl && s->what < VLOAD && !pick(4) ? loads[pick(nl)] : -1;
            s->cbyte = pick(BYTES);
            for (int x = 0; x < BYTES; x++) {
                s->src[x] = nl && pick(2) && s->what != LOAD && s->what != VLOAD ? loads[pick(nl)] : -1;
                s->sbyte[x] = pick(BYTES);
                s->konst[x] = pick(256);
            }
        }
    }
    memset(COMES, 0, sizeof COMES);
    for (int c = 0; c < CONTEXTS; c++) {                                   /* which context comes in which stretch of a lower one that runs itself */
        int up = 0, s = 0;
        if (!used[c]) continue;
        for (int i = 0; i <= NL[c]; i++) {
            if (i < NL[c] && L[c][i].what < VLOAD) continue;
            for (int tries = pick(4); tries > 0; tries--) {
                int what = pick(2) ? 10 : c + 1 + pick(CONTEXTS), n = COMES[c][s].n;
                if (what < 10 && (what >= CONTEXTS || used[what] || up)) continue;
                if (what == 10 && transfers++ >= NT) continue;
                if (what < 10) used[what] = 1;
                COMES[c][s].what[n] = what;
                COMES[c][s].n++;
            }
            if (i < NL[c]) up = L[c][i].what == UP || (up && L[c][i].what != DOWN);
            s++;
        }
    }
}

int main(int argc, char **argv) {
    static int first[600];
    long programs, safe = 0, moved = 0, wrong = 0, changes = 0, met = 0;
    if (argc < 3) return 2;
    seed = strtoull(argv[1], 0, 10) * 2 + 1;
    programs = atol(argv[2]);
    FORGETS = argc > 3;
    for (long p = 0; p < programs; p++) {
        int inside = 0, other = 0;
        make();
        for (int c = 0; c < CONTEXTS; c++) for (int b = 0, s = 0; b <= NL[c]; s++) {
            int e = b;
            Code lines;
            while (e < NL[c] && L[c][e].what < VLOAD) e++;
            as_code(c, b, e, &lines);
            CODES[c][s] = lines;
            for (int t = 0; t < 14 && e > b; t++) {
                Code next = CODES[c][s];
                change(&next, e - b);
                if (memcmp(&next, &CODES[c][s], sizeof next) && keeps(&lines, &next, e - b, 6)) { CODES[c][s] = next; changes++; other = 1; }
            }
            int last = 0;
            for (int i = 0; i < COMES[c][s].n; i++) { AT[c][s][i] = last += pick(CODES[c][s].n - last + 1); inside += last > 0; }
            b = e + 1;
        }
        if (FORGETS) {                                                 /* the wrong machine: the first store behind a mask_raise comes before it */
            for (int c = 0; c < CONTEXTS; c++) for (int i = 0, s = 0; i + 1 < NL[c]; i++) {
                if (L[c][i].what < VLOAD) continue;
                if (L[c][i].what == UP && CODES[c][s + 1].n && CODES[c][s + 1].s[0].what == STORE && CODES[c][s + 1].s[0].cond < 0 && CODES[c][s].n < MOST - 1) {
                    Step x = CODES[c][s + 1].s[0];
                    int constant = 1;
                    for (int y = 0; y < BYTES; y++) constant &= x.src[y] < 0;
                    if (constant) { put(&CODES[c][s], CODES[c][s].n, x); drop(&CODES[c][s + 1], 0); }
                }
                s++;
            }
        }
        Byte start[BYTES];
        for (int x = 0; x < BYTES; x++) start[x] = pick(256);
        memcpy(MEM.m, start, BYTES); NLOG = NEXT_T = RACE = 0;
        run(0, 0);
        for (int x = 0; x < BYTES; x++) LOG[NLOG++] = MEM.m[x];
        if (RACE) { met++; continue; }
        safe++;
        moved += inside && other;
        int n = NLOG;
        memcpy(first, LOG, sizeof first);
        memcpy(MEM.m, start, BYTES); NLOG = NEXT_T = 0;
        run(0, 1);
        for (int x = 0; x < BYTES; x++) LOG[NLOG++] = MEM.m[x];
        if (n != NLOG || memcmp(first, LOG, n * sizeof(int))) {
            int valid = 1;                                              /* was every code one that the page permits? */
            for (int c = 0; c < CONTEXTS; c++) for (int b = 0, s = 0; b <= NL[c]; s++) {
                int e = b;
                Code lines;
                while (e < NL[c] && L[c][e].what < VLOAD) e++;
                as_code(c, b, e, &lines);
                if (!FORGETS && e > b) valid &= keeps(&lines, &CODES[c][s], e - b, 20000);
                b = e + 1;
            }
            wrong += valid;
        }
    }
    printf("nested: %ld programs, %ld with a race in the run of the lines, %ld without; in %ld of these a code was another one and something came inside it; %ld changes of codes; %ld wrong\n",
           programs, met, safe, moved, changes, wrong);
    return wrong > 0 && !FORGETS;
}
