/* Second program for page 8 of quartzite 1.0: pins with a latch, a direction, an output that pushes and pulls or only pulls low, and a pull inside the
   processor, on nets that a resistor or another chip holds. The reset, or a boot loader behind it, has left them in any state. It carries out the steps
   that pins.py gives, one by one, looks at every net after each of them, and lets a handler set another pin of the port wherever a `set` is more than one
   store. It knows no order of the steps. Made and called by pins_attack.py: gcc -O2 -o pins_attack pins_attack.c */
#include <stdio.h>

enum { M4F, M0, AVR };
enum { GATE, LEVEL, ENABLE, MODE, PUSH_PULL, PULL, RELEASE, LATCH, OUTPUT, SETTLE, STORE, SWAP };
enum { OUT, IN, BLOCK, IDLE, FREE, DEBUG };                               /* what the program does with a pin; IDLE: a net that it does not use */
enum { OPEN, DOWN, UP, LOW, HIGH };                                       /* what holds the net: nothing, a resistor, another chip */
enum { ANALOG, PULL_UP, PULL_DOWN, DRIVE_LOW };
enum { NOT, OUTPUT_, INPUT_, ANALOG_, RESET_ };                           /* the words of MODE; those of PULL: up, down, none, reset, off */
enum { FUNCTION, READS, DRIVES, OFF };                                    /* a direction; FUNCTION: a block has the pin, and all blocks stand still */
enum { MOST = 24 };
typedef struct { int latch, dir, open_drain, enable, pull; } Pin;
static Pin pin[MOST], first[MOST], reset[MOST];
static int cpu, np, ns, unused, role[MOST], net[MOST], hold[MOST], safe[MOST], wish[MOST], port[MOST], op, a[MOST], gate[8], was_set[MOST], left_driving[MOST], began[MOST];
static unsigned long long seed;
static int rnd(int n) { seed = seed * 6364136223846793005ULL + 1442695040888963407ULL; return (int)((seed >> 33) % (unsigned)n); }

static int drives(const Pin *p) { return p->dir == DRIVES && (cpu != M0 || p->enable) && !(p->open_drain && p->latch); }
static int inner(const Pin *p) { return cpu == AVR ? (p->dir == READS && p->latch ? UP : OPEN) : p->pull; }     /* on an AVR the latch of a pin that is read is its pull */
static int level(int k) {                                                 /* 0, 1, or -1: nobody holds the net. A resistor on the board beats a pull inside */
    int h = hold[k];
    if (drives(&pin[k])) return pin[k].latch;
    for (int q = 0; q < np; q++) if (net[q] == net[k] && drives(&pin[q])) return pin[q].latch;
    for (int q = 0; q < np && !h; q++) if (net[q] == net[k]) h = inner(&pin[q]);
    return h == OPEN ? -1 : h == UP || h == HIGH;
}
static int as_left(int k) { return began[k] && drives(&pin[k]) && pin[k].latch == first[k].latch; }
static int left_alone(int k) {                                            /* a pin of this net still does what the loader told it, this one before it was right */
    for (int q = 0; q < np; q++) if (net[q] == net[k] && as_left(q) && (q != k || left_driving[k])) return 1;
    return 0;
}
static int fight(int k) {                                                 /* another pin of the net drives the other way, and it was not so when the start began */
    for (int q = 0; q < np; q++)
        if (net[q] == net[k] && drives(&pin[k]) && drives(&pin[q]) && pin[k].latch != pin[q].latch && !(as_left(k) && as_left(q))) return 1;
    return 0;
}
static void left_behind(void) {
    for (int k = 0; k < np; k++) {
        reset[k] = cpu == AVR ? (Pin){0, READS, 0, 0, OPEN} : cpu == M0 ? (Pin){0, FUNCTION, 0, 0, DOWN} : (Pin){0, role[k] == DEBUG || rnd(9) == 0 ? FUNCTION : OFF, 0, 0, OPEN};
        if (cpu == M4F && reset[k].dir == FUNCTION) reset[k].pull = 1 + rnd(2);                 /* the debug port */
        pin[k] = reset[k];
        if (role[k] != DEBUG && rnd(2)) pin[k] = (Pin){rnd(2), cpu == AVR ? 1 + rnd(2) : rnd(4), cpu == M4F && rnd(4) == 0, cpu == M0 && rnd(2), cpu == AVR ? OPEN : rnd(3)};
        first[k] = pin[k]; began[k] = left_driving[k] = drives(&pin[k]); was_set[k] = 0;
    }
}

