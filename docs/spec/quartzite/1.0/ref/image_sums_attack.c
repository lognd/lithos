/* Second program for page 24. It knows no sum over levels and no rule for loops: it marks every byte and goes every way.

   Bytes: each row adds one to each of its bytes in a picture of the memory; the lowest byte that has not exactly one is the answer.
   Stack: a core with levels, interrupts, functions and calls, and a runtime. At every point of every context an interrupt of each higher
   level comes, on an Arm a fault too, and does the same again. Where a block starts a context, that one runs there at its own level, if it
   lies above the one that was interrupted. The contexts of a level also follow each other without a new entry, and the core remembers that
   one of them has used floats. The deepest address that the stack ever reaches is the answer.
   Time: a walk from the first block to a return that takes every edge, with a counter for each loop that says how often it has gone back
   since it was entered last. The same from the block that raises a mask to the one that restores it.

   gcc -O2 -o image_sums_attack image_sums_attack.c
   Reads the numbers of images with the answers of the reference, as image_sums_attack.py writes them, and prints each one that differs. */
#include <stdio.h>
#include <string.h>

#define F 12
#define B 40
#define C 10
#define R 160
typedef struct { int bound, up, down, at, size, least, most, reads, calls, starts, depth, end, n, to[3]; } Block;
typedef struct { int at, size; } Piece;
static struct { int c, frame, floats, budget, n, np; Block b[B]; Piece p[R]; } f[F];
static struct { int level, entry, started; } c[C];
static struct { int at, size, fn, free; } row[R];
static Piece memory[4];
static int nf, nc, nm, nr, arm, line, waits, image;
static long steps;

/* ---- the bytes */

static int wrong(const Piece *place, int n, const Piece *part, int np, int *owners) {    /* the lowest wrong address, or -1 */
    static unsigned char picture[1 << 16];
    int lowest = -1;
    for (int k = 0; k < n; k++) {
        memset(picture, 0, place[k].size);
        for (int i = 0; i < np; i++) for (int x = 0; x < part[i].size; x++) {
            int at = part[i].at + x - place[k].at;
            if (at >= 0 && at < place[k].size) picture[at]++;
        }
        for (int x = 0; x < place[k].size; x++) if (picture[x] != 1) {
            if (lowest < 0 || place[k].at + x < lowest) { lowest = place[k].at + x; *owners = picture[x]; }
            break;
        }
    }
    for (int i = 0; i < np; i++) for (int x = 0; x < part[i].size; x++) {
        int at = part[i].at + x, inside = 0;
        for (int k = 0; k < n; k++) inside |= at >= place[k].at && at < place[k].at + place[k].size;
        if (!inside && (lowest < 0 || at < lowest)) { lowest = at; *owners = -1; }
    }
    return lowest;
}

/* ---- the stack */

static int max(int a, int b) { return a > b ? a : b; }
static int enter(int level, int at, int low);
static int point(int level, int at, int used) {                      /* a context of this level stands here with the stack at this depth */
    int pushed = at + 2, most = at;
    if (arm) {
        for (pushed = at; pushed % 8; pushed++) ;
        for (int word = 0; word < (used ? 26 : 8); word++) pushed += 4;
        most = pushed;                                               /* a fault */
    }
    steps++;
    for (int l = level + 1; l < 8; l++) most = max(most, enter(l, pushed, level));
    return most;
}
static int function(int level, int g, int at, int *used, int low) {   /* low: the level that waits below for this interrupt or start to end */
    int most = point(level, at, *used);
    if (f[g].floats) *used = 1;
    most = max(most, point(level, at + f[g].frame, *used));
    for (int k = 0; k < f[g].n; k++) {
        int there = at + f[g].b[k].depth, x = f[g].b[k].starts;
        if (f[g].b[k].calls < 0 && x < 0) continue;
        most = max(most, point(level, there, *used));
        there += arm ? 0 : 2;
        if (x < 0) most = max(most, function(level, f[g].b[k].calls, there, used, low));
        else if (c[x].level > low) most = max(most, function(c[x].level, c[x].entry, there, used, c[x].level));
    }
    return most;
}
static int enter(int level, int at, int low) {                       /* an interrupt, or the reset: every context of this level that nobody starts */
    static int known[8][9][1 << 14], when[8][9][1 << 14];             /* nothing else decides what happens from here on */
    int most = 0;
    if (when[level][low + 1][at] == image) return known[level][low + 1][at];
    for (int x = 0; x < nc; x++) if (c[x].level == level && !c[x].started) {
        int used = 0;
        most = max(most, function(level, c[x].entry, at, &used, low));
        for (int y = 0; used && arm && y < nc; y++)                   /* another one follows, the interrupt is still the same */
            if (c[y].level == level && !c[y].started) most = max(most, function(level, c[y].entry, at, &used, low));
    }
    when[level][low + 1][at] = image;
    return known[level][low + 1][at] = most;
}

