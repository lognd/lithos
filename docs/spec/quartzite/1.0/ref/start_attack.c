/* The second program for page 15 of quartzite 1.0: the start, written a second time from the words of the page, and a RAM of bytes for it.
   usage: gcc -O2 -o start_attack start_attack.c
          start_attack steps                            programs of start.py on stdin, their results on stdout
          start_attack walk <seed> <events> [<n>]       runs and starts on four chips; a reset comes behind any byte that is stored, and a loss of power
                                                        leaves some bytes as they were and others at random. Prints how often a program was told a
                                                        wrong cause, a wrong record or a wrong number of starts. <n>: with a shorter rule: 1 the note
                                                        lies in the RAM once, 2 without a check, 3 the start takes the record away when it has read
                                                        it, 4 a start that fails writes over a record that waits, 5 the note comes behind the count,
                                                        6 the count begins behind the mark. */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { G474, RP2040, ATMEGA, UNO };
enum { POWER, DIP, PIN, PROBE, DOG, OTHER, PATH, ENDS };
enum { NOTHING, PANIC, POWERED, WATCHDOG, PINNED, UNKNOWN };
static const char *const chips[] = {"g474", "rp2040", "atmega", "uno"}, *const ends[] = {"power", "dip", "pin", "probe", "watchdog", "other"};
static const char *const causes[] = {"nothing", "panic", "power", "watchdog", "pin", "unknown"};
static const char *const kinds[] = {"place", "late", "index", "not_alive", "processor_fault", "stack_full"};

/* the RAM that a reset keeps: the note twice (step, cause, seen, 0, check), the record (kind, 0, number, sum, mark), and the count of starts */
enum { NOTE = 0, AGAIN = 8, KIND = 16, NUMBER = 18, SUM = 20, MARK = 24, STARTS = 25, SIZE = 26 };
static uint8_t ram[SIZE];
static int chip, record_kept, shorter, risky, often = 9, behind;                 /* behind: the last store of step 1 or of a panic, see `stores` */
enum { ALL, FIRST, RECORD, NOTED, COUNTED, WORDS };                              /* the flags are the last store of step 1, the mark that of a panic */
static const char *const stores[] = {"", "nothing", "record", "note", "count", "words", "mark", "flags"};
static unsigned bits;                                                            /* the flags of the chip: one bit for each end that shows, see `raise` */
static uint64_t seed = 88172645463325252ULL;
static jmp_buf off;
static uint64_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed * 0x2545F4914F6CDD1DULL >> 11; }

static uint32_t crc(uint32_t c, const uint8_t *b, int n) {
    while (n--) { c ^= *b++; for (int k = 0; k < 8; k++) c = c >> 1 ^ (c & 1 ? 0xEDB88320u : 0); }
    return c;
}
static void store(int at, const void *from, int n) {
    for (int k = 0; k < n; k++) { ram[at + k] = ((const uint8_t *)from)[k]; if (risky && rnd() % often == 0) longjmp(off, 1); }
}
static uint32_t word(int at) { uint32_t v; memcpy(&v, ram + at, 4); return v; }
static uint32_t check(uint32_t note) { return ~crc(crc(~0u, (const uint8_t *)"note", 4), (uint8_t *)&note, 4); }

/* the note */
static int note_right(int at) { return shorter == 2 ? ram[at] < 10 && ram[at + 1] < 6 : word(at + 4) == check(word(at)); }
static void put_note(int step, int cause, int seen) {
    uint32_t v = step | cause << 8 | seen << 16, c = check(v);
    for (int at = NOTE; at <= (shorter == 1 ? NOTE : AGAIN); at += 8) { store(at, &v, 4); store(at + 4, &c, 4); }
}
static int get_note(void) { return note_right(NOTE) ? NOTE : shorter != 1 && note_right(AGAIN) ? AGAIN : -1; }

