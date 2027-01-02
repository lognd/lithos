/* Second program for chapter 11, waits: it walks over every order of the steps of a small program. Of every state it asks: can each wait in which a
context stands be answered from here by another context? does a signal lie there that its waiter has not seen? It knows no rule of the chapter. It
reads the graphs of steps that waits_walk.py makes.

What stands in front of a signal or a store is not known, so each of them may be left out, but for one that comes once in the life of the program:
the graph has an `if` where one can skip it. A shared object is "the condition holds" or not: a store makes it either, and whoever stores looks and
wakes those whose condition holds now. An event has one place for the context that waits for it. Background tasks take turns: one runs until it
comes to a wait. A limit may pass at any time.

With `ring` it asks for more: can each wait be answered by somebody who does not live on a limit? A context lives on a limit from the moment at
which it goes past a wait that nobody else can answer, until its body, or the round of its endless loop, begins again; what it signals meanwhile
does not count, and who goes on by such a signal lives on a limit too, for good if its wait has none. Which waits can be answered is found in
rounds, from nothing.

gcc -O2 -Wall -Wextra -Wshadow -o waits_walk waits_walk.c        waits_walk < graphs
Out, for each program: number, states (-1: too many), waits that are open, the same if a signal of the context itself is no answer, objects with a
signal that nobody saw, waits in which somebody ever stands. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
enum { CONTEXTS = 5, STEPS = 250, OBJECTS = 7, STATES = 200000, EDGES = 4000000, TABLE = 1 << 20, ELSE = 64 };
enum { START, SIGNAL, CLEAR, STORE, ONCE, WAIT, CHIP, ROUND };                   /* ONCE: it comes once, and then the condition holds; CHIP: an operation */
typedef unsigned __int128 Key;
typedef unsigned char Byte;
typedef struct { int kind, objects, wait, inside, n, *to, late_n, *late; } Step;  /* late: where a limit or the chip leads; inside: in an endless loop */
typedef struct { int background, event, n; Step step[STEPS]; } Context;
/* is: 0 runs, 1 waits, 2 answered, 3 answered by somebody who lives on a limit; set: who has set the object, good: who of them does not live on a
limit; lives: the contexts that live on a limit, in this run of the body, in this round of the endless loop, for good */
typedef struct { Byte at[CONTEXTS], is[CONTEXTS], waiter[OBJECTS], set[OBJECTS], good[OBJECTS], turn, lives[3]; } State;
static Context C[CONTEXTS];
static int contexts, objects, ring, shared[OBJECTS], pool[400000], pooled;
static unsigned who[OBJECTS][CONTEXTS], everyone[OBJECTS];                       /* a bit for each context that sets an object and waits for it, one for */
static Key key[TABLE], state[STATES];                                            /* all others */
static int entry[TABLE], used[STATES], states, edges, from, too_many;
static int source[EDGES], target[EDGES], into[STATES + 1], place[STATES], order[EDGES], first[STATES + 1], todo[STATES];
static Byte by[EDGES], open_edge[EDGES], waiting[STATES], reached[STATES];       /* by: 1 + the wait that has to be answerable for this edge, or ELSE */
static unsigned can[STATES];                                                     /* and more: the edge is there only if it is not. can: the waits that */
/* can be answered from a state */

static Key fold(State *s, Key k, int out)                                        /* a state as one number, and back */
{
    Byte *field[2 * CONTEXTS + 3 * OBJECTS + 4];
    unsigned base[2 * CONTEXTS + 3 * OBJECTS + 4];
    Key sum = 0;
    int n = 0;
    for (int c = 0; c < contexts; c++) field[n] = &s->at[c], base[n++] = (unsigned)C[c].n, field[n] = &s->is[c], base[n++] = 4;
    for (int o = 0; o < objects; o++) {
        if (!shared[o]) field[n] = &s->waiter[o], base[n++] = (unsigned)contexts + 1;
        field[n] = &s->set[o], base[n++] = everyone[o] + 1;
        if (ring) field[n] = &s->good[o], base[n++] = everyone[o] + 1;
    }
    field[n] = &s->turn, base[n++] = (unsigned)contexts + 1;
    for (int i = 0; ring && i < 3; i++) field[n] = &s->lives[i], base[n++] = 1u << contexts;
    if (out) { memset(s, 0, sizeof *s); for (int i = 0; i < n; i++) *field[i] = (Byte)(k % base[i]), k /= base[i]; return 0; }
    for (int i = n - 1; i >= 0; i--) sum = sum * base[i] + *field[i];
    return sum;
}

