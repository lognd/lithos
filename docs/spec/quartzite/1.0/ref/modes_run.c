/* The second program for chapter 10b: a processor with nested interrupts, a timer whose handler can come late, and a runtime written as its
code would be, with bits and counters. It walks through a program one hundredth of a tick at a time and looks after each step whether
something is wrong. modes_attack.py writes the programs and compares the releases with those of modes.py.

gcc -O2 -Wall -Wextra -Wshadow -o modes_run modes_run.c        ./modes_run [number of a wrong runtime] < numbers

In, for each program: contexts, modes, things from outside, end, greatest lateness of the tick, seed, whether every release is in time by the table;
  each context: kind (0 period, 1 event, 2 edge), period, deadline, time, source, number of signals, each: release, moment, event;
  each mode: bits of the contexts that it stops, bits of those with a variable that its entry fills, number of its `on` lines, each: event, mode;
  each thing from outside: moment, source.
Out, for each program: letters of what went wrong (`-` for nothing), the changes (tick, mode), and for each context the moments of its releases,
behind `/` those of the releases that began by filling.
  a  a release is open of a context that the active mode stops          b  a release began while its context was stopped
  c  two releases of a context are due closer than its period           d  the change came later than four ticks and the longest deadline
  e  the watchdog finds a task that is healthy                          f  a release is late although the table says that none is
  g  a task with a period is due off its beat                           h  a release began for an edge or a signal from before the last change
  i  a release finds in its variable something else than what the last one has left, or the first value behind an entry that asks for it; or
     somebody else has written into it while the release was open. Each release counts in its variable in every hundredth that it runs
*/
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define T 100
enum { EVERY, EVENT, EDGE };
#define N 8
#define MOST 20000
static int n, kind[N], period[N], deadline[N], need[N], source[N], level[N], sig_n[N], sig[N][16][3];
static int modes, on_n[N], on[N][N][2], end_at, late_most, fits, outside_n, outside[4096][2];
static unsigned stops[N], names[N], fills[N];
static int wrong;
/* the state of the runtime */
static unsigned opened, marked, kept, line, pending, stopped, there, looked;        /* looked: an event that had to wait for another change */
static unsigned to_fill, entered;                                 /* contexts that shall fill; for the check: those of which a mode was entered */
static int variable[N], own[N], filled[N][MOST], fill_n[N];       /* own: what the releases of the context have made of it */
static int left[N], opens_at[N], last[N], life[N], had[N], runs[N], came[32], stack[N], depth, active, waits, asked, tick_number, now;
static int trace[N][MOST], changes[MOST][2], change_n, late_seen, given[N], free_since[N];     /* the moment of the edge or signal; of the end of a stop */
static char found[128];

static void say(char c) { found[(int)c] = 1; }

static int counted(void) { return wrong == 7 ? tick_number - 1 : now / T; }     /* now(): a tick that is due counts although its handler waits */

static void begins(int c, int due)
{
    unsigned b = 1u << c;
    if ((stops[active] | (waits >= 0 ? stops[waits] : 0)) & b) say('b');
    if (runs[c] && due - last[c] < period[c]) say('c');
    if (kind[c] == EVERY && due % period[c]) say('g');
    if (kind[c] != EVERY && given[c] < free_since[c]) say('h');
    if (to_fill & b) {
        to_fill &= ~b, variable[c] = 0;
        if (fill_n[c] < MOST) filled[c][fill_n[c]++] = due;
    }
    if (variable[c] != (entered & b ? 0 : own[c])) say('i');
    entered &= ~b, own[c] = variable[c];
    opened |= b, kept &= ~b, last[c] = due, had[c] = 0;
    if (runs[c] < MOST) trace[c][runs[c]] = due;
    runs[c]++;
}

static void start(int c, int due) { begins(c, due); marked |= 1u << c; }