/* the record */
static uint32_t sum(void) { return ~crc(~0u, ram + KIND, 4); }
static int waits_whole(void) { return record_kept && ram[MARK] == 1 && word(SUM) == sum(); }
static void put_record(int kind, int number) {
    uint8_t zero = 0, one = 1, k[4] = {kind, 0, number, number >> 8};
    store(MARK, &zero, 1);
    store(KIND, k, 4);
    uint32_t s = sum(); store(SUM, &s, 4);
    if (shorter != 6) store(STARTS, &zero, 1);
    if (behind == WORDS) return;
    store(MARK, &one, 1);
    if (shorter == 6) store(STARTS, &zero, 1);
}

/* the chip: what a reset leaves in its flags, and what they say. A bit for each end; the pin of a G474 shows with every one */
static void raise(int end) {
    if (chip == UNO) return;
    if (chip == RP2040) {
        unsigned chip_level = bits & (1u << POWER | 1u << PIN | 1u << PROBE);
        if (end == DOG || end == PATH) bits = chip_level | 1u << end;
        else bits = 1u << (end == DIP ? POWER : end);
        return;
    }
    if (chip == ATMEGA) { bits |= 1u << (end == PROBE ? PIN : end == PATH ? DOG : end); return; }
    bits |= 1u << PIN | 1u << (end == PATH ? PROBE : end);
}
static int says(void) {
    static const int by_chip[3][6] = {{POWER, DIP, DOG, PROBE, OTHER, PIN}, {DOG, PATH, POWER, PIN, PROBE, -1}, {POWER, DIP, DOG, PIN, -1, -1}};
    if (chip == UNO) return UNKNOWN;
    for (int k = 0; k < 6 && by_chip[chip][k] >= 0; k++) if (bits >> by_chip[chip][k] & 1) switch (by_chip[chip][k]) {
        case POWER: case DIP: return POWERED;
        case DOG: return WATCHDOG;
        case PATH: return PANIC;
        case PROBE: return chip == G474 && !record_kept ? PANIC : PINNED;
        case PIN: return PINNED;
        default: return UNKNOWN;
    }
    return UNKNOWN;
}

/* ---- the program ---- */
static void panic(int kind, int number) {
    int n = get_note(), step = n < 0 ? 0 : ram[n], seen = n < 0 ? 1 : ram[n + 2];
    if (!record_kept) return;
    if (shorter != 4 && waits_whole() && (ram[STARTS] == 0 || (step && !seen))) return;
    put_record(kind, number);
}
static void begin(void) {
    int n = get_note(), step = n < 0 ? 0 : ram[n], cause = n < 0 ? 0 : ram[n + 1], seen = n < 0 ? 1 : ram[n + 2], now = says();
    if (behind == FIRST) return;
    if (n == AGAIN) store(NOTE, ram + AGAIN, 8);
    if (n == NOTE && shorter != 1) store(AGAIN, ram + NOTE, 8);
    if (waits_whole() && ram[STARTS] == 0) { seen = 0; if (!step) now = PANIC; }
    else if (record_kept && step >= 2 && (seen || !waits_whole()) && (bits == 0 || bits >> DOG & 1)) { put_record(0, step); seen = 0; }
    if (behind == RECORD) return;
    if (!step) cause = now;
    uint8_t more = ram[STARTS] < 255 ? ram[STARTS] + 1 : 255;
    if (shorter == 5) store(STARTS, &more, 1);
    put_note(1, cause, seen || !waits_whole());
    if (behind == NOTED) return;
    if (shorter != 5) store(STARTS, &more, 1);
    if (behind == COUNTED) return;
    if (chip != RP2040) { bits = 0; if (risky && rnd() % often == 0) longjmp(off, 1); }
}
static void reach(int step) { int n = get_note(); put_note(step, ram[n + 1], ram[n + 2]); }

typedef struct { int cause, kind, number, starts; } Told;                        /* kind -1: no record */
static Told end(void) {
    int n = get_note(), whole = waits_whole();
    Told t = {ram[n + 1], whole ? ram[KIND] : -1, whole ? ram[NUMBER] | ram[NUMBER + 1] << 8 : 0, whole ? ram[STARTS] : 0};
    if (shorter == 3) ram[MARK] = 0;
    put_note(0, 0, 1);
    return t;
}

