/* The second program for 9b.4 of quartzite 1.0: the driver of an I2C transaction, written a second time from the words of the page, and the two lines
   of a bus with a block that makes them and a part that answers, in quarters of a bit.
   usage: gcc -O2 -o i2c_attack i2c_attack.c
          i2c_attack steps                         programs of i2c.py on stdin, their results on stdout
          i2c_attack walk <seed> <calls> [<n>]     calls one after another. Between two looks of the driver other tasks run, the part stretches the clock,
                                                   does not acknowledge or hangs on a line, somebody pulls at SDA for a moment, the time is over at any
                                                   place, the processor is reset.
                                                   Prints what went wrong: a wrong byte in a good result, an error without its cause, a call that lasts too
                                                   long, something left behind. Of good calls in which something pulled at a line it only counts how many have a
                                                   wrong byte, for no driver can see it. The time is a number of looks, and each is at least one tick.
                                                   <n>: with a shorter rule: 1 the block stays on after an error, 2 eight clocks free a line, 3 nobody looks at
                                                   the lines, 4 STOPF comes before RXNE, 5 lines that are high count as free at once, 6 the edges are not
                                                   counted in the time, 7 the pause counts once and not for each byte, 8 a count is cut to what the block holds,
                                                   and its stop is believed */
#include <setjmp.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { OK = 1, NACK, BUS, TIMEOUT };
enum { ARLO = 1, BERR = 2, NACKF = 4, RXNE = 8, TXIS = 16, TC = 32, STOPF = 64, TCR = 128, KINDS = 8 };
static const char *names[] = {"ARLO", "BERR", "NACKF", "RXNE", "TXIS", "TC", "STOPF", "TCR"};
enum { STOPS = 1, MORE = 2 };
static int shorter, printing, most = 255;                                        /* most: what the block can count; `walk` takes small ones too */

/* ---- the registers of the block, as the driver writes them ---- */
static int on, flags, sending_full, sending, received_full, received, asked;     /* asked: a start is written and not made yet */
static struct { int address, count, then; } job;
static int status(void);
static void enable(int yes);
static void busy(int n);
static void say(const char *what) {                                              /* equal lines one behind the other become one with their number; 0: print the last one */
    static char last[9000]; static int times;
    if (!printing) return;
    if (what && times && !strcmp(last, what)) { times++; return; }
    if (times > 1) printf("= %s *%d\n", last, times); else if (times) printf("= %s\n", last);
    times = what != 0;
    if (what) strcpy(last, what);
}
static void sayf(const char *form, const char *a, int n, const char *b) { char t[80]; if (printing) { sprintf(t, form, a, n, b); say(t); } }
static const char *ends[] = {"", " stop", " more"};

static void start(int reading, int n, int then) {
    sayf("start %s %d%s", reading ? "read" : "write", n, ends[then]);
    job.address = 0x44 << 1 | reading; job.count = n; job.then = then; asked = 1; flags &= ~TC;
}
static void next(int n, int then);
static void put(int b) { sayf("put%s %02x%s", "", b, ""); sending = b; sending_full = 1; }
static int take(void) { sayf("take%s %02x%s", "", received, ""); received_full = 0; return received; }

/* ---- the driver: it keeps the bytes; whether the bus has to be freed is told by the enable bit of the block ---- */
enum { ROOM = 1000 };
static uint8_t out[ROOM], in[ROOM];
static int out_n, in_n, sent, got;

static void piece(int n, int then, int reading, int first) {                     /* the next piece of what is left in this direction */
    if (n > most) { n = shorter == 8 ? n % (most + 1) : most; then = shorter == 8 ? then : MORE; }
    if (first) start(reading, n, then); else next(n, then);
}

