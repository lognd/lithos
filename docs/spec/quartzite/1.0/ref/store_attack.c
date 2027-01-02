/* The second program for page 15a of quartzite 1.0: the stored record, written a second time from the words of the page, and a machine for it.
   usage: gcc -O2 -o store_attack store_attack.c
          store_attack steps                       programs of store.py on stdin, their results on stdout
          store_attack walk <seed> <histories> flash | eeprom [<n>]
                                                   histories of 60 starts on two pages of real words with a real checksum. The power is cut and errors
                                                   come at any step; a word that was cut reads as it likes, bit by bit, anew at each start.
                                                   Prints how many starts gave a record that they must not give. A start is not asked when a save went on
                                                   without a free mark and none has returned since. <n>: with a shorter rule: 1 the last mark is not set
                                                   again, 2 the record is not raised, 3 the number is one above the last mark, 4 nothing is stored and one
                                                   page is cleared only, 5 the head is not overwritten, 6 the mark comes before the record, 7 the same
                                                   record is believed without `done`, 8 a word that reads right already is not written, 9 the same record is
                                                   believed in a page without a free mark. */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { MOST = 16, LINE = 4096 };
typedef struct { int right, done, set[MOST]; long number; char record[32]; } Page;     /* one page as the start read it, and as this run has left it */
static Page page[2];
static int holder, certain, eeprom, marks, shorter, printing, bare;                    /* bare: a save went on without a free mark, and none has returned since */

/* ---- the memory: prints its steps, or carries them out ---- */
static void step(const char *what, int p, const char *part, int i, const char *record, long number);

static int next_free(const Page *p) { int i = marks; while (i > 0 && !p->set[i - 1]) i--; return i; }
static long next_level(const Page *p) { return p->number + 2L * next_free(p); }
static long own_level(const Page *p) { return next_level(p) - 2; }
static int counts(const Page *p) { return p->right && next_free(p) > 0; }

static void find(void) {
    holder = -1; certain = 0;
    for (int p = 0; p < 2; p++) if (counts(&page[p]) && (holder < 0 || own_level(&page[p]) > own_level(&page[holder]))) holder = p;
}

static void set_mark(int p, int i) { step("zero", p, "mark", i, 0, 0); page[p].set[i] = 1; }

static void empty(int p) {                                                       /* step 3 */
    if (shorter != 5) { step("zero", p, "head", 0, 0, 0); page[p].right = 0; }
    if (!eeprom) step("erase", p, "", 0, 0, 0);
    else {
        step("erase", p, "done", 0, 0, 0);
        for (int k = 0; k < marks; k++) { step("erase", p, "mark", marks - 1 - k, 0, 0); page[p].set[marks - 1 - k] = 0; }
    }
    page[p].right = 0; page[p].done = 0; memset(page[p].set, 0, sizeof page[p].set);
}

static void save(const char *record) {
    int to; long number;
    if (certain && holder >= 0 && !strcmp(page[holder].record, record)) return;
    certain = 0;
    if (holder < 0) {
        to = 0; number = 1;
        if (shorter != 4) empty(1);
        empty(0);
    } else {
        Page *mine = &page[holder], *other = &page[1 - holder];
        to = 1 - holder;
        if (shorter != 1) set_mark(holder, next_free(mine) - 1);
        while (shorter != 2 && other->right && next_level(other) > own_level(mine)) {
            if (next_free(mine) == marks) { bare = 1; break; }
            set_mark(holder, next_free(mine));
        }
        int full = next_free(mine) == marks;
        if (!strcmp(mine->record, record) && (mine->done || shorter == 7) && (!full || shorter == 9)) { certain = 1; return; }
        empty(to);
        if (eeprom && !full) for (int i = next_free(mine); i > 0; i--) { step("erase", holder, "mark", i, 0, 0); mine->set[i] = 0; }
        number = shorter == 3 ? own_level(mine) + 1 : next_level(mine) + 1;
    }
    if (shorter == 6) set_mark(to, 0);
    step("write", to, "record", 0, record, 0);
    step("write", to, "head", 0, record, number);
    page[to].right = 1; page[to].number = number; strcpy(page[to].record, record);
    if (shorter != 6) set_mark(to, 0);
    holder = to;
    step("zero", to, "done", 0, 0, 0); page[to].done = 1;
    certain = 1;
}

