/* The second program for ports.py of quartzite 1.0, written from the words of pages 9b and 9d: the queue as a list of bytes, errors and pauses that is
   read from its front, one by one, and CAN buffers whose frames leave by their number.
   usage: gcc -O2 -o ports_attack ports_attack.c
          ports_attack steps                     programs of ports.py on stdin, their results on stdout
          ports_attack walk <seed> <ports>       ports with a speed, a time between two looks and a `buf`: bytes come without a pause, in lines of every
                                                 length up to `buf`, and each look reads until `none`. The smallest queue of `size` must lose nothing, and
                                                 with one place less some of the ports have to lose a byte */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { BYTE_, FRAME, PARITY, LOST, TOO_LONG, PAUSE };
static const char *kinds[] = {"", "Frame", "Parity", "Lost", "TooLong"};
typedef struct { int kind, byte; } Item;
static Item q[20000];
static int n, places, used, way, buf, broken, after_cr;                          /* used: how many of the n items are bytes */

static void comes(int kind, int byte) {
    if (kind == PAUSE) { if (way == 'p') q[n++] = (Item){PAUSE, 0}; return; }
    if (kind == BYTE_ && used == places) kind = LOST;
    if (kind != BYTE_) {
        int k = 0;
        while (k < n && (q[k].kind == BYTE_ || q[k].kind == PAUSE)) k++;
        if (k == n) { q[n++] = (Item){kind, 0}; return; }
        while (n > k + 1) used -= q[--n].kind == BYTE_;
        return;
    }
    q[n++] = (Item){BYTE_, byte}; used++;
}
static void drop(int k) { for (int i = 0; i < k; i++) used -= q[i].kind == BYTE_; memmove(q, q + k, (n - k) * sizeof *q); n -= k; }

static int line[20000], line_n;
enum { NONE, GIVES, FAILS };
static int look(int *error) {                                                    /* one read: NONE, GIVES with `line`, or FAILS with *error */
    if (way == 'r') {
        if (!n) return NONE;
        Item x = q[0]; drop(1);
        if (x.kind) { *error = x.kind; return FAILS; }
        line[0] = x.byte; line_n = 1; return GIVES;
    }
    line_n = 0;
    for (int k = 0; k < n; k++) {
        Item x = q[k];
        int follows = after_cr && way == 'l'; after_cr = 0;
        if (follows && x.kind == BYTE_ && x.byte == 10) { drop(1); k--; continue; }
        if (x.kind == FRAME || x.kind == PARITY || x.kind == LOST) { if (!broken) broken = x.kind; drop(k + 1); k = -1; line_n = 0; continue; }
        if (x.kind == PAUSE || (way == 'l' && (x.byte == 10 || x.byte == 13))) {
            after_cr = x.kind == BYTE_ && x.byte == 13;
            drop(k + 1);
            if (broken) { *error = broken; broken = 0; return FAILS; }
            if (line_n || way == 'l') return GIVES;
            k = -1; continue;
        }
        if (broken) { drop(1); k--; continue; }
        if (line_n == buf) { broken = TOO_LONG; drop(k + 1); k = -1; line_n = 0; continue; }
        line[line_n++] = x.byte;
    }
    return NONE;
}

static long long least(long long gap, long long baud, long long bits, long long tenths, long long length) {
    long long k = 1;                                                             /* the k-th byte behind the first comes k times of a byte later */
    while (k * bits * 1000000 * 1000 <= gap * baud * (1000 + tenths)) k++;
    return length + k;
}

/* ---- CAN ---- */
static int can_n, can_id[16], can_nr[16], can_count;                             /* nr 0: free */
static int can_send(int id) {
    int k = 0;
    can_count++;
    while (k < can_n && can_nr[k]) k++;
    if (k == can_n) return -1;
    for (int j = k + 1; j < can_n; j++) if (can_nr[j] && can_id[j] == id) return -1;
    can_id[k] = id; can_nr[k] = can_count;
    return k;
}
static int can_bus(void) {
    int best = -1;
    for (int k = can_n - 1; k >= 0; k--) if (can_nr[k] && (best < 0 || can_id[k] <= can_id[best])) best = k;
    return best;
}