/* ---- the lists of blocks: every action asks for what it needs, and gets it first ---- */
static char list[64][40], on[64][24]; static int listed, clocks;
static void act(int step, const char *what) { sprintf(list[listed++], "%d %s", step, what); }
static void ask(int step, const char *block) {
    char b[40];
    if (chip == ATMEGA || chip == UNO) return;
    for (int k = 0; k < clocks; k++) if (!strcmp(on[k], block)) return;
    strcpy(on[clocks++], block); sprintf(b, "clock %s", block); act(step, b);
}
static void ask_port(int step, const char *pin) { char b[8] = "gpio?"; b[4] = pin[1]; ask(step, chip == RP2040 ? "io" : b); }
static void blocks(char line[][160], int n) {
    static char w[24][24], name[24][24], pin[24][24]; int used = 0, dog = 0, st = 0, parts = 0, own = 0, any = 0;
    char all[200] = "compare chip", mine[200] = "pins";
    listed = clocks = 0;
    act(1, "stack"); act(1, "stop"); act(1, "cause");
    for (int i = 1; i < n; i++) dog |= !strcmp(line[i], "watchdog"), st |= !strcmp(line[i], "store"), parts |= !strcmp(line[i], "parts");
    if (dog) act(2, "watchdog startup"); else if (chip >= ATMEGA) act(2, "watchdog off");
    act(3, "values");
    for (int pass = 0; pass < 3; pass++) {
        if (pass == 0) { if (chip >= ATMEGA) act(4, "eeprom"); if (chip == RP2040) ask(4, "sysinfo"); }
        if (pass == 1) { act(4, all); if (chip == G474) ask(5, "pwr"); if (chip == RP2040) ask(5, "pll_sys"); act(5, "speed"); }
        if (pass == 2 && own) act(6, mine);
        for (int i = 1; i < n; i++) {
            char copy[160]; int c = 0;
            strcpy(copy, line[i]);
            for (char *t = strtok(copy, " "); t; t = strtok(0, " ")) strcpy(w[c++], t);
            if (pass == 0 && !strcmp(w[0], "identity")) for (int k = 1; k < c; k++) { ask_port(4, w[k]); strcat(strcat(all, " "), w[k]); }
            if (pass == 1 && (!strcmp(w[0], "input") || !strcmp(w[0], "output"))) { ask_port(6, w[1]); strcat(strcat(mine, " "), w[1]); own = 1; }
            if (pass == 2 && !strcmp(w[0], "pin")) { strcpy(pin[used], w[1]); strcpy(name[used++], w[2]); }
            if (pass == 2 && !strcmp(w[0], "block")) { pin[used][0] = 0; strcpy(name[used++], w[1]); }
        }
    }
    for (int i = 0; i < used; i++) {
        char set[64], pins[200] = "pins"; int first = 1, some = 0;
        for (int k = 0; k < i; k++) first &= strcmp(name[k], name[i]) != 0;
        if (!first) continue;
        any = 1;
        ask(7, name[i]); sprintf(set, "set %.40s", name[i]); act(7, set);
        for (int k = i; k < used; k++) if (!strcmp(name[k], name[i]) && pin[k][0]) { ask_port(7, pin[k]); strcat(strcat(pins, " "), pin[k]); some = 1; }
        if (some) { strcat(strcat(pins, " of "), name[i]); act(7, pins); }
    }
    if (st) act(7, "store");
    if (any) act(8, "drivers");
    if (parts) act(8, "parts");
    if (dog) { act(9, "kick"); act(9, "watchdog run"); act(9, "kick"); }
    if (chip == G474) ask(9, "tim6");
    act(9, "tick"); act(9, "sources"); act(9, "tasks");
    for (int k = 0; k < listed; k++) printf("= %s\n", list[k]);
}

static int find(const char *w, const char *const *names, int n) { for (int k = 0; k < n; k++) if (!strcmp(w, names[k])) return k; return -1; }

