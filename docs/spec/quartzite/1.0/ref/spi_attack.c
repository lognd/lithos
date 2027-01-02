/* The second program for 9d.3 of quartzite 1.0: the driver of an SPI transaction, written a second time from the words of the page, and a bus with a
   block that has two queues, and two parts that hear every edge: the clock of one rests low, that of the other high.
   usage: gcc -O2 -o spi_attack spi_attack.c
          spi_attack steps                         programs of spi.py on stdin, their results on stdout
          spi_attack walk <seed> <calls> [<n>]     calls one after another, to either part, with queues of 1, 4 and 8 bytes; others have the processor
                                                   between any two steps, now and then for the time of many bytes. A part takes a bit at one edge and gives
                                                   the next at the other. Prints how many calls gave a wrong byte, never ended or let
                                                   go of the part too early.
                                                   <n>: with a shorter rule: 1 a byte is given whenever there is room, 2 the select falls before the clock
                                                   line rests, 3 the select rises when the last byte has come, 4 one byte more is under way */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int shorter, printing;
static uint64_t seed;
static uint32_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return (uint32_t)(seed * 0x2545F4914F6CDD1DULL >> 33); }

/* ---- the block: a send queue, a shift register, a receive queue; half a bit is one tick ---- */
static int depth, tx[8], tx_n, rx[8], rx_n, shifting, half, moving, coming, level, idle_level;
/* ---- the parts ---- */
typedef struct { int rest, late, selected, seen, bits, in, address, writes, cells[128], heard[300], heard_n, out; } Part;
static Part parts[2];

static void hears(Part *p) {                                                     /* late: it takes a bit at the second edge, and gives one at the first */
    if (!p->selected) { p->seen = level; return; }
    if (level == p->seen) return;
    int first = level != p->rest;                                                /* the edge that leaves the rest level */
    p->seen = level;
    if (first != p->late) {
        p->in = (p->in << 1 | (moving >> 7 & 1)) & 255;
        if (++p->bits % 8 == 0) { if (p->bits == 8) p->address = p->in & 127; if (p->heard_n < 300) p->heard[p->heard_n++] = p->in; }
    } else {
        int k = p->bits;
        p->out = k < 8 ? 1 : p->cells[(p->address + k / 8 - 1) & 127] >> (7 - k % 8) & 1;
    }
}
static int miso(void) { for (int k = 0; k < 2; k++) if (parts[k].selected) return parts[k].out; return 1; }
static int now_part;
static void edge(int to) { level = to; hears(&parts[0]); hears(&parts[1]); }
static void tick(void) {
    int late = parts[now_part].late;
    if (!shifting) { if (!tx_n) return; moving = tx[0]; memmove(tx, tx + 1, sizeof tx - sizeof *tx); tx_n--; shifting = 1; half = coming = 0; return; }
    if (half < 16) {
        int first = half % 2 == 0, takes = first != late;
        if (late && first && half) moving <<= 1;                                 /* the data line changes at the edge that is not the one that counts */
        edge(first ? !idle_level : idle_level);
        if (takes) coming = coming << 1 | miso();
        if (!late && !first) moving <<= 1;
        half++;
        if (half == 15 + late && rx_n < depth) rx[rx_n++] = coming & 255;        /* else the byte is lost */
        else if (half == 15 + late) coming = -1;
        return;
    }
    shifting = 0;
}
static void away(void) { if (printing) return; for (uint32_t n = rnd() % 8 == 0 ? rnd() % 700 : rnd() % 6; n > 0; n--) tick(); }

/* ---- the driver ---- */
enum { ROOM = 1, BYTE = 2, BUSY = 4 };
static int status(void) { return (tx_n < depth ? ROOM : 0) | (rx_n ? BYTE : 0) | (shifting || tx_n ? BUSY : 0); }
static int out[300], out_n, want, given, taken, early, in[300];

