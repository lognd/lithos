/* Every order of the steps of page 7b: `arm`, `fire` and `disarm` cut into single stores and looks, the tick handler that opens the pins
   and changes the mode, the panic path, a limit that ends the wait for the decision, an event that asks for another mode, which stops the
   task or names the channel too and goes on with it, without waiting, and a clock that can go on between any two steps. A tick is two units long or three, as the clock wanders in its
   band; the words of the runtime count ticks, and the claims are about units. It walks through every state and stops at the first one that breaks a claim, with the way to it.
   usage: gcc -O2 -o one_shot_walk one_shot_walk.c && ./one_shot_walk */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

enum { U = 2, LAST = 17, MOST = 1 << 25 };                              /* units in the shortest tick; the clock stops at LAST; states */
enum { IDLE, ARMED, FIRING };                                            /* the word `st` of the channel */
enum { NOT_BEGUN, SAFE, A1, A2, A3, A4, A5, A6, FRESH, HELD, D1, D2, F1, F2, F3, F4, F5, F6, F7, F8, L1, L2, L3, LEFT };
static const char *NAMES[] = {"-", "safe", "arm 1", "arm 2", "arm 3", "arm 4", "arm 5", "arm 6", "armed", "waited", "dis 1", "dis 2",
    "fire 1", "fire 2", "fire 3", "fire 4", "fire 5", "fire 6", "fire 7", "fire 8", "lapsed 1", "lapsed 2", "lapsed 3", "left"};
static const int TIMES[] = {1, 3, 4};                                   /* hold times and shots in units */
#define TICKS(d) ((TIMES[d] + U - 1) / U + 1)                            /* ceil(d * f_max) + 1 */

typedef struct { unsigned now : 5, due : 1, phase : 2, count : 4, pc : 5, tick : 3, panic : 3, mask : 1, st : 2, until : 4, used : 1, arm : 1; unsigned fire : 1, asked : 1, no_more : 1,
    changed : 1, stays : 1, open : 1, hold : 2, dur : 2, since : 5, armed : 5, legal : 1, fired : 1; } S;    /* phase: since the last tick; count: the ticks that fell due */
typedef union { S s; uint64_t key; } K;
static uint64_t *states; static uint32_t *table, *parent; static uint32_t count;
static const char *harm;

static void put(S s, uint32_t from) {
    if (s.st == IDLE && !s.arm && !s.fire && !s.tick && !s.panic && (s.pc == NOT_BEGUN || s.pc == SAFE || s.pc == LEFT))
        s.until = s.armed = s.since = s.hold = s.dur = s.legal = 0;      /* words that nobody reads any more */
    if (s.changed) s.asked = 1;
    if (s.panic) { S t; memset(&t, 0, sizeof t); t.panic = s.panic, t.arm = s.arm, t.fire = s.fire; s = t; }            /* only the path goes on */
    K k; k.key = 0; k.s = s;
    uint64_t h = (k.key * 0x9E3779B97F4A7C15ULL) >> 38;
    while (table[h]) { if (states[table[h]] == k.key) return; h = (h + 1) & ((1 << 26) - 1); }
    if (count == MOST) { puts("too many states"); exit(2); }
    states[count] = k.key; parent[count] = from; table[h] = count++;
}
static void close_fire(S *s) {
    if (!s->legal) harm = "the fire pin closes behind the end of the hold time";
    if (!s->arm) harm = "the fire pin closes behind an open arm pin";
    if (s->fired) harm = "it fires twice";
    s->fire = 1, s->fired = 1, s->since = s->now;
}
static void open_fire(S *s) {
    if (s->fire && !s->panic && s->now < s->since + TIMES[s->dur]) harm = "the fire pin opens too early";
    if (s->fire && s->panic && s->arm) harm = "the panic path does not open the arm pin first";
    s->fire = 0;
}