static void tell(char *w[], int n, int loud) {
    behind = n > 3 && !strcmp(w[n - 3], "behind") ? find(w[n - 2], stores, 8) : ALL;
    if (!strcmp(w[0], "start")) begin();
    if (n == 1) {
        Told t = end();
        if (!loud) return;
        if (t.kind < 0) printf("= .%s | none\n", causes[t.cause]);
        else printf("= .%s | %s %d starts %d\n", causes[t.cause], kinds[t.kind], t.number, t.starts);
        return;
    }
    if (!strcmp(w[0], "start") && atoi(w[1]) > 1) reach(atoi(w[1]));
    if (!strcmp(w[n - 1], "fails")) { panic(0, atoi(w[1])); raise(PATH); return; }
    if (!strcmp(w[1], "panic")) { panic(find(w[2], kinds, 6), atoi(w[3])); if (!behind) { raise(PATH); return; } }
    int e = find(w[n - 1], ends, 6);
    if (e == POWER) { for (int k = 0; k < SIZE; k++) ram[k] = rnd(); if (chip == RP2040) bits = 0; }
    raise(e);
}

static void steps(void) {
    static char line[64][160]; int n = 0;
    for (char *got = line[0]; ; ) {
        got = fgets(line[n], 160, stdin);
        if (got) line[n][strcspn(line[n], "\n")] = 0;
        if (got && line[n][0]) { n++; continue; }
        if (n) {
            int past = 0;
            chip = find(line[0] + 5, chips, 4); record_kept = 1; bits = 0; memset(ram, 0xA5, SIZE);
            for (int i = 1; i < n; i++) { record_kept &= strcmp(line[i], "no record") != 0; past |= !strncmp(line[i], "run", 3) || !strncmp(line[i], "start", 5) || !strncmp(line[i], "repeat", 6); }
            if (!past) blocks(line, n);
            else for (int i = 1; i < n; i++) {
                char *w[12]; int c = 0, times = 1, from = 0;
                if (!strcmp(line[i], "no record")) continue;
                for (char *t = strtok(line[i], " "); t; t = strtok(0, " ")) w[c++] = t;
                if (!strcmp(w[0], "repeat")) { times = atoi(w[1]); from = 2; }
                while (times--) tell(w + from, c - from, times == 0);
            }
            printf("\n");
        }
        n = 0;
        if (!got) return;
    }
}

/* ---- the walk: the truth is kept beside the RAM ---- */
static long tried, ended, told_records, wrong_cause, wrong_record, wrong_count, events;
static struct { int may, kind, number, least, most, known; } truth;              /* may: a bit for each cause that a program may be told; kind and number: the record
                                                                                    that it has to be told, or NONE; known: the one that a program has seen */
static int running, step, stood, begun, owed, waited, gave_up, e, was_kind, was_number, given;      /* static: they outlive a longjmp */
enum { NONE = -1, ANY = -2 };                                                    /* ANY: the power was lost, and the RAM kept a part of its words */

