/* Second program for chapter 11, values: it walks over every order of the steps of a small program and follows what is in the shared objects, in
the copies of them and in the values that are computed from copies. It finds the stores that bury a change: somebody else has changed the object,
and neither the new value has this change in it nor did the release that stores know of it. It knows nothing of what a body looks like; it reads
the graphs of steps that waits_walk.py makes, for one object or for several, and no context takes a step on an object that another one holds locked.

A copy, and a value computed from it, is `now` as long as nobody else has changed the object since, then it is `old`. A store
  - of a value with a copy of the object in it buries a change when all these copies are old;
  - of another value buries one when the release has read the object before and somebody has changed it since then. If the value came in behind a
    wait, and that wait behind the read, it is newer than what was read: the last store counts, and nothing is buried.
A release that has not read the object at all sets it: the last store counts too.

gcc -O2 -Wall -Wextra -Wshadow -o shared_walk shared_walk.c        shared_walk < graphs
Out, for each program: number, states (-1: too many), then the numbers of the stores that bury a change in some order. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
enum { CONTEXTS = 5, NAMES = 4, STEPS = 160, STATES = 400000, TABLE = 1 << 21 };
enum { BEGIN, READ, MAKE, STORE, TAKE, WAIT, LOCK };
typedef struct { int kind, held, objects, name, parts, own, place, n, *to, late_n, *late; } Step;    /* held: the objects that are locked at this step */
typedef struct { unsigned char at, read, behind, waited, now[NAMES], old[NAMES], fresh[NAMES]; } Release;      /* sets of objects, one bit each */
/* read: this release has read them; behind: somebody else has changed them since; waited: it has waited since; fresh: newer than what it knows of them */
typedef struct { Release r[CONTEXTS]; } State;
static struct { int background, n; Step step[STEPS]; } C[CONTEXTS];
static State state[STATES];
static int entry[TABLE], used[STATES], states, contexts, too_many, pool[400000], pooled;

static void add(const State *s)
{
    const unsigned char *b = (const unsigned char *)s;
    uint64_t h = 1469598103934665603ULL;
    for (size_t i = 0; i < sizeof *s; i++) h = (h ^ b[i]) * 1099511628211ULL;
    h = (h ^ h >> 29) & (TABLE - 1);
    while (entry[h] && memcmp(&state[entry[h] - 1], s, sizeof *s)) h = (h + 1) & (TABLE - 1);
    if (entry[h]) return;
    if (states >= STATES) { too_many = 1; return; }
    state[states] = *s, used[states] = (int)h, entry[h] = ++states;
}

static void looks(Release *r, int objects)                                       /* it reads these objects now: no value is newer than that */
{
    r->read |= (unsigned char)objects, r->behind &= (unsigned char)~objects, r->waited &= (unsigned char)~objects;
    for (int v = 0; v < NAMES; v++) r->fresh[v] &= (unsigned char)~objects;
}

static void set(Release *r, int name, int now, int old, int fresh)
{
    if (name >= 0) r->now[name] = (unsigned char)now, r->old[name] = (unsigned char)old, r->fresh[name] = (unsigned char)fresh;
}

static int step(const State *was, int c)                                         /* gives 1 + the number of a store that buries a change, else 0 */
{
    State s = *was;
    Release *r = &s.r[c];
    const Step *v = &C[c].step[r->at];
    int now = 0, old = 0, fresh = 0, bad = 0, x = v->objects;
    for (int j = 0; j < contexts; j++) if (j != c && C[j].step[s.r[j].at].held & x) return 0;       /* somebody holds it */
    for (int k = 0; k < NAMES; k++) if (v->parts >> k & 1) now |= r->now[k], old |= r->old[k], fresh |= r->fresh[k];
    switch (v->kind) {
    case BEGIN:
        if (!C[c].background) r->read = r->behind = r->waited = 0;                /* all runs of a background body are one release */
        for (int k = 0; k < NAMES; k++) set(r, k, 0, 0, 0);
        break;
    case READ: looks(r, x), set(r, v->name, x, 0, r->waited); break;
    case MAKE: set(r, v->name, now, old, fresh); break;
    case TAKE: set(r, v->name, 0, 0, r->waited); break;
    case STORE:
        if (!v->own && !(now & x) && (old & x || (r->behind & x && !(fresh & x)))) bad = 1 + v->place;
        for (int j = 0; j < contexts; j++) if (j != c) {
            Release *o = &s.r[j];
            o->behind |= (unsigned char)(o->read & x);
            for (int k = 0; k < NAMES; k++) o->old[k] |= (unsigned char)(o->now[k] & x), o->now[k] &= (unsigned char)~x;
        }
        break;
    case WAIT:
        r->waited |= r->read, looks(r, x);
        for (int k = 0; k < v->late_n; k++) {                                     /* a limit has passed: nothing has come in */
            State t = s;
            set(&t.r[c], v->name, 0, 0, 0), t.r[c].at = (unsigned char)v->late[k], add(&t);
        }
        set(r, v->name, 0, 0, r->waited);
    }
    for (int k = 0; k < v->n; k++) r->at = (unsigned char)v->to[k], add(&s);
    return bad;
}

static int number(void) { int k; if (scanf("%d", &k) != 1) exit(2); return k; }

static int *list(int *n) { int *p = pool + pooled; *n = number(); for (int k = 0; k < *n; k++) pool[pooled++] = number(); return p; }

int main(void)
{
    long id;
    while (scanf(" P %ld %d", &id, &contexts) == 2) {
        uint64_t bad = 0;
        State s;
        pooled = states = too_many = 0;
        if (contexts > CONTEXTS) { fprintf(stderr, "too large\n"); return 2; }
        for (int c = 0; c < contexts; c++) {
            C[c].background = number(), C[c].n = number();
            if (C[c].n > STEPS) { fprintf(stderr, "too many steps\n"); return 2; }
            for (int k = 0; k < C[c].n; k++) {
                Step *v = &C[c].step[k];
                v->kind = number(), v->held = number(), v->objects = number(), v->name = number(), v->parts = number(), v->own = number(), v->place = number();
                v->to = list(&v->n), v->late = list(&v->late_n);
                if (v->name >= NAMES || v->place >= 63) { fprintf(stderr, "too many names or stores\n"); return 2; }
            }
        }
        memset(&s, 0, sizeof s);
        add(&s);
        for (int k = 0; k < states && !too_many; k++)
            for (int c = 0; c < contexts; c++) {
                int found = step(&state[k], c);
                if (found) bad |= 1ULL << (found - 1);
            }
        for (int k = 0; k < states; k++) entry[used[k]] = 0;
        printf("%ld %d", id, too_many ? -1 : states);
        for (int k = 0; k < 63; k++) if (bad >> k & 1) printf(" %d", k);
        putchar('\n');
    }
    return 0;
}