static void comes(int s)
{
    for (int m = 0; m < modes; m++)
        if (names[m] >> s & 1 && !(there >> s & 1)) there |= 1u << s, looked = waits < 0 ? looked & ~(1u << s) : looked | 1u << s, came[s] = now;
    for (int c = 0; c < n; c++) {
        unsigned b = 1u << c;
        if (source[c] != s) continue;
        if (!((pending | kept) & b)) given[c] = now;
        if (kind[c] == EDGE) pending |= line & b;
        else if (stopped & b) kept |= wrong == 12 ? b : 0;
        else if (opened & b || (runs[c] && now - last[c] < period[c])) kept |= b;
        else start(c, now);
    }
}

static void tick(void)
{
    int k = tick_number++;
    if (waits < 0) {
        for (int i = 0; i < on_n[active] && waits < 0; i++) {
            int e = on[active][i][0];
            if (there >> e & 1) waits = on[active][i][1], there &= ~(1u << e), asked = looked >> e & 1 ? -1 : came[e];
        }
        there &= names[active];
        looked |= there;
    }
    if (waits >= 0) {
        unsigned wait_for = stops[waits];
        int longest = 0;
        for (int c = 0; c < n; c++) {
            if (stops[waits] >> c & 1 && deadline[c] > longest) longest = deadline[c];
            if (wrong == 10 && kind[c] == EDGE) wait_for &= ~(1u << c);
        }
        if (wrong == 1 || !(opened & wait_for)) {
            unsigned again = stops[active] & ~stops[waits];
            if (asked >= 0 && !late_seen && now - asked > longest + (late_most ? 4 : 2) * T) say('d');
            active = waits, waits = -1;
            if (change_n < MOST) changes[change_n][0] = k, changes[change_n++][1] = active;
            entered |= fills[active];
            to_fill = wrong == 15 ? fills[active] : to_fill | (wrong == 13 ? 0 : wrong == 14 ? fills[active] & again : fills[active]);
            for (int c = 0; c < n; c++) if (wrong == 13 && fills[active] >> c & 1) variable[c] = 0;
            for (int c = 0; c < n; c++)
                if (again >> c & 1) {
                    free_since[c] = now;
                    if (wrong != 9) life[c] = now;
                    if (wrong == 3) left[c] = 0;
                    if (wrong == 4) left[c] = period[c] / T;
                    if (wrong == 6) opens_at[c] = k;
                }
        }
    }
    stopped = stops[active] | (waits >= 0 && wrong != 2 ? stops[waits] : 0);
    line &= ~stopped;
    if (wrong != 11) pending &= ~stopped;
    if (wrong != 12) kept &= ~stopped;
    for (int c = 0; c < n; c++) {
        unsigned b = 1u << c;
        if (kind[c] == EVERY) {
            if (wrong == 5 && stopped & b) continue;
            if (left[c]-- > 0) continue;
            left[c] = period[c] / T - 1;
            if (!((stopped | opened) & b)) start(c, k * T);
        } else if (stopped & b) continue;
        else if (kind[c] == EDGE) line |= k >= opens_at[c] ? b : 0;
        else if (kept & b && !(opened & b) && (!runs[c] || k * T - last[c] >= period[c])) start(c, k * T);
    }
    if (fits)
        for (int c = 0; c < n; c++) {
            int bound = (period[c] + deadline[c] + T - 1) / T * T;
            unsigned not_asked = wrong == 8 ? stops[active] : stops[active] | (waits >= 0 ? stops[waits] : 0);
            if (kind[c] == EVERY && !(not_asked >> c & 1) && now - life[c] > bound) say('e');
        }
}

static void dispatch(void)                                       /* the hardware: a ready one of a higher level goes on top of what runs */
{
    for (;;) {
        int best = -1;
        for (int c = 0; c < n; c++)
            if ((marked | pending) >> c & 1 && (best < 0 || level[c] > level[best])) best = c;
        if (best < 0 || (depth && level[best] <= level[stack[depth - 1]])) return;
        if (kind[best] == EDGE) {
            pending &= ~(1u << best), line &= ~(1u << best);
            opens_at[best] = counted() + (period[best] + T - 1) / T + 1;
            begins(best, now);
        }
        marked &= ~(1u << best);
        stack[depth++] = best;
    }
}