/* ---- the machine: words with bits ---- */
typedef struct { uint64_t is, was; int loose; } Word;                            /* loose: reads as `was`, as `is` or as something between, anew at each start */
enum { FIRM, PROGRAM, REWRITE, ERASE };
static Word cell[2][64];
static uint64_t seed;
static int words_of_record, words_of_head, bits_of_word, error_at, now, often;
static uint64_t full_word;
static jmp_buf power, fault;
static uint64_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed * 0x2545F4914F6CDD1DULL; }
static int one_in(int n) { return rnd() % n == 0; }

static uint32_t crc(const uint8_t *b, int n) {
    uint32_t c = ~0u;
    while (n--) { c ^= *b++; for (int k = 0; k < 8; k++) c = c >> 1 ^ (c & 1 ? 0xEDB88320u : 0); }
    return ~c;
}
static void head_of(const uint8_t *record, int n, const char *layout, uint32_t number, uint8_t *head) {        /* the number, then the checksum; the low byte first */
    static uint8_t all[2 * LINE];
    int k = strlen(layout);
    memcpy(all, layout, k); memcpy(all + k, record, n);
    for (int i = 0; i < 4; i++) all[n + k + i] = head[i] = number >> 8 * i;
    uint32_t sum = crc(all, n + k + 4);
    for (int i = 0; i < 4; i++) head[4 + i] = sum >> 8 * i;
}
static void put(Word *w, uint64_t v, int how, int cut) {
    if (cut) {
        if (how == PROGRAM && !w->loose && (w->is & v) == w->is) return;         /* the bits are programmed already */
        w->was = w->loose ? (w->was & w->is) | (rnd() & (w->was ^ w->is)) : w->is; w->is = v;
        w->loose = how > w->loose ? how : w->loose;
    } else { w->is = v; w->loose = FIRM; }
}
static uint64_t reads(const Word *w, int regime, int *bad) {
    uint64_t mix = rnd() & rnd();
    int k = regime ? regime - 1 : (int)(rnd() % 5);
    if (!w->loose) return w->is;
    if (k == 0) return w->was;
    if (k == 1) return w->is;
    if (k == 2 && w->loose != PROGRAM) return full_word;
    if (k == 3 && !eeprom) *bad = 1;                                             /* the error code of a flash word does not fit */
    if (w->loose == ERASE && !eeprom && one_in(3)) return 0;                     /* some flashes program a page before they erase it */
    return ((w->was & mix) | (w->is & ~mix) | (w->loose != PROGRAM ? rnd() & rnd() : 0)) & full_word;
}
static int serial(const char *record) { return atoi(record); }
static void content(int id, uint8_t *b) { for (int k = 0; k < words_of_record * bits_of_word / 8; k++) b[k] = (uint8_t)(id >> k % 3 * 8) ^ (k > 2 ? k * 37 : 0); }

static void step(const char *what, int p, const char *part, int i, const char *record, long number) {
    if (printing) {
        printf("= %s %c%s%s", what, "ab"[p], *part ? " " : "", part);
        if (!strcmp(part, "mark")) printf(" %d", i);
        if (!strcmp(part, "record")) printf(" %s", record);
        if (*what == 'w' && !strcmp(part, "head")) printf(" %ld", number);
        printf("\n");
        if (++now == error_at) longjmp(fault, 1);
        return;
    }
    uint8_t b[256] = {0};
    int bytes = words_of_record * bits_of_word / 8, wide = bits_of_word / 8, from = 0, n = 1, at_head = words_of_record, at_done = at_head + words_of_head, none;
    if (record) { content(serial(record), b); head_of(b, bytes, "Walk{n:u32}", number, b + bytes); }
    if (!*part) n = at_done + 1 + marks;
    else if (!strcmp(part, "record")) n = words_of_record;
    else if (!strcmp(part, "head")) { from = at_head; n = words_of_head; }
    else from = !strcmp(part, "done") ? at_done : at_done + 1 + i;
    int cut = one_in(often), error = !cut && one_in(3 * often), last = (cut || error) && *part ? (int)(rnd() % n) : -1;
    for (int k = 0; k < n; k++) {
        Word *w = &cell[p][from + k];
        uint64_t v = *what == 'e' ? full_word : 0;
        if (*what == 'w') memcpy(&v, b + (from + k) * wide, wide);
        if (shorter == 8 && *what == 'w' && eeprom && k != last && reads(w, 0, &none) == v) continue;
        if (*what == 'w' && !eeprom && (w->loose || w->is != full_word)) { fprintf(stderr, "the flash refuses\n"); exit(3); }
        put(w, v, *what == 'z' ? PROGRAM : *what == 'e' ? ERASE : eeprom ? REWRITE : PROGRAM, *part ? k == last : cut || error);
        if (k == last) break;
    }
    if (cut) longjmp(power, 1);
    if (error) longjmp(fault, 1);
    if (one_in(3 * often)) longjmp(power, 1);
}