static int find(Key k)
{
    uint64_t h = (((uint64_t)k ^ (uint64_t)(k >> 64) * 31 ^ 5) * 0x9e3779b97f4a7c15ULL) >> 44;
    while (entry[h] && key[h] != k) h = (h + 1) & (TABLE - 1);
    if (entry[h]) return entry[h] - 1;
    if (states >= STATES) return -1;
    key[h] = k, entry[h] = states + 1, used[states] = (int)h, state[states] = k, can[states] = 0;
    return states++;
}

static void edge(State *s, int wait)
{
    int t = find(fold(s, 0, 0));
    if (t < 0 || edges >= EDGES) { too_many = 1; return; }
    if (t != from) source[edges] = from, target[edges] = t, by[edges++] = (Byte)wait;
}

static void go(State s, int c, const Step *v, int keeps, int n, const int *to, int wait)        /* a background task keeps its turn or gives it up */
{
    s.is[c] = 0;
    if (C[c].background && keeps >= 0) s.turn = (Byte)(keeps ? c + 1 : 0);
    if (v->kind == START || v->kind == ROUND) s.lives[1] &= (Byte)~(1u << c);
    if (v->kind == START) s.lives[0] &= (Byte)~(1u << c);
    for (int k = 0; k < n; k++) s.at[c] = (Byte)to[k], edge(&s, wait);
}

static void past(State s, int c, const Step *v, int keeps, int n, const int *to)               /* it goes past a wait by a limit, or by who lives on one */
{
    if (!ring) { go(s, c, v, keeps, n, to, 0); return; }
    go(s, c, v, keeps, n, to, v->wait + 1);                                       /* somebody else can answer: then no harm is done */
    if (v->kind == START) s.lives[0] &= (Byte)~(1u << c), s.lives[1] &= (Byte)~(1u << c);
    s.lives[v->late_n ? v->inside : 2] |= (Byte)(1u << c);
    s.is[c] = 0;
    if (C[c].background && keeps >= 0) s.turn = (Byte)(keeps ? c + 1 : 0);
    for (int k = 0; k < n; k++) s.at[c] = (Byte)to[k], edge(&s, ELSE + v->wait + 1);
}

static int waits_for(int c, const Step *v) { return v->kind == WAIT ? v->objects : v->kind == START && C[c].event >= 0 ? 1 << C[c].event : 0; }

static int there(const State *s, int objects_of, int c, int honest)              /* is one of these set? c >= 0: by another context than c */
{
    for (int o = 0; o < objects; o++)
        if (objects_of >> o & 1 && (honest ? s->good[o] : s->set[o]) & (c < 0 ? ~0u : ~who[o][c] | (who[o][c] == 1))) return 1;
    return 0;
}

static void change(State *s, int c, int o, int holds)                            /* a signal, or a store and the look behind it */
{
    int good = !((s->lives[0] | s->lives[1] | s->lives[2]) >> c & 1);
    if (!holds) { s->set[o] = s->good[o] = 0; return; }
    s->set[o] |= (Byte)who[o][c];
    if (ring && good) s->good[o] |= (Byte)who[o][c];
    for (int j = 0; j < contexts; j++)
        if (s->is[j] && j != c && (shared[o] ? waits_for(j, &C[j].step[s->at[j]]) >> o & 1 : s->waiter[o] == j + 1)) s->is[j] = good || s->is[j] == 2 ? 2 : 3;
}