static int look(void) {                                                          /* one look at the status and the answer to it; gives the result, or 0 */
    int f = status();
    busy(6);                                                                     /* the bus goes on in between */
    if (f & (ARLO | BERR | NACKF)) { if (shorter != 1) enable(0); return f & (ARLO | BERR) ? BUS : NACK; }
    if (f & RXNE && !(shorter == 4 && f & STOPF)) { in[got % ROOM] = take(); got++; }
    if (f & TXIS) { put(out[sent % ROOM]); sent++; }
    if (f & TC) piece(in_n, STOPS, 1, 1);
    if (f & TCR) { if (sent < out_n) piece(out_n - sent, in_n ? 0 : STOPS, 0, 0); else piece(in_n - got, STOPS, 1, 0); }
    if (f & STOPF && sent + got != out_n + in_n && shorter != 8 && shorter != 4) { enable(0); return BUS; }
    if (f & STOPF) { say("clear STOPF"); flags &= ~STOPF; return OK; }
    return 0;
}
static void begin(void) {
    sent = got = 0;
    if (out_n) piece(out_n, in_n ? 0 : STOPS, 0, 1); else piece(in_n, STOPS, 1, 1);
}
static int time_over(void) { if (shorter != 1) enable(0); return TIMEOUT; }

/* ---- the two lines and the block, in quarters of a bit ---- */
static int m_scl = 1, m_sda = 1, p_scl = 1, p_sda = 1, quiet = 1;                /* 1: lets go of the line; quiet 0: somebody pulls at SDA */
static int rise, was_up;                                                         /* rise: the clock line needs a tick to get up */
#define SCL (m_scl & p_scl & (rise ? was_up : 1))
#define SDA (m_sda & p_sda & quiet)
static uint64_t seed;
static long now;
static uint64_t rnd(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return (seed * 0x2545F4914F6CDD1DULL) >> 20; }
static int one_in(int n) { return rnd() % n == 0; }

enum { IDLE, START, AGAIN, BYTE, ACK, NEXT, HOLD, PIECE, STOP };
static int state, quarter, bit, shift, reading, addressed, left, own_sda = 1, seen_scl = 1, seen_sda = 1;

static int status(void) {
    if (printing) return flags;
    return flags | (addressed && !reading && !sending_full && left > 0 && state != STOP ? TXIS : 0) | (received_full ? RXNE : 0);
}
static void enable(int yes) {
    say(yes ? "on" : "off");
    on = yes;
    if (!yes) { state = IDLE; asked = flags = sending_full = received_full = addressed = 0; m_scl = m_sda = 1; }
}
static void lost(void) { flags |= ARLO; state = IDLE; addressed = 0; m_scl = m_sda = 1; }
static void go(int s) { state = s; quarter = 0; }
static void next(int n, int then) {
    sayf("next%s %d%s", "", n, ends[then]);
    job.count = left = n; job.then = then; flags &= ~TCR;
    if (state == PIECE) go(NEXT);
}

static void block(void) {
    if (!on) return;
    if (state != IDLE && SCL && seen_scl && SDA != seen_sda && m_sda == own_sda) flags |= BERR;      /* a start or a stop that nobody here has made */
    own_sda = m_sda; seen_scl = SCL; seen_sda = SDA;
    int mine = !addressed || !reading;                                           /* the block sends this byte, the part acknowledges it */
    switch (state) {
    case IDLE: if (asked && SCL && SDA) { asked = 0; m_sda = 0; go(START); } break;
    case START: m_scl = 0; shift = job.address; reading = shift & 1; left = job.count; addressed = bit = 0; go(BYTE); break;
    case PIECE: break;                                                           /* TCR: the clock stays low until the next number is there */
    case HOLD: if (asked) { asked = 0; m_sda = 1; go(AGAIN); } break;            /* TC: the clock stays low until a start is asked for */
    case AGAIN:
        if (quarter == 0) { m_scl = 1; quarter = SCL; }
        else if (quarter == 1) { if (SDA) quarter++; else lost(); }
        else { m_sda = 0; go(START); }
        break;
    case BYTE:
        if (quarter == 0) { m_sda = mine ? shift >> (7 - bit) & 1 : 1; quarter++; }
        else if (quarter == 1) { m_scl = 1; quarter += SCL; }
        else if (quarter == 2) { if (mine && m_sda && !SDA) lost(); else { if (!mine) shift = (shift << 1 | SDA) & 255; quarter++; } }
        else { m_scl = 0; if (++bit == 8) go(ACK); else quarter = 0; }
        break;
    case ACK:
        if (quarter == 0) {
            if (!mine && received_full) break;                                   /* the last byte has not been taken: the clock stays low */
            if (!mine) { received = shift; received_full = 1; left--; }
            m_sda = mine || (left == 0 && job.then != MORE); quarter++;
        } else if (quarter == 1) { m_scl = 1; quarter += SCL; }
        else if (quarter == 2) { bit = mine && SDA; quarter++; }                 /* bit: nobody has acknowledged */
        else { m_scl = 0; if (bit) { flags |= NACKF; addressed = 0; go(STOP); } else { addressed = 1; go(NEXT); goto next; } }
        break;
    case NEXT: next:
        bit = 0;
        if (!left && job.then == MORE) { flags |= TCR; go(PIECE); }
        else if (reading) go(left ? BYTE : STOP);
        else if (left && sending_full) { shift = sending; sending_full = 0; left--; go(BYTE); }
        else if (!left && job.then) go(STOP);
        else if (!left) { flags |= TC; go(HOLD); }
        break;
    case STOP:
        if (quarter == 0) { m_sda = 0; quarter++; }
        else if (quarter == 1) { m_scl = 1; quarter += SCL; }
        else if (quarter == 2) { m_sda = 1; quarter++; }
        else if (SDA) { flags |= STOPF; state = IDLE; addressed = 0; }
    }
}