static void steps(void) {
    static char text[65536];
    while (fgets(text, sizeof text, stdin)) {
        char *w = strtok(text, " \n");
        if (!w) { printf("\n"); continue; }
        if (!strcmp(w, "port")) {
            places = atoi(strtok(0, " \n")); way = *strtok(0, " \n"); n = used = broken = after_cr = 0;
            w = strtok(0, " \n"); buf = w ? atoi(w) : 0;
        } else if (!strcmp(w, "in")) {
            while ((w = strtok(0, " \n"))) {
                int kind = BYTE_;
                for (int k = FRAME; k <= LOST; k++) if (!strcmp(w, kinds[k])) kind = k;
                if (!strcmp(w, "pause")) kind = PAUSE;
                comes(kind, kind == BYTE_ ? strtol(w, 0, 16) : 0);
            }
        } else if (!strcmp(w, "look")) {
            int error = 0, r = look(&error);
            if (r == NONE) printf("= none\n");
            else if (r == FAILS) printf("= error %s\n", kinds[error]);
            else { printf(way == 'r' ? "= byte" : "= line"); for (int k = 0; k < line_n; k++) printf(" %02x", line[k]); printf("\n"); }
        } else if (!strcmp(w, "size")) {
            long long gap = atoll(strtok(0, " ")), baud = atoll(strtok(0, " ")), bits = atoll(strtok(0, " "));
            double tolerance = atof(strtok(0, " %"));
            printf("= at least %lld\n", least(gap, baud, bits, (long long)(tolerance * 10 + .5), atoll(strtok(0, " %\n"))));
        } else if (!strcmp(w, "can")) { can_n = atoi(strtok(0, " \n")); can_count = 0; memset(can_nr, 0, sizeof can_nr); }
        else if (!strcmp(w, "send")) { int k = can_send(atoi(strtok(0, " \n"))); if (k < 0) printf("= error Full\n"); else printf("= buffer %d\n", k); }
        else { int k = can_bus(); if (k < 0) printf("= quiet\n"); else { printf("= frame %d %d\n", can_id[k], can_nr[k]); can_nr[k] = 0; } }
    }
}

static uint64_t seed;
static uint32_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return (uint32_t)(seed * 0x2545F4914F6CDD1DULL >> 33); }

static int loses(long long gap, long long baud, int bits, int tenths, int length, int queue, int full) {
    long long byte = (long long)bits * 1000000 * 1000, between = gap * baud * (1000 + tenths), next = 1 + rnd() % byte, at = 0;
    int left = length, sent = 0, whole = 0, got = 0, error;                      /* one unit of time: a byte takes `byte`, a gap `between` */
    way = 'l'; buf = length; places = queue; n = used = broken = after_cr = 0;
    for (int k = 0; k < 200; k++) {
        at += k % 3 == 0 && !full ? 1 + (((long long)rnd() << 20) % between) : between;
        for (; next <= at; next += byte) {
            if (left) { comes(BYTE_, 'a'); left--; } else { comes(BYTE_, 10); left = full ? length : (int)(rnd() % (length + 1)); whole++; }
            sent++;
        }
        for (int r; (r = look(&error)) != NONE;) { if (r == FAILS) return 1; got++; }
        if (got != whole) return 1;
    }
    return 0;
}

static int walk(long ports) {
    static const int bauds[] = {1200, 9600, 19200, 57600, 115200, 420000, 1000000};
    long lost = 0, tight = 0;
    for (long k = 0; k < ports; k++) {
        long long gap = 100 + rnd() % 20000, baud = bauds[rnd() % 7];
        int bits = 10 + rnd() % 3, tenths = rnd() % 26, length = 1 + rnd() % 100, short_ = 0;
        if (gap * baud > 2000000000LL) gap /= 10;
        int queue = (int)least(gap, baud, bits, tenths, length);
        for (int m = 0; m < 6; m++) lost += loses(gap, baud, bits, tenths, length, queue, m % 2);
        for (int m = 0; m < 6 && !short_; m++) short_ = loses(gap, baud, bits, tenths, length, queue - 1, m % 2);
        tight += short_;
    }
    printf("%ld ports: %ld lose a byte with the smallest queue; with one place less %ld of them do\n", ports, lost, tight);
    return lost > 0 || tight < ports / 4;
}

int main(int count, char **a) {
    if (count == 2 && !strcmp(a[1], "steps")) { steps(); return 0; }
    if (count != 4 || strcmp(a[1], "walk")) { fprintf(stderr, "see the head of ports_attack.c\n"); return 2; }
    seed = strtoull(a[2], 0, 10) * 0x9E3779B97F4A7C15ULL + 1;
    return walk(atol(a[3]));
}