/* ---- the time */

static char around[F][B][B];                                         /* around[g][h][u]: every way from the first block to u passes h */
static int heads[F][B], nheads[F];
#define ROOM 625
static int memo[F][2][4][B][ROOM];                                    /* by function, end of the count, section or 0, block, counters */

static void reach(int g, int k, int without, char *seen) {
    if (k == without || seen[k]) return;
    seen[k] = 1;
    for (int i = 0; i < f[g].b[k].n; i++) reach(g, f[g].b[k].to[i], without, seen);
}
static int total(int g, int upper);
static int one(int g, int k, int upper) {
    Block *b = &f[g].b[k];
    int t = upper ? b->most : b->least;
    if (upper) {
        for (int x = b->at; x < b->at + b->size; x++) if (x == b->at || x % line == 0) t += waits;     /* byte by byte: a new line */
        for (int x = 0; x < b->reads; x++) t += waits;
    }
    if (b->calls >= 0) { int d = total(b->calls, upper); if (d < 0) return -1; t += d; }
    return t;
}
/* the longest way from the beginning of block k to a return, or to the restore of this section; -1: there is none */
static int walk(int g, int k, int upper, int section, int *count) {
    Block *b = &f[g].b[k];
    int key = 0, best = -1, here, saved;
    for (int i = 0; i < nheads[g]; i++) key = key * 5 + count[i];
    if (memo[g][upper][section][k][key] != -2) return memo[g][upper][section][k][key];
    steps++;
    here = one(g, k, upper);
    if (here < 0) return memo[g][upper][section][k][key] = -1;
    if (section ? b->down == section : b->end == 1) return memo[g][upper][section][k][key] = here;
    if (b->end == 3) { int again = one(g, 0, upper); if (again < 0) return memo[g][upper][section][k][key] = -1; here += again; }
    for (int e = 0; e < b->n; e++) {
        int h = b->to[e], i = 0, d;
        while (i < nheads[g] && heads[g][i] != h) i++;
        if (i < nheads[g]) {
            saved = count[i];
            if (around[g][h][k]) { if (f[g].b[h].bound == -2 || count[i] == f[g].b[h].bound) continue; count[i]++; }
            else count[i] = 0;
        }
        d = walk(g, h, upper, section, count);
        if (i < nheads[g]) count[i] = saved;
        if (d >= 0 && here + d > best) best = here + d;
    }
    return memo[g][upper][section][k][key] = best;
}
static int total(int g, int upper) {
    int count[B] = {0};
    return f[g].c ? f[g].budget : walk(g, 0, upper, 0, count);
}

/* ---- input */

static int number(void) { int n; if (scanf("%d", &n) != 1) n = -99; return n; }