/* one step of the task; `way` numbers what the world or the body can choose there. Gives 0 when there is no such way. */
static int task(S *s, int way) {
    int one = way == 0;
    switch (s->pc) {
    case NOT_BEGUN: if (way || s->no_more) return 0; s->open = 1; s->pc = SAFE; return 1;
    case SAFE: if (way > 3) return 0; if (way == 3) s->pc = LEFT; else s->hold = way, s->pc = A1; return 1;
    case A1: s->pc = s->used ? LEFT : A2; return one;                   /* error.Used */
    case A2: s->mask = 1; s->pc = A3; return one;
    case A3: s->until = s->count + TICKS(s->hold); s->armed = s->now; s->pc = A4; return one;
    case A4: s->st = ARMED; s->pc = A5; return one;
    case A5: s->arm = 1; s->pc = A6; return one;
    case A6: s->mask = 0; s->pc = FRESH; return one;
    case FRESH: if (way > 1) return 0; s->pc = way ? D1 : HELD; return 1;                    /* the wait between arm and fire, or its limit */
    case HELD: if (way > 3) return 0; if (way == 3) s->pc = D1; else s->dur = way, s->pc = F1; return 1;
    case D1: s->arm = 0; s->pc = D2; return one;
    case D2: s->st = IDLE; s->pc = LEFT; return one;
    case F1: s->mask = 1; s->pc = F2; return one;
    case F2: s->legal = s->st == ARMED && s->count < s->until;             /* the claim; the line below is what the code does */
        s->pc = s->st == ARMED && s->count < s->until ? F3 : L1; return one;
    case F3: s->used = 1; s->pc = F4; return one;
    case F4: s->st = FIRING; s->pc = F5; return one;
    case F5: close_fire(s); s->pc = F6; return one;
    case F6: s->until = s->count + TICKS(s->dur); s->pc = F7; return one;                 /* behind the store, so the pin is never closed for less */
    case F7: s->mask = 0; s->pc = F8; return one;
    case F8: if (way || s->st != IDLE) return 0; if (s->fire) harm = "fire returns with a closed pin"; s->legal = 0; s->pc = LEFT; return 1;
    case L1: s->arm = 0; s->pc = L2; return one;
    case L2: s->st = IDLE; s->pc = L3; return one;
    case L3: s->mask = 0; if (s->fire) harm = "a fire that lapsed has closed the pin"; s->pc = LEFT; return one;
    case LEFT: if (way > 1) return 0; if (way) { s->pc = SAFE; return 1; }                   /* the body goes on, or the release ends */
        if (s->arm || s->fire) harm = "a release ends with a closed pin";
        s->open = 0; s->pc = NOT_BEGUN; return 1;
    }
    return 0;
}
static void tick(S *s) {
    switch (s->tick) {
    case 1: s->tick = (s->st == ARMED || s->st == FIRING) && s->count >= s->until ? 2 : 5; break;
    case 2: if (s->st == ARMED && s->now < s->armed + TIMES[s->hold]) harm = "the hold time is cut short"; s->arm = 0; s->tick = 3; break;
    case 3: open_fire(s); s->tick = 4; break;
    case 4: s->st = IDLE; s->tick = 5; break;
    case 5: if (s->asked && !s->changed) s->no_more = !s->stays; s->tick = 6; break;
    case 6: if (s->asked && !s->changed && (s->stays || (s->no_more && !s->open))) { s->changed = 1; if (!s->stays && (s->arm || s->fire)) harm = "the mode changes with a closed pin"; } s->tick = 0; break;
    }
}
static void panic(S *s) {
    switch (s->panic) {
    case 1: s->mask = 1; s->panic = 2; break;
    case 2: s->arm = 0; s->panic = 3; break;
    case 3: open_fire(s); s->panic = 4; break;
    case 4: if (s->arm || s->fire) harm = "the reset comes with a closed pin"; s->panic = 5; break;
    }
}
static void look(const S *s) {                                          /* what holds in every state */
    if (s->fire && !(s->st == FIRING && s->pc >= F5 && s->pc <= F8) && !s->tick && !s->panic) harm = "a closed fire pin outside of fire";
    /* the tick comes less than one tick behind the end of the time and is over before the next one; the masked piece of `fire` is shorter than a tick */
    if (s->fire && s->now >= s->since + (TICKS(s->dur) + 2) * (U + 1)) harm = "the fire pin stays closed";
    if (s->arm && s->st == ARMED && s->count > s->until) harm = "the arm pin stays closed";
}
static void way_to(uint32_t k) {
    static uint32_t way[4096]; int n = 0;
    for (; k; k = parent[k]) way[n++] = k;
    while (n--) { K x; x.key = states[way[n]]; S s = x.s; printf("  now %2d  %-9s tick %d panic %d  st %d until tick %2d  arm %d fire %d%s\n", s.now, NAMES[s.pc], s.tick, s.panic, s.st, s.until, s.arm, s.fire, s.asked ? "  mode asked" : ""); }
}
int main(void) {
    states = malloc(sizeof *states * MOST); parent = malloc(sizeof *parent * MOST); table = calloc(1 << 26, sizeof *table);
    count = 1; S s; memset(&s, 0, sizeof s); put(s, 0); s.stays = 1; put(s, 0);
    uint32_t dead = 0, fires = 0, faults = 0, changes = 0;
    for (uint32_t k = 1; k < count; k++) {
        K x; x.key = states[k]; const S at = x.s; uint32_t before = count; int could = 0;
#define GO(what) { S s = at; harm = 0; what; look(&s); could = 1; put(s, k); if (harm) { printf("harm: %s, state %u\n", harm, k); way_to(k); return 1; } }
        if (at.panic == 5) { faults++; continue; }                      /* the reset: both pins open, all words as at the start */
        if (at.panic) GO(panic(&s))
        else {
            if (at.tick) GO(tick(&s))
            else {
                if (at.due && !at.mask) GO((s.due = 0, s.tick = 1))
                for (int way = 0; way < 4; way++) { S t = at; harm = 0; if (task(&t, way)) { S u = t; GO((s = u, harm = harm)) S v = at; harm = 0; task(&v, way); if (harm) { printf("harm: %s, state %u\n", harm, k); way_to(k); return 1; } } }
            }
            GO(s.panic = 1)
            if (!at.asked) GO(s.asked = 1)
        }
        if (at.panic) { dead += count == before; continue; }
        if (at.now == LAST) could = 1;
        else {                                                           /* a tick is over before the next one is due */
            if (at.phase < U) GO((s.now++, s.phase++))
            if (at.phase >= U - 1 && !at.due && !at.tick) GO((s.now++, s.phase = 0, s.count++, s.due = 1))
        }
        if (!could) { printf("nothing can go on, state %u\n", k); way_to(k); return 1; }
        dead += count == before; fires += at.pc == F6 && !at.tick; changes += at.changed;
    }
    printf("%u states, no harm; %u of them close the fire pin, %u are behind a fault, %u behind a change of mode\n", count - 1, fires, faults, changes);
    return 0;
}