/* ---- the part: a byte is nine slots, each begins when the clock falls ---- */
enum { AWAY, ADDRESS, WRITE, READ };
static int p_state, slot, p_shift, no_more, first, p_seen_scl = 1, p_seen_sda = 1, stretch, may_stretch;
static int dead_sda, dead_scl, deaf_at;                                          /* faults: ticks for which it hangs on a line; the byte that it does not acknowledge */
static int tainted;                                                              /* somebody pulled at a line in this call: a byte can be wrong, and nobody can see it */
static uint8_t cells[256], pointer_, heard[ROOM], gave[ROOM];
static int heard_n, gave_n, bytes, deaf, may_pause;                              /* deaf: it has kept an acknowledge back */

static void load(void) { p_shift = cells[pointer_++]; if (gave_n < ROOM) gave[gave_n++] = p_shift; }

static void part(void) {
    int scl = SCL, sda = SDA;
    if (!scl && p_seen_scl && m_scl) tainted = 1;                                /* a clock that neither the block nor the driver has made */
    if (scl && p_seen_scl && sda != p_seen_sda) { p_state = sda ? AWAY : ADDRESS; slot = -1; p_sda = first = 1; }
    else if (scl && !p_seen_scl) {
        if (slot < 8 && p_state != READ) p_shift = (p_shift << 1 | sda) & 255;
        if (slot == 8 && p_state == READ) no_more = sda;
    } else if (!scl && p_seen_scl && p_state != AWAY) {
        if (may_stretch > 0 && one_in(30)) { stretch = 1 + rnd() % 60; if (stretch > may_stretch) stretch = may_stretch; may_stretch -= stretch; }
        if (++slot == 9) {
            slot = 0; may_stretch = may_pause;                                   /* so long for each byte */
            if (p_state == ADDRESS) { p_state = p_shift & 1 ? READ : WRITE; no_more = 0; }
            if (p_state == READ) { if (no_more) p_state = AWAY; else load(); }
        }
        p_sda = 1;
        if (p_state == READ && slot < 8) p_sda = p_shift >> (7 - slot) & 1;
        if ((p_state == ADDRESS || p_state == WRITE) && slot == 8) {
            if (++bytes == deaf_at) { deaf = 1; p_state = AWAY; }
            else if (p_state == ADDRESS && p_shift >> 1 != 0x44) p_state = AWAY;
            else {
                p_sda = 0;
                if (p_state == WRITE) { if (heard_n < ROOM) heard[heard_n++] = p_shift; if (first) pointer_ = p_shift; else cells[pointer_++] = p_shift; first = 0; }
            }
        }
    }
    if (stretch) stretch--;
    if (dead_sda) dead_sda--;
    if (dead_scl) dead_scl--;
    p_scl = !(stretch || dead_scl);
    if (dead_sda) p_sda = 0;
    else if (p_state == AWAY) p_sda = 1;
    p_seen_scl = scl; p_seen_sda = sda;
}

/* ---- time and faults ---- */
static int pull_at, pull_for, reset_at;
static jmp_buf reset;