static void look(void) {                                                         /* a start: each word is read once */
    for (int p = 0; p < 2; p++) {
        uint8_t b[256] = {0}, want[256] = {0}, head[8];
        int bad = 0, none, bytes = words_of_record * bits_of_word / 8, wide = bits_of_word / 8, regime = one_in(3) ? 1 + rnd() % 2 : 0;
        for (int k = 0; k < words_of_record + words_of_head; k++) { uint64_t v = reads(&cell[p][k], regime, &bad); memcpy(b + k * wide, &v, wide); }
        uint32_t number = b[bytes] | b[bytes + 1] << 8 | b[bytes + 2] << 16 | (uint32_t)b[bytes + 3] << 24;
        head_of(b, bytes, "Walk{n:u32}", number, head);
        page[p].right = !bad && !memcmp(head, b + bytes, 8);
        page[p].number = number;
        int id = b[0] | b[1] << 8 | b[2] << 16;
        content(id, want);
        if (page[p].right && memcmp(b, want, bytes)) { fprintf(stderr, "the checksum let a wrong record pass\n"); exit(3); }
        sprintf(page[p].record, "%d", id);
        page[p].done = reads(&cell[p][words_of_record + words_of_head], 0, &none) != full_word;
        for (int i = 0; i < marks; i++) page[p].set[i] = reads(&cell[p][words_of_record + words_of_head + 1 + i], 0, &none) != full_word;
    }
    find();
}

static long harm, starts, returned, stopped, unasked;
static int allowed[MOST * 32], n, id, broken, start, history, value, left;             /* static: they outlive a longjmp */

static int walk(int histories) {
    bits_of_word = eeprom ? 8 : 64; full_word = eeprom ? 0xFF : ~0ULL;
    words_of_record = eeprom ? 5 : 3; words_of_head = eeprom ? 8 : 1;
    for (history = 0; history < histories; history++) {
        n = id = broken = bare = 0;
        marks = 2 + rnd() % 8;
        often = 2 + rnd() % 14;                                                  /* one step in so many is cut */
        for (int p = 0; p < 2; p++) for (int k = 0; k < 64; k++) cell[p][k] = (Word){full_word, full_word, FIRM};
        allowed[n++] = 0;                                                        /* 0: nothing is stored */
        for (start = 0; start < 60 && !broken; start++) {
            starts++;
            if (setjmp(power)) { stopped++; continue; }
            look();
            for (left = rnd() % 4; left >= 0; left--) {
                int got = holder < 0 ? 0 : serial(page[holder].record), ok = 0;
                for (int k = 0; k < n; k++) ok |= allowed[k] == got;
                unasked += bare;
                if (!ok && !bare) { harm++; broken = 1; break; }
                if (!left) break;
                value = got && one_in(3) ? got : one_in(4) ? allowed[rnd() % n] : 0;             /* the same again, or one that was cut off */
                if (!value) value = ++id;
                static char record[32];
                sprintf(record, "%d", value);
                if (n == MOST * 32) { memmove(allowed + 1, allowed + 2, (n - 2) * sizeof *allowed); n--; }
                allowed[n] = value; n = n + 1;                                   /* from here on a start may give it */
                if (setjmp(fault)) continue;
                save(record);
                allowed[0] = value; n = 1; bare = 0; returned++;
            }
        }
    }
    printf("%ld starts, %ld saves returned, %ld cut, %ld times not asked for want of marks: %ld starts gave a wrong record\n", starts, returned, stopped, unasked, harm);
    return harm > 0;
}