int main(void) {
    long images = 0, bad = 0;
    int id;
    char word[8];
    while (scanf(" I %d %d %d %d %d %d %d %d", &id, &arm, &line, &waits, &nm, &nr, &nf, &nc) == 8) {
        if (nm > 4 || nr > R || nf > F || nc > C) return 2;
        int differs = 0;
        image++;
        for (int k = 0; k < nm; k++) { memory[k].at = number(); memory[k].size = number(); }
        for (int k = 0; k < nr; k++) { row[k].at = number(); row[k].size = number(); row[k].fn = number(); row[k].free = number(); }
        for (int g = 0; g < nf; g++) {
            f[g].c = number(); f[g].frame = number(); f[g].floats = number(); f[g].budget = number();
            f[g].n = number(); f[g].np = number();
            if (f[g].n > B || f[g].np > R) return 2;
            nheads[g] = 0;
            for (int k = 0; k < f[g].n; k++) {
                Block *b = &f[g].b[k];
                b->bound = number(); b->up = number(); b->down = number(); b->at = number(); b->size = number(); b->least = number(); b->most = number();
                b->reads = number(); b->calls = number(); b->starts = number(); b->depth = number(); b->end = number(); b->n = number();
                if (b->n > 3) return 2;
                for (int i = 0; i < b->n; i++) b->to[i] = number();
                if (b->bound != -1) heads[g][nheads[g]++] = k;
            }
            for (int k = 0; k < f[g].np; k++) { f[g].p[k].at = number(); f[g].p[k].size = number(); }
            if (nheads[g] > 4) return 2;
            for (int h = 0; h < f[g].n; h++) {
                char seen[B] = {0};
                reach(g, 0, h, seen);
                for (int u = 0; u < f[g].n; u++) around[g][h][u] = !seen[u];
            }
            int keys = 1;
            for (int i = 0; i < nheads[g]; i++) keys *= 5;
            for (int u = 0; u < 2; u++) for (int s = 0; s < 4; s++) for (int k = 0; k < f[g].n; k++) for (int q = 0; q < keys; q++) memo[g][u][s][k][q] = -2;
        }
        for (int x = 0; x < nc; x++) { c[x].level = number(); c[x].entry = number(); c[x].started = number(); }

        static Piece all[R];
        int owners = 0, at;
        for (int k = 0; k < nr; k++) { all[k].at = row[k].at; all[k].size = row[k].size; }
        at = wrong(memory, nm, all, nr, &owners);
        for (int k = 0; k < nr && at < 0; k++) if (row[k].fn >= 0 && !f[row[k].fn].c) at = wrong(&all[k], 1, f[row[k].fn].p, f[row[k].fn].np, &owners);
        /* the answers of the reference: X address owners | U memory bytes | K stack | T function least most | S function section least most | E */
        while (scanf(" %7s", word) == 1 && word[0] != 'E') {
            if (word[0] == 'X') {
                int a = number(), o = number();
                if ((a != at || o != owners) && !differs++ && bad < 5) printf("image %d: byte %d with %d, the reference says %d with %d\n", id, at, owners, a, o);
            } else if (at >= 0) {
                if (!differs++ && bad < 5) printf("image %d: byte %d has %d owners, the reference sees nothing\n", id, at, owners);
                while (scanf(" %7s", word) == 1 && word[0] != 'E') ;
                break;
            } else {
                int own[2] = {0, 0}, want[2], g = 0, s = 0, two = word[0] == 'T' || word[0] == 'S';
                if (word[0] != 'K') g = number();
                if (word[0] == 'S') s = number();
                want[0] = number(); want[1] = two ? number() : 0;
                if (word[0] == 'U') for (int x = 0; x < memory[g].size; x++) for (int k = 0; k < nr; k++)
                    own[0] += !row[k].free && memory[g].at + x >= row[k].at && memory[g].at + x < row[k].at + row[k].size;
                if (word[0] == 'K') for (int l = 0; l < 8; l++) own[0] = max(own[0], enter(l, 0, -1));
                for (int u = 0; u < 2 && two; u++) {
                    own[u] = s ? -1 : total(g, u);
                    for (int k = 0; k < f[g].n && s; k++) { int count[B] = {0}; if (f[g].b[k].up == s) own[u] = max(own[u], walk(g, k, u, s, count)); }
                }
                if (own[0] < 0 || own[1] < 0) own[0] = own[1] = -1;
                if ((own[0] != want[0] || own[1] != want[1]) && !differs++ && bad < 5)
                    printf("image %d, %s of %d (%d): %d %d, the reference says %d %d\n", id, word, g, s, own[0], own[1], want[0], want[1]);
            }
        }
        images++;
        bad += differs > 0;
    }
    printf("%ld images, %ld differ, %ld steps\n", images, bad, steps);
    return 0;
}