static void tick(void) {
    was_up = m_scl & p_scl;
    now++;
    if (pull_at && !--pull_at) quiet = 0;
    else if (!quiet && --pull_for <= 0) quiet = 1;
    if (!quiet || dead_sda) tainted = 1;
    block(); part();
    if (reset_at && !--reset_at) longjmp(reset, 1);
}
static int alone;                                                                /* nobody else has the processor, and a look takes one tick */
static void busy(int n) { if (!printing && !alone) for (n = rnd() % (n + 1); n > 0; n--) tick(); }
static void pass(void) { tick(); }
static long others;                                                              /* the ticks in which others had the processor */
static void away(void) { for (int n = !alone && one_in(4) ? rnd() % 60 : 0; n > 0; n--) { tick(); others++; } tick(); }              /* now and then for long */
static int up(void) { int n = 0; while (!SCL && n++ < 400) pass(); return SCL; }

static int free_lines(int held) {                                                /* held: for `steps`, the clocks after which SDA is let go */
    int k = 0, freed;
    if (shorter == 5 && SCL && SDA) { enable(1); return 1; }
    say("pins");
    if (printing) { for (; k < 9 && held > 0 && held < 1000; k++, held--) say("clock"); freed = held == 0; }
    else {
        freed = up(); pass(); pass();                                            /* the clock has to be high before it falls, or the first one is lost */
        for (; freed && !SDA && k < (shorter == 2 ? 8 : 9); k++) { m_scl = 0; busy(3); pass(); pass(); m_scl = 1; pass(); freed = up(); pass(); }
        freed = freed && SDA;
    }
    say("pins back");
    if (freed) enable(1);
    return freed;
}

static int walk(long calls) {
    static const int pieces[] = {1, 2, 3, 255};
    static long wrong[5], good, failed[5], pulled, pulled_wrong, long_ones, c, t0;
    static int w, r, kind, limit, looks, t, held, bits, bad;
    for (int k = 0; k < 256; k++) cells[k] = rnd();
    for (c = 0; c < calls; c++) {
        if (c % 20 == 0) { rise = rnd() % 2; alone = one_in(3); most = pieces[rnd() % 4]; may_pause = one_in(2) ? 0 : rnd() % 60; }
        w = rnd() % 5; r = rnd() % 7;
        if (one_in(400)) { *(one_in(3) ? &w : &r) += 250 + rnd() % 300; long_ones++; }
        if (!w && !r) w = 1;
        out_n = w; in_n = r;
        for (int k = 0; k < w; k++) out[k] = one_in(3) ? 0 : rnd();
        tainted = deaf = deaf_at = pull_at = reset_at = 0;
        bits = 9 * (w + r + (w > 0) + (r > 0)) + (w > 0) + (r > 0) + 1;          /* as 9b.3 counts them */
        limit = bits * (4 + (shorter == 6 ? 0 : rise)) + may_pause * (shorter == 7 ? 1 : w + r + 2) + 2 * (w + r + 6);     /* 2: a look finds it, one answers */
        held = dead_sda || dead_scl;
        kind = rnd() % 12;
        switch (kind) {
        case 0: deaf_at = 1 + rnd() % (w + 2); break;
        case 1: dead_sda = 1 + rnd() % 1500; break;
        case 2: dead_scl = 1 + rnd() % 3000; break;
        case 3: pull_at = 1 + rnd() % 400; pull_for = 1 + rnd() % 12; break;
        case 4: limit = 1 + rnd() % limit; break;
        case 5: reset_at = 1 + rnd() % 600; break;
        }
        if (kind == 1 || kind == 2) held = 1;
        if (setjmp(reset)) {                                                     /* the processor starts anew, the part knows nothing of it */
            enable(0); quiet = 1; pull_at = 0;
            continue;
        }
        if (!on && shorter == 3) enable(1);
        t0 = now; others = looks = 0;
        if (!on && !free_lines(0)) t = BUS;
        else {
            heard_n = gave_n = bytes = deaf = 0;                                 /* clocks by hand can make the part go on with an old byte */
            may_stretch = may_pause;
            t0 = now; others = 0;
            begin();
            for (t = 0; !t;) { away(); t = look(); if (!t && ++looks > limit) t = time_over(); }
            wrong[2] += now - t0 - others > 7L * limit + 7;                      /* a look and its answer are seven ticks at most */
        }
        reset_at = 0;
        if (t == OK) good++; else failed[t]++;
        bad = t == OK && (heard_n != w || gave_n != r || got != r || memcmp(heard, out, w) || memcmp(gave, in, r));
        if (tainted && t == OK) { pulled++; pulled_wrong += bad; } else wrong[0] += bad;
        wrong[1] += (t == NACK && !deaf && !tainted) || (t == BUS && !tainted && !held) || (t == TIMEOUT && kind != 4 && !tainted && !held);
        wrong[1] += deaf && !tainted && !held && t != NACK && !(t == TIMEOUT && kind == 4);      /* and an acknowledge that did not come is told as that */
        wrong[3] += on && (t != OK || state != IDLE || status() || sending_full || asked);
        for (int k = rnd() % 200; k > 0; k--) pass();
    }
    printf("%ld calls, %ld of them with more than 249 bytes: %ld good, %ld Nack, %ld Bus, %ld Timeout; wrong bytes %ld, errors without their cause %ld, "
           "too long %ld, left behind %ld; something pulled at a line in %ld good ones, and %ld of these have a wrong byte\n",
           calls, long_ones, good, failed[NACK], failed[BUS], failed[TIMEOUT], wrong[0], wrong[1], wrong[2], wrong[3], pulled, pulled_wrong);
    return wrong[0] || wrong[1] || wrong[2] || wrong[3];
}