static void one_head(char *line) {                                               /* head <bytes> of <layout> number <n> */
    static uint8_t record[LINE];
    uint8_t head[8];
    char layout[LINE] = "", *w = strtok(line, " \n");
    int n = 0;
    while ((w = strtok(0, " \n")) && strcmp(w, "of")) record[n++] = strtoul(w, 0, 16);
    strcpy(layout, strtok(0, " \n")); strtok(0, " \n");
    head_of(record, n, layout, strtoul(strtok(0, " \n"), 0, 10), head);
    printf("=");
    for (int i = 0; i < 8; i++) printf(" %02x", head[i]);
    printf("\n");
}

static void one_time(const char *line) {                                         /* counted from the words of the page: two pages are cleared, or one and all that step 1 and 3 can add */
    char kind[16]; long m, n, e, w, b = 0;
    int fields = sscanf(line, "time %15s %ld record %ld erase %ld %*s %ld both %ld", kind, &m, &n, &e, &w, &b);
    if (fields < 5) return;
    long more = m > 2 ? 2 : m - 1;                                               /* marks that raise the record; on an EEPROM the longest way leaves one free */
    if (*kind == 'f') { printf("= first %ld later %ld\n", 2 * e + (n + 5) * w, e + (n + 5 + more) * w); return; }
    long best = 0;
    for (long k = 0; k < 3; k++) for (long back = 0; back < m; back++) {         /* k marks raise it, `back` marks are taken back */
        int full = back == 0, fits = full ? k < m : k < back;
        long t = (1 + k + 8 + 2) * w + (1 + m + back) * e + (n + 8) * b;
        if (fits && t > best) best = t;
    }
    printf("= first %ld later %ld\n", (16 + 2) * w + 2 * (1 + m) * e + (n + 8) * b, best);
}

static void steps(void) {
    static char line[LINE], w[6][32];
    printing = 1;
    while (fgets(line, LINE, stdin)) {
        if (!strncmp(line, "head ", 5)) { one_head(line); continue; }
        if (!strncmp(line, "time ", 5)) { one_time(line); continue; }
        int n = sscanf(line, "%31s %31s %31s %31s %31s %31s", w[0], w[1], w[2], w[3], w[4], w[5]);
        if (n < 1) { printf("\n"); continue; }
        if (!strcmp(w[0], "memory")) { eeprom = w[1][0] == 'e'; marks = atoi(w[2]); memset(page, 0, sizeof page); holder = -2; }
        if (!strcmp(w[0], "page") && n == 6) {
            Page *p = &page[w[1][0] - 'a'];
            p->right = 1; strcpy(p->record, w[2]); p->number = atol(w[3]); p->done = w[4][0] == '0';
            for (int i = 0; i < marks; i++) p->set[i] = w[5][i] == '0';
        }
        if (!strcmp(w[0], "save") || !strcmp(w[0], "start")) {
            if (holder == -2) { find(); printf("= load %s\n", holder < 0 ? "none" : page[holder].record); }
            if (w[0][1] == 't') continue;
            now = 0; error_at = n > 3 ? atoi(w[3]) : -1;
            char record[32]; strcpy(record, w[1]);
            if (setjmp(fault)) printf("= error Failed\n"); else { save(record); printf("= saved\n"); }
            printf("= load %s\n", holder < 0 ? "none" : page[holder].record);
        }
    }
}

int main(int n, char **a) {
    if (n == 2 && !strcmp(a[1], "steps")) { steps(); return 0; }
    if (n < 5 || strcmp(a[1], "walk")) { fprintf(stderr, "see the head of store_attack.c\n"); return 2; }
    seed = strtoull(a[2], 0, 10) * 0x9E3779B97F4A7C15ULL + 1; eeprom = a[4][0] == 'e'; shorter = n > 5 ? atoi(a[5]) : 0;
    return walk(atoi(a[3]));
}