static void unit(void)
{
    now++;
    if (!depth) return;
    int c = stack[depth - 1], run = runs[c];
    unsigned b = 1u << c;
    had[c]++;
    if (variable[c] != own[c]) say('i');
    variable[c]++, own[c] = variable[c];
    for (int i = 0; i < sig_n[c]; i++)
        if (sig[c][i][0] == run && sig[c][i][1] == had[c]) comes(sig[c][i][2]);
    if (had[c] < need[c]) return;
    depth--, opened &= ~b, life[c] = now;
    if (now - last[c] > deadline[c]) { late_seen = 1; if (fits) say('f'); }
    if (kept & b && now - last[c] >= period[c]) start(c, now);
}

static int number(void)
{
    int x;
    if (scanf("%d", &x) != 1) exit(0);
    return x;
}

int main(int argc, char **argv)
{
    wrong = argc > 1 ? atoi(argv[1]) : 0;
    for (;;) {
        n = number(), modes = number(), outside_n = number(), end_at = number(), late_most = number();
        unsigned seed = (unsigned)number();
        fits = number();
        for (int c = 0; c < n; c++) {
            kind[c] = number(), period[c] = number(), deadline[c] = number(), need[c] = number(), source[c] = number(), sig_n[c] = number();
            level[c] = (kind[c] == EDGE ? 1000000 : 0) - deadline[c];
            for (int i = 0; i < sig_n[c]; i++) for (int j = 0; j < 3; j++) sig[c][i][j] = number();
        }
        for (int m = 0; m < modes; m++) {
            stops[m] = (unsigned)number(), fills[m] = (unsigned)number(), on_n[m] = number(), names[m] = 0;
            for (int i = 0; i < on_n[m]; i++) on[m][i][0] = number(), on[m][i][1] = number(), names[m] |= 1u << on[m][i][0];
        }
        for (int i = 0; i < outside_n; i++) outside[i][0] = number(), outside[i][1] = number();
        memset(found, 0, sizeof found), memset(left, 0, sizeof left), memset(opens_at, 0, sizeof opens_at), memset(last, 0, sizeof last);
        memset(life, 0, sizeof life), memset(given, 0, sizeof given), memset(free_since, 0, sizeof free_since);
        memset(had, 0, sizeof had), memset(runs, 0, sizeof runs), memset(variable, 0, sizeof variable), memset(own, 0, sizeof own), memset(fill_n, 0, sizeof fill_n);
        opened = marked = kept = line = pending = there = looked = to_fill = entered = 0, stopped = stops[0];
        depth = active = tick_number = now = late_seen = 0, waits = -1, change_n = 1, changes[0][0] = changes[0][1] = 0;
        int next = 0, handler_at = 0;
        while (now < end_at) {
            while (next < outside_n && outside[next][0] <= now) comes(outside[next++][1]);
            if (now == handler_at) {
                tick();
                seed = seed * 1103515245u + 12345u;
                int late = late_most ? (int)(seed >> 16 & 0x7fff) % (late_most + 1) : 0;
                handler_at = tick_number * T + (seed >> 8 & 3 ? late : late_most);
            }
            if (opened & stops[active]) say('a');
            dispatch();
            unit();
        }
        int some = 0;
        for (int c = 'a'; c <= 'z'; c++) if (found[c]) putchar(c), some = 1;
        if (!some) putchar('-');
        for (int i = 0; i < change_n; i++) printf(" %d %d", changes[i][0], changes[i][1]);
        for (int c = 0; c < n; c++) {
            printf(" |");
            for (int i = 0; i < runs[c] && i < MOST; i++) printf(" %d", trace[c][i]);
            printf(" /");
            for (int i = 0; i < fill_n[c]; i++) printf(" %d", filled[c][i]);
        }
        putchar('\n');
    }
}