static void step(State s, int c)
{
    const Step *v = &C[c].step[s.at[c]];
    int of = waits_for(c, v), told = s.is[c], o = 0;
    while (o < objects && !((of | v->objects) >> o & 1)) o++;
    if (told == 1) {
        for (int x = 0; x < objects; x++) if (s.waiter[x] == c + 1) s.waiter[x] = 0;
        if (v->kind == WAIT) past(s, c, v, -1, v->late_n, v->late); else go(s, c, v, -1, v->late_n, v->late, 0);
        return;
    }
    if (C[c].background && s.turn && s.turn != c + 1) return;                     /* another background task has its turn */
    if (of) {
        int event = !shared[o], is = there(&s, of, -1, 0), others = there(&s, of, c, 0), good = !ring || there(&s, of, c, 1);
        if (!event && told) is = others = 1, good = told == 2;                    /* the condition held behind the store: it is not looked at again */
        if (is) {
            if (ring && !others) {                                               /* only its own signal is there: perhaps somebody else answers yet */
                State t = s;
                if (event) t.waiter[o] = (Byte)(c + 1);
                t.is[c] = 1;
                if (C[c].background) t.turn = 0;
                edge(&t, 0);
            }
            if (event) {
                s.set[o] = s.good[o] = 0;
                if (s.waiter[o] == c + 1) s.waiter[o] = 0;
            }
            if (others && good) can[from] |= 1u << v->wait, go(s, c, v, told != 0, v->n, v->to, 0);
            else past(s, c, v, told != 0, v->n, v->to);
            return;
        }
        if (event && !told) s.waiter[o] = (Byte)(c + 1);
        s.is[c] = 1;
        if (C[c].background) s.turn = 0;
        edge(&s, 0);
        return;
    }
    switch (v->kind) {
    case START: case ROUND: go(s, c, v, 1, v->n, v->to, 0); return;
    case CHIP: s.is[c] = 1; if (C[c].background) s.turn = 0; edge(&s, 0); return;
    case CLEAR: s.set[o] = s.good[o] = 0; go(s, c, v, 1, v->n, v->to, 0); return;
    default:
        if (v->kind != ONCE) go(s, c, v, 1, v->n, v->to, 0);
        if (v->kind == STORE) { State t = s; change(&t, c, o, 0); go(t, c, v, 1, v->n, v->to, 0); }
        change(&s, c, o, 1);
        go(s, c, v, 1, v->n, v->to, 0);
    }
}

static void back(int n)                                                          /* what can be answered from a state can be so from those before it */
{
    int a = 0, b = n % STATES;
    while (n) {
        int k = todo[a];
        a = (a + 1) % STATES, n--, waiting[k] = 0;
        for (int i = into[k]; i < into[k + 1]; i++) {
            int e = order[i], p = source[e];
            if (!open_edge[e] || !(can[k] & ~can[p])) continue;
            can[p] |= can[k];
            if (!waiting[p]) waiting[p] = 1, todo[b] = p, b = (b + 1) % STATES, n++;
        }
    }
}