/* ---- the programs of i2c.py ---- */
static void told(int result) {
    static const char *kind[] = {"", "ok", "error Nack", "error Bus", "error Timeout"};
    static char t[9000]; int n = sprintf(t, "%s", kind[result]);
    for (int k = 0, same; result == OK && k < got; k += same) {
        for (same = 1; k + same < got && in[k + same] == in[k]; same++) { }
        n += sprintf(t + n, same > 1 ? " %02x*%d" : " %02x", in[k], same);
    }
    say(t);
}
static void steps(void) {
    static char line[9000];
    int waiting = 0;
    printing = 1;
    while (fgets(line, sizeof line, stdin)) {
        static char *w[ROOM]; int n = 0;
        for (char *p = strtok(line, " \n"); p && n < ROOM; p = strtok(0, " \n")) w[n++] = p;
        if (!n) { say(0); printf("\n"); on = waiting = 0; continue; }
        if (!strcmp(w[0], "call")) {
            out_n = in_n = waiting = 0;
            for (int k = 1, sending_ = 0; k < n; k++) {
                if (!strcmp(w[k], "send")) sending_ = 1;
                else if (!strcmp(w[k], "get")) in_n = atoi(w[++k]);
                else if (sending_) for (int m = w[k][2] ? atoi(w[k] + 3) : 1; m > 0; m--) out[out_n++] = strtol(w[k], 0, 16);
            }
        } else if (!strcmp(w[0], "lines")) {
            int held = !strcmp(w[1], "free") ? -1 : strcmp(w[2], "stuck") ? atoi(w[2]) : !strcmp(w[1], "sda") ? 99 : 1000;
            if (!on && !free_lines(held < 0 ? 0 : held)) told(BUS); else { begin(); waiting = 1; }
        } else if (waiting) {
            int result = 0, many = w[n - 1][0] == '*' ? atoi(w[--n] + 1) : 1;
            if (!strcmp(w[0], "limit")) result = time_over();
            else for (; many > 0 && !result; many--) {
                flags = 0;
                for (int k = 0; k < n; k++) for (int f = 0; f < KINDS; f++) if (!strcmp(w[k], names[f])) flags |= 1 << f;
                received = strtol(w[n - 1], 0, 16);
                result = look();
            }
            if (result) { told(result); waiting = 0; }
        }
    }
}

int main(int n, char **a) {
    if (n == 2 && !strcmp(a[1], "steps")) { steps(); return 0; }
    if (n < 4 || strcmp(a[1], "walk")) { fprintf(stderr, "see the head of i2c_attack.c\n"); return 2; }
    seed = strtoull(a[2], 0, 10) * 0x9E3779B97F4A7C15ULL + 1; shorter = n > 4 ? atoi(a[4]) : 0;
    return walk(atol(a[3]));
}