static int some_reset(int dog) {                                                 /* no loss of power, and the watchdog only where it can be on */
    do e = 1 + rnd() % 5; while ((e == DOG && !dog) || (e == OTHER && (chip == ATMEGA || chip == RP2040)));
    return e;
}
static void owe(int kind, int number) { truth.kind = kind; truth.number = number; truth.least = truth.most = 0; }
static void power_goes(void) {                                                   /* each byte stays as it was or reads at random */
    int some = 1 + rnd() % 4;
    for (int k = 0; k < SIZE; k++) if (rnd() % 4 < (unsigned)some) ram[k] = rnd();
    if (chip == RP2040) bits = 0;
    raise(POWER);
    truth.may |= 1 << says() | waits_whole() << PANIC; owe(ANY, 0);              /* a record can outlive its count, and then it looks new */
}
static void run_ends(void) {
    e = rnd() % 8 ? some_reset(1) : POWER; given = 0;
    truth.may = 0; owe(NONE, 0);
    if (e == POWER) { power_goes(); running = 0; return; }
    running = 0;
    if (e != POWER && rnd() % 3 == 0) {                                                          /* a panic; when its path is cut off, the reset that does it counts */
        was_kind = 1 + rnd() % 5; was_number = rnd() % 60000;
        if (!setjmp(off)) { panic(was_kind, was_number); given = 1; }
        e = given ? PATH : some_reset(1);
        if (waits_whole() && ram[KIND] == was_kind && word(KIND) >> 16 == (uint32_t)was_number) { owe(was_kind, was_number); truth.may = 1 << PANIC; }
    }
    raise(e);
    if (!truth.may) truth.may = 1 << says();
}
static int waiting(void) { int n = get_note(); return waits_whole() && n >= 0 && (ram[STARTS] == 0 || !ram[n + 2]); }
static void start_ends(int by) {                                                 /* a start is cut off by this reset, or its step has given up */
    if (by == POWER) { power_goes(); return; }
    raise(by);
    if (!begun) truth.may |= 1 << says();                                        /* the note may still be the old one, and the flags show both resets */
    if (truth.kind >= 0) { truth.least += begun; truth.most++; }
    if (truth.kind == 0 && !begun && !waited && !waiting() && bits && !(bits >> DOG & 1)) owe(NONE, 0);  /* this reset hides that the watchdog came */
    if (record_kept && !owed && stood >= 2 && (by == DOG || !bits || (gave_up && waits_whole() && ram[STARTS] == 0))) owe(0, stood);
}
static void start_once(void) {
    tried++; begun = gave_up = 0; step = stood = 1; owed = truth.kind != NONE;
    waited = waiting();
    if (setjmp(off)) {
        e = some_reset(step > 1);
        if (stood < step && step < 10 && ram[get_note()] == step) stood = step;  /* the note of this step was there, once at least */
        if (step < 10 || ram[get_note()]) { start_ends(e); return; }
        if (truth.kind != NONE) truth.known = truth.kind == ANY ? (int)(ram[KIND] << 16 | word(KIND) >> 16) : truth.kind << 16 | truth.number;
        raise(e); truth.may = 1 << says(); owe(NONE, 0);                         /* the start was over already, and the tasks had begun */
        return;
    }
    begin(); begun = 1;
    for (step = 2; step <= 9; step++) {
        reach(step); stood = step;
        if (rnd() % 16 == 0) { start_ends(rnd() % 6 ? some_reset(1) : POWER); return; }
        if (rnd() % 16 == 0) {                                                   /* a wait of this step passes its limit */
            given = 0; gave_up = 1;
            if (!setjmp(off)) { panic(0, step); given = 1; }
            start_ends(given ? PATH : some_reset(1));
            return;
        }
    }
    Told t = end();
    ended++; running = 1;
    wrong_cause += !(truth.may >> t.cause & 1);
    int told = t.kind < 0 ? NONE : t.kind << 16 | t.number;
    if (truth.kind == NONE) wrong_record += told != NONE && told != truth.known;
    truth.known = told;
    if (truth.kind < 0) return;
    told_records++;
    if (t.kind != truth.kind || t.number != truth.number) wrong_record++;
    else wrong_count += t.starts < (truth.least < 254 ? truth.least + 1 : 255) || t.starts > truth.most + 1;
}
static void walk(void) {
    risky = 1;
    for (long k = 0; k < events; k++) {
        if (k % 200 == 0) {                                                      /* another chip */
            chip = rnd() % 4; record_kept = rnd() % 5 > 0; bits = 0; running = 0; truth.may = 0;
            often = 30 << 2 * (rnd() % 4);
            for (int i = 0; i < SIZE; i++) ram[i] = rnd();
            power_goes();
        }
        if (running) run_ends(); else start_once();
    }
    printf("%ld starts, %ld came to their end, %ld with a record to tell: %ld wrong causes, %ld wrong records, %ld wrong counts\n", tried, ended, told_records, wrong_cause, wrong_record, wrong_count);
}

int main(int n, char **a) {
    if (n == 2 && !strcmp(a[1], "steps")) { steps(); return 0; }
    if (n < 4 || strcmp(a[1], "walk")) { fprintf(stderr, "see the head of start_attack.c\n"); return 2; }
    seed = strtoull(a[2], 0, 10) * 0x9E3779B97F4A7C15ULL + 1; shorter = n > 4 ? atoi(a[4]) : 0;
    events = atol(a[3]);
    walk();
    return wrong_cause + wrong_record + wrong_count > 0;
}