static void begin(int part, const char *name, int rest) {
    if (printing) printf("= rest %s of %s\n= select %s\n", rest ? "high" : "low", name, name);
    else {
        if (shorter == 2) parts[part].selected = 1, parts[part].bits = 0;
        away();
        now_part = part; idle_level = rest; edge(rest);
        away();
        if (shorter != 2) parts[part].selected = 1, parts[part].bits = 0;
        if (!parts[part].late) parts[part].out = 1;
    }
    given = taken = 0;
}
static int look(int f, int byte, const char *name) {
    int all = out_n + want, before = given + taken;
    away();
    if (f & BYTE) {
        if (printing) printf("= take %02x\n", byte);
        else { byte = rx[0]; memmove(rx, rx + 1, sizeof rx - sizeof *rx); rx_n--; }
        in[taken++] = byte;
    }
    away();
    int under_way = given - taken, most = shorter == 1 ? 999 : depth + (shorter == 4);
    if (f & ROOM && given != all && under_way < most) {
        int b = given < out_n ? out[given] : 0;
        if (printing) printf("= give %02x\n", b); else tx[tx_n++] = b;
        given++;
    }
    if (taken < all || (f & BUSY && shorter != 3)) { if (printing && given + taken == before) printf("= wait\n"); return 0; }
    if (printing) printf("= release %s\n", name);
    else { early = level != parts[now_part].rest; parts[now_part].selected = 0; }             /* early: the last edge comes when nobody is selected */
    return 1;
}

static int walk(long calls) {
    long wrong = 0, lost = 0, too_early = 0, bytes = 0;
    for (long c = 0; c < calls; c++) {
        if (c % 50 == 0) {
            static const int sizes[] = {1, 4, 8};
            depth = sizes[rnd() % 3]; tx_n = rx_n = shifting = 0; level = rnd() % 2;
            for (int k = 0; k < 2; k++) { parts[k].rest = k; parts[k].late = rnd() % 2; for (int i = 0; i < 128; i++) parts[k].cells[i] = rnd() & 255; }
            edge(level);
        }
        int part = rnd() % 2, over = 0, bad;
        Part *p = &parts[part];
        out_n = 1 + rnd() % 4; want = rnd() % 20;
        for (int i = 0; i < out_n; i++) out[i] = rnd() & 255;
        out[0] = (out[0] & 127);
        p->heard_n = 0;
        begin(part, "", p->rest);
        for (long guard = 0; !over; guard++) {
            if (guard > 2000) { lost++; tx_n = rx_n = shifting = 0; break; }   /* a byte that was lost never comes */
            over = look(status(), 0, "");
            away();
        }
        p->selected = 0; too_early += over && early;
        bad = over && p->heard_n != out_n + want;
        for (int i = 0; over && i < out_n; i++) bad |= p->heard[i] != out[i];
        for (int i = 0; over && i < want; i++) bad |= in[out_n + i] != p->cells[(out[0] + out_n - 1 + i) & 127];
        wrong += bad; bytes += out_n + want;
        for (int n = 40; n > 0; n--) tick();
        rx_n = 0;
    }
    printf("%ld calls with %ld bytes: %ld gave a wrong byte, %ld never ended, %ld let go before the last edge\n", calls, bytes, wrong, lost, too_early);
    return wrong || lost || too_early;
}

static void steps(void) {
    static char line[4096], name[64];
    int waiting = 0;
    printing = 1;
    while (fgets(line, sizeof line, stdin)) {
        static char *w[400]; int n = 0;
        for (char *p = strtok(line, " \n"); p && n < 400; p = strtok(0, " \n")) w[n++] = p;
        if (!n) { printf("\n"); waiting = 0; continue; }
        if (!strcmp(w[0], "queue")) depth = atoi(w[1]);
        else if (!strcmp(w[0], "call")) {
            out_n = want = 0;
            for (int k = 4, sends = 0; k < n; k++) {
                if (!strcmp(w[k], "send")) sends = 1;
                else if (!strcmp(w[k], "get")) { want = atoi(w[k + 1]); break; }
                else if (sends) out[out_n++] = strtol(w[k], 0, 16);
            }
            strcpy(name, w[1]);
            begin(0, name, !strcmp(w[3], "high")); waiting = 1;
        } else if (waiting) {
            int f = 0;
            for (int k = 0; k < n; k++) f |= !strcmp(w[k], "room") ? ROOM : !strcmp(w[k], "byte") ? BYTE : !strcmp(w[k], "busy") ? BUSY : 0;
            if (look(f, strtol(w[n - 1], 0, 16), name)) {
                printf("= ok");
                for (int k = out_n; k < out_n + want; k++) printf(" %02x", in[k]);
                printf("\n"); waiting = 0;
            }
        }
    }
}

int main(int n, char **a) {
    if (n == 2 && !strcmp(a[1], "steps")) { steps(); return 0; }
    if (n < 4 || strcmp(a[1], "walk")) { fprintf(stderr, "see the head of spi_attack.c\n"); return 2; }
    seed = strtoull(a[2], 0, 10) * 0x9E3779B97F4A7C15ULL + 1; shorter = n > 4 ? atoi(a[4]) : 0;
    return walk(atol(a[3]));
}