int main(void) {
    int id; long programs = 0, harmed = 0, shared = 0, count[8] = {0};
    while (scanf("%d %d %d %d %d", &id, &cpu, &np, &ns, &unused) == 5) {
        for (int k = 0; k < np; k++) if (scanf("%d %d %d %d %d %d", &role[k], &net[k], &hold[k], &safe[k], &wish[k], &port[k]) != 6) return 2;
        int harm = 0, settled = 0, started = 0, reads = 0, want[MOST];
        seed = 31ULL * id + 5;
        for (int q = 0; q < 8; q++) gate[q] = 0;
        left_behind();
        for (int k = 0; k < np; k++) reads |= role[k] == IN;
        for (int s = 0; s <= ns; s++) {
            if (s < ns) { if (scanf("%d", &op) != 1) return 2; for (int k = 0; k < np; k++) if (scanf("%d", &a[k]) != 1) return 2; }
            int store = s < ns && (op == STORE || op == SWAP);
            if (!started && (s == ns || store)) {                         /* the start is over: every pin has to be what was asked for */
                started = 1;
                if (reads && !settled) harm |= 8;
                for (int k = 0; k < np; k++) {
                    const Pin *p = &pin[k], *z = &reset[k];
                    want[k] = level(k);
                    if (role[k] == OUT && (p->dir != DRIVES || !drives(p) || p->open_drain || level(k) != safe[k] || (cpu != AVR && p->pull))) harm |= 8;
                    if (role[k] == IN && (p->dir != READS || drives(p) || inner(p) != wish[k])) harm |= 8;
                    if (role[k] == IN && wish[k] && level(k) < 0) harm |= 4;
                    if (role[k] == FREE) {
                        if (unused == ANALOG && (p->dir != OFF || inner(p))) harm |= 8;
                        if (unused == PULL_UP && (p->dir != READS || level(k) != 1)) harm |= 8;
                        if (unused == PULL_DOWN && (p->dir != READS || level(k) != 0)) harm |= 8;
                        if (unused == DRIVE_LOW && (!drives(p) || level(k) != 0 || p->pull)) harm |= 8;
                    }
                    if (role[k] == IDLE || role[k] == BLOCK || role[k] == DEBUG)
                        if (p->dir != z->dir || p->pull != z->pull || p->enable || p->open_drain || (cpu == AVR && p->latch)) harm |= 2;
                }
            }
            if (s == ns) break;
            if (op == GATE) for (int k = 0; k < np; k++) if (a[k]) gate[cpu == M0 ? 0 : port[k]] = 1;
            if (op == SETTLE) settled = 1;
            if (op == PULL || op == MODE || op == LATCH || op == RELEASE) settled = 0;
            for (int k = 0; k < np && !store; k++) {
                Pin *p = &pin[k];
                int whole = 0;
                for (int q = 0; q < np; q++) whole |= a[q] && port[q] == port[k];                 /* a store of the whole register of this port */
                if (cpu != AVR && !gate[cpu == M0 ? 0 : port[k]]) continue;                      /* a store to a block without its clock is lost */
                if (op == LEVEL && a[k]) p->latch = a[k] - 1;
                if (op == ENABLE) p->enable = a[k];
                if (op == MODE && a[k]) p->dir = a[k] == OUTPUT_ ? DRIVES : a[k] == INPUT_ ? READS : a[k] == ANALOG_ ? OFF : reset[k].dir;
                if (op == PUSH_PULL && whole) p->open_drain = 0;
                if (op == PULL && a[k]) p->pull = a[k] == 1 ? UP : a[k] == 2 ? DOWN : a[k] == 4 ? reset[k].pull : OPEN;
                if (op == RELEASE && whole) { if (cpu == M0) p->enable = 0; else p->dir = reset[k].dir; }
                if (op == LATCH && whole) p->latch = a[k] == 2;
                if (op == OUTPUT && p->dir != DRIVES && a[k]) p->dir = DRIVES;
                else if (op == OUTPUT && !a[k]) p->dir = READS;
            }
            if (store) {                                                  /* `set`: SWAP loads the latch of the port and stores it changed */
                int seen[MOST], at = 0;
                for (int k = 0; k < np; k++) { seen[k] = pin[k].latch; if (a[k]) at = k; }
                if (op == SWAP) {
                    int q = rnd(np);                                      /* the handler that comes in between sets a pin of its own */
                    if (role[q] == OUT && q != at) { pin[q].latch = !pin[q].latch; for (int k = 0; k < np; k++) if (net[k] == net[q]) want[k] = pin[q].latch; }
                    for (int k = 0; k < np; k++) if (port[k] == port[at]) pin[k].latch = seen[k];
                }
                pin[at].latch = a[at] - 1; was_set[at] = 1;
                for (int k = 0; k < np; k++) if (net[k] == net[at]) want[k] = a[at] - 1;
                for (int k = 0; k < np; k++) if (level(k) != want[k]) harm |= 16;
            }
            for (int k = 0; k < np; k++) {
                const Pin *p = &pin[k];
                int out = role[k] == OUT || (role[k] == FREE && unused == DRIVE_LOW);
                if (role[k] == OUT && !was_set[k] && level(k) != safe[k] && !left_alone(k)) harm |= 1;
                if (fight(k)) harm |= 128;
                if (!as_left(k)) began[k] = 0;
                if (role[k] == OUT && level(k) == safe[k] && drives(p)) left_driving[k] = 0;      /* from here on it has to stay there */
                if (!out && drives(p) && !(left_driving[k] && p->latch == first[k].latch)) harm |= 32;
                if (!out && !drives(p)) left_driving[k] = 0;              /* it has stopped, and must not begin again */
                if (role[k] == DEBUG && (p->dir != reset[k].dir || p->pull != reset[k].pull)) harm |= 64;
            }
        }
        programs++; harmed += harm != 0;
        for (int k = 1, two = 0; k < np; k++) for (int q = 0; q < k && !two; q++) if (net[q] == net[k]) { shared++; two = 1; }
        for (int q = 0; q < 8; q++) count[q] += harm >> q & 1;
        if (harm && harmed <= 1) printf("harm %d in program %d\n", harm, id);
    }
    printf("programs %ld, with harm %ld (output left its safe level %ld, pin of another not as behind a reset %ld, a read pin floats %ld, wrong at the end of the start %ld, "
           "set moved another pin %ld, a pin drives that must not %ld, debug port cut %ld, two pins of a net fight %ld), %ld with two pins on a net\n", programs, harmed, count[0], count[1], count[2], count[3], count[4], count[5], count[6], count[7], shared);
    return 0;
}