static void solve(unsigned *open, unsigned *alone, unsigned *stood)              /* the waits in which some context stands and cannot get answered */
{
    int n = 0;
    memset(into, 0, sizeof(int) * (size_t)(states + 1)), memset(first, 0, sizeof(int) * (size_t)(states + 1));
    for (int e = 0; e < edges; e++) into[target[e] + 1]++, first[source[e] + 1]++, open_edge[e] = !by[e] || by[e] > ELSE;
    for (int k = 0; k < states; k++) into[k + 1] += into[k], first[k + 1] += first[k], place[k] = into[k];
    for (int e = 0; e < edges; e++) order[place[target[e]]++] = e;
    for (int k = 0; k < states; k++) if ((waiting[k] = can[k] != 0)) todo[n++] = k;
    for (int more = 1; more;) {
        back(n), n = more = 0;
        for (int e = 0; e < edges; e++)
            if (!open_edge[e] && can[source[e]] >> (by[e] - 1) & 1) {
                open_edge[e] = 1, more = 1;
                if (!waiting[target[e]]) waiting[target[e]] = 1, todo[n++] = target[e];
            }
    }
    for (int e = 0; e < edges; e++) if (by[e] > ELSE && can[source[e]] >> (by[e] - ELSE - 1) & 1) open_edge[e] = 0;
    memset(reached, 0, (size_t)states);
    reached[0] = 1, todo[0] = 0, n = 1;
    while (n) {
        int k = todo[--n];
        for (int e = first[k]; e < first[k + 1]; e++) if (open_edge[e] && !reached[target[e]]) reached[target[e]] = 1, todo[n++] = target[e];
    }
    for (int k = 0; k < states; k++) {
        State s;
        if (!reached[k]) continue;
        fold(&s, state[k], 1);
        for (int c = 0; c < contexts; c++) {
            const Step *v = &C[c].step[s.at[c]];
            int of = waits_for(c, v);
            if (of) *stood |= 1u << v->wait;
            if (!of || s.is[c] > 1 || can[k] >> v->wait & 1) continue;
            if (!there(&s, of, -1, 0)) *open |= 1u << v->wait;
            if (!there(&s, of, c, ring)) *alone |= 1u << v->wait;                 /* with `ring`: what is there may come from who lives on a limit */
        }
    }
}

static int number(void) { int k; if (scanf("%d", &k) != 1) exit(2); return k; }

static int *list(int *n) { int *p = pool + pooled; *n = number(); for (int k = 0; k < *n; k++) pool[pooled++] = number(); return p; }

int main(void)
{
    long id;
    int waits;
    while (scanf(" P %ld %d %d %d %d", &id, &contexts, &objects, &waits, &ring) == 5) {
        unsigned open = 0, alone = 0, lost = 0, stood = 0;
        int large = 0, for_[CONTEXTS] = {0}, sets[CONTEXTS] = {0};
        State s;
        pooled = 0;
        if (contexts > CONTEXTS || objects > OBJECTS || waits > 32) { fprintf(stderr, "too large\n"); return 2; }
        for (int o = 0; o < objects; o++) shared[o] = number();
        for (int c = 0; c < contexts; c++) {
            C[c].background = number(), C[c].event = number(), C[c].n = number();
            if (C[c].n > STEPS) large = 1;
            for (int k = 0; k < C[c].n; k++) {
                Step *v = &C[c].step[k % STEPS];
                v->kind = number(), v->objects = number(), v->wait = number(), v->inside = number(), v->to = list(&v->n), v->late = list(&v->late_n);
                for_[c] |= waits_for(c, v), sets[c] |= v->kind == SIGNAL || v->kind == STORE || v->kind == ONCE ? v->objects : 0;
            }
        }
        for (int o = 0; o < objects; o++) {
            unsigned n = 1;
            for (int c = 0; c < contexts; c++) who[o][c] = for_[c] & sets[c] & 1 << o ? n <<= 1, n : 1;
            everyone[o] = 2 * n - 1;
        }
        edges = states = 0, too_many = large;
        memset(&s, 0, sizeof s);
        if (!large) find(fold(&s, 0, 0));
        for (from = 0; from < states && !too_many; from++) {
            fold(&s, state[from], 1);
            for (int c = 0; c < contexts; c++) {
                int m = waits_for(c, &C[c].step[s.at[c]]), is = there(&s, m, -1, 0);
                step(s, c);
                if (s.is[c] == 1 && is) lost |= (unsigned)m;                      /* it is there, and nobody has told the waiter */
                if (s.is[c] > 1 && m && !is && !shared[__builtin_ctz((unsigned)m)]) lost |= (unsigned)m;   /* it was told, and somebody else has taken it */
            }
        }
        if (!too_many) solve(&open, &alone, &stood);
        for (int k = 0; k < states; k++) entry[used[k]] = 0;
        printf("%ld %d %u %u %u %u\n", id, too_many ? -1 : states, open, alone, lost, stood);
    }
    return 0;
}
