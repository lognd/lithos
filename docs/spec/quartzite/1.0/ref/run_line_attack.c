/* Second program for page 14: a clock that goes on by one, a tick handler, a task that begins and ends, and a watchdog. No formula.
   It reads programs with the answers of run_line.py and says where it comes to another one. Made and called by run_line_attack.py. */
#include <stdio.h>
#include <string.h>

enum { GOOD, ERROR_, LATE, LEFT_OUT, OPEN, PANIC, DASH, WAITS };
enum { NOTHING, AT_ONCE, IGNORE, COUNT };
typedef long long T;
static T at[64], len[64], want[64][3], got[64][3], limit;
static int how[64], answer, ring;                               /* ring: 1 a ring, 2 a group of a trigger, 3 duties */

static int gives_up(T row) { return answer != COUNT || ring || (limit && row == limit); }

int main(void) {
    int id, event, n; T tick, every, least, deadline, most, bound, counter_want;
    long programs = 0, differ = 0, longer = 0, bitten = 0, panics = 0, lates = 0, kepts = 0;
    while (scanf("%d %lld %lld %d %lld %lld %d %lld %d %lld %d %lld %lld", &id, &tick, &every, &event, &least, &deadline, &answer, &limit, &ring, &most, &n, &bound, &counter_want) == 13) {
        for (int k = 0; k < n; k++)
            if (scanf("%lld %lld %d %lld %lld %lld", &at[k], &len[k], &how[k], &want[k][0], &want[k][1], &want[k][2]) != 6) return 2;
        for (int k = 0; k < n; k++) got[k][0] = DASH, got[k][1] = got[k][2] = 0;
        /* the words of the runtime for this task */
        int open = 0, kept = -1; T miss = 0, marks = 0, row = 0, counter = 0;
        int running = -1, next = 0, dead = 0, over = 0, bite = 0, cause = 1; T until = 0, last_end = 0;
        T dog = tick * (1 + id % 7), last_kick = 0, period = every ? every : least ? least : deadline;
        for (T t = 0, then; !dead; t = then) {
            if (open && len[running] >= 0 && t == until) {              /* the last instruction of the release: it looks at the clock */
                while (!dead && t > miss) {
                    marks++, row++, miss += period;
                    if (gives_up(row)) dead = 1;
                }
                if (marks && !dead) {
                    got[running][0] = LATE, got[running][1] = marks, got[running][2] = row;
                    for (T i = 0; i < marks; i++) if (counter < most) counter++;
                } else if (!dead && how[running]) {
                    row++;
                    if (answer == COUNT && counter < most) counter++;
                    got[running][0] = ERROR_, got[running][1] = row;
                    if (answer == AT_ONCE || (limit && row == limit)) dead = 1, cause = 2;
                } else if (!dead) got[running][0] = GOOD, row = 0;
                if (dead) got[running][0] = PANIC, got[running][1] = t, got[running][2] = cause;
                if (bound && t - last_end > bound + (dead ? tick : 0)) over = 1;
                last_end = t, open = 0;
                if (dead) break;
                if (kept >= 0) open = 1, running = kept, kept = -1, until = t + len[running], marks = 0, miss = at[running] + deadline;
            }
            if (t % tick == 0) {                                        /* the tick handler */
                while (!dead && open && t >= miss) {
                    marks++, row++, miss += period;
                    if (gives_up(row)) dead = 1;
                }
                if (dead) {
                    got[running][0] = PANIC, got[running][1] = t, got[running][2] = 1;
                    if (bound && t - last_end >= bound + tick) over = 1;
                    break;
                }
                if (bound && t % dog == 0 && t - last_end <= bound) last_kick = t;
            }
            if (bound && t - last_kick > dog) bite = 1;
            if (ring == 1 && open && next < n && at[next] == t) {             /* the next part is full, and the hardware comes back */
                dead = 1, got[running][0] = PANIC, got[running][1] = t, got[running][2] = 1;
                break;
            }
            while (next < n && at[next] == t) {                         /* the task is due */
                if (!open) open = 1, running = next, until = t + len[next], marks = 0, miss = t + deadline;
                else if (event && kept < 0) kept = next, kepts++;
                else got[next][0] = LEFT_OUT;
                next++;
            }
            if (next == n && (!open || (len[running] < 0 && answer == COUNT && !ring && !limit))) break;
            then = (t / tick + 1) * tick;                               /* the next time at which something can happen */
            if (open && len[running] >= 0 && until > t && until < then) then = until;
            if (next < n && at[next] < then) then = at[next];
            if (!open && !bound && next < n && at[next] > then) then = at[next];        /* nothing to do for hours */
        }
        if (open && !dead) got[running][0] = OPEN;
        if (kept >= 0 && !dead) got[kept][0] = WAITS;
        for (int k = running + 1; dead && k < n; k++) got[k][0] = DASH;
        int d = counter != counter_want;
        for (int k = 0; k < n; k++) d |= memcmp(got[k], want[k], sizeof got[k]) != 0;
        programs++, differ += d, longer += over, bitten += bite, panics += dead;
        for (int k = 0; k < n; k++) lates += got[k][0] == LATE;
        if (d && differ <= 2) {
            printf("differs: program %d, counter %lld %lld\n", id, counter_want, counter);
            for (int k = 0; k < n; k++) printf("  at %lld len %lld how %d: want %lld %lld %lld, got %lld %lld %lld\n", at[k], len[k], how[k], want[k][0], want[k][1], want[k][2], got[k][0], got[k][1], got[k][2]);
        }
    }
    printf("programs %ld (panics %ld, late releases %ld, kept starts %ld), other answers %ld, longer than the bound %ld, watchdog bites a program that may go on %ld\n", programs, panics, lates, kepts, differ, longer, bitten);
    return 0;
}
