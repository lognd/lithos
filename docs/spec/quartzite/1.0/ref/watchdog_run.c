// Second program for chapter 13: a chip with a watchdog, a tick, tasks and reads of data with an age, run step by step. It has no formula
// for a load, a bound or a time: it counts the clocks of the watchdog, lets releases begin, end and be late, and looks what happens.
// The numbers that it runs with come from watchdog.py. All times are whole ns, times inside a tick are millionths of it (u).
// usage: watchdog_run < cases     one line for each case: D id seed runs stuck_runs f_lo f_hi step count open share step0 count0 startup_ns tick_ns off_per_1000 every ntasks
//                                 and for each task: kind(0 with a period, 1 with a written time, 2 started by a source) T_u D_u n B_ticks watched stops_in_mode; then has_mode path_ns
//                                 or A id seed runs tick_ns off_per_1000 L age_ns setter(0 none, 1 with a period, 2 started by a source) T_u R_ns
// The times of a source and written ones run on another clock than the tick: T_u says how many ticks of the right length they are
// output: D id: healthy runs, ends of a healthy program (late kick, early kick, no sign of life, start), kicks taken before `share` percent; the longest time in ns from the last kick to
//               the reset when the tick stands still; for each task the longest time from its last sign of life to the panic when it is stuck, or -1 when nobody found it;
//               then for each task the longest time to the reset when it holds up the tick as well;     A id: values given that were too old, reads between two sets in time that got none
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef long long i64; typedef unsigned long long u64; typedef __int128 big;
enum { U = 1000000, MT = 4 };
static u64 x; static u64 rnd(void) { x ^= x << 13; x ^= x >> 7; x ^= x << 17; return x * 0x2545f4914f6cdd1dULL; }
static i64 pick(i64 a, i64 b) { u64 r = rnd() >> 8; int k = r & 7; r >>= 3; return k < 3 ? a : k < 6 ? b : a + (i64)(r % (u64)(b - a + 1)); }   // an end of the range most of the time
typedef struct { int kind, n, watched, stops; i64 T, D, B; } Task; static Task task[MT];
typedef struct { int open, m, row, on; i64 u, end, stamp; } Now;                       // u: due; end: in u, when the release will end; m: the errors that a tick has counted for it
static i64 f_lo, f_hi, step, count, opens, step0, count0, startup, tick, off, every; static int nt, mode, weather, calm, both; static i64 path, Te[MT];                                                    // calm: no release is late

// plans the release that is due at u: when it ends. A healthy one ends in time, or it is late less than n times in a row
static void plan(Task *t, Now *s, i64 u) { s->u = u; s->m = 0; s->open = 1; i64 len; int left = calm ? 0 : t->n - 1 - s->row;
  if (t->kind == 1) len = 0; else if (left > 0 && rnd() % 3) len = t->D + (left - 1) * t->T + pick(1, t->T - 1); else len = pick(1, t->D - 1);
  s->end = u + len; }
static void next(Task *t, Now *s) { i64 a = s->end; i64 T = Te[t - task]; if (t->kind == 1) { plan(t, s, a + pick(1, T)); return; }   // written time: the next sign of life comes within T
  i64 u = s->u; do u += T; while (u < a); plan(t, s, u); }

// one run; stuck: a task that ends no release after some moment, -1 for none, -2: the tick stands still after some moment.
// returns 0 nothing, 1 late, 2 early, 3 no sign of life, 4 start, 5 a panic of the run line; *found: the time until something ends the program
static int run(int stuck, i64 *found) { i64 S, last, phi, stuck_at = 0, seen, lo = (tick * 1000 + 999 + off) / (1000 + off), hi = tick * 1000 / (1000 - off), turn = step * 1000000000 - 1; Now s[MT]; int inmode = 0; calm = stuck >= 0;
  int bad = weather++ % 4;                                                      // the weather: 0 everything makes a kick late, 1 everything makes it early, else any mixture
  i64 f = bad == 0 ? f_hi : bad == 1 ? f_lo : pick(f_lo, f_hi);
  big full = (big)step * count * 1000000000, full0 = (big)step0 * count0 * 1000000000, window = (big)step * opens * 1000000000;
  int same = bad < 2 || rnd() & 1; i64 L = bad == 0 ? hi : bad == 1 ? lo : pick(lo, hi); *found = -1;
  for (int i = 0; i < nt; i++) { Te[i] = task[i].kind ? task[i].T * tick / L : task[i].T; same |= task[i].kind != 0; }
  S = bad ? pick(1, startup) : startup; if ((big)S * f + (bad ? pick(0, step0 * 1000000000 - 1) : step0 * 1000000000 - 1) >= full0) return 4;   // the start takes that long
  last = seen = S; phi = bad == 0 ? turn : bad == 1 ? 0 : pick(0, turn);
  for (int i = 0; i < nt; i++) { s[i].row = 0; s[i].stamp = 0; s[i].on = 1; plan(&task[i], &s[i], task[i].kind == 1 ? pick(1, Te[i]) : pick(0, Te[i])); }
  i64 ticks = every * 8 + 1, dies = stuck == -2 ? 1 + (i64)(rnd() % (every * 6 + 1)) : -1; for (int i = 0; i < nt; i++) { i64 l = 4 * (task[i].T * task[i].n + task[i].D) / U + 2 * every; if (l > ticks) ticks = l; }
  if (stuck >= 0) { stuck_at = (i64)(rnd() % (every * 3 + 2)) * U + pick(0, U - 1); ticks = stuck_at / U + 2 * ((i64)(full / f_lo / tick) + every + task[stuck].B + task[stuck].T * 2 * (task[stuck].n + 1) / U + 4); if (both) dies = stuck_at / U + 1 + (i64)(rnd() % 2 ? rnd() % (u64)(task[stuck].B + 2) : 0); }
  for (i64 k = 1; k <= ticks; k++) { i64 len = same ? L : pick(lo, hi), from = S; S += len; i64 h = S + (bad > 1 ? pick(0, lo - 1) : (k / every + bad) % 2 ? 0 : L - 1);      // the tick is due at S and is handled at h, before the next one
    for (int i = 0; i < nt; i++) { Task *t = &task[i]; Now *q = &s[i]; if (!q->on) continue;
      while (q->open && q->end < k * U && !(i == stuck && q->end > stuck_at)) {                                               // it ends before this tick
        i64 took = q->end - q->u; int late = t->kind == 1 || took <= t->D ? 0 : (int)(1 + (took - t->D) / t->T);                       // the errors of this release (14.4)
        q->stamp = q->end / U; q->row = late ? q->row + late - q->m : 0; if (t->kind != 1 && i != stuck && q->row >= t->n) return 5;
        if (i == stuck) seen = from + (i64)((big)(q->end % U) * len / U);
        next(t, q); }
      while (t->kind != 1 && i != stuck && q->end >= k * U && k * U > q->u + t->D + q->m * t->T) { q->m++; if (++q->row >= t->n) return 5; } }
    if (mode && stuck < 0 && rnd() % 8 == 0) { inmode = !inmode; for (int i = 0; i < nt; i++) if (task[i].stops) { if (!inmode) { s[i].on = 1; s[i].row = 0; s[i].stamp = k; plan(&task[i], &s[i], k * U + pick(1, Te[i])); } else s[i].on = 0; } }
    big gone = (big)(h - last) * f + phi;
    if (gone + (big)path * f >= full) return 1;                                               // a panic at this tick has to come to its end
    if (k == dies) { *found = (i64)((full - phi + f - 1) / f) + (both ? last - seen : 0); return 0; }                                                    // no tick comes any more: the watchdog runs out
    if (k % every == 0) { int ok = 1; for (int i = 0; i < nt; i++) if (task[i].watched && s[i].on && k - s[i].stamp > task[i].B) ok = 0;
      if (!ok) { if (stuck < 0) return 3; *found = both ? -1 : h - seen; return 0; }
      if (opens && gone < window) return 2;
      last = h; phi = bad == 0 ? turn : bad == 1 ? 0 : pick(0, turn); } }
  return 0; }

int main(void) { char c; long id; i64 seed, runs;
  while (scanf(" %c %ld %lld %lld", &c, &id, &seed, &runs) == 4) { x = (u64)seed * 0x9e3779b97f4a7c15ULL | 1; weather = 0; for (int k = 0; k < 4; k++) rnd();
    if (c == 'A') { i64 L, age_ns, old = 0, young = 0, T, R; int setter; if (scanf("%lld %lld %lld %lld %d %lld %lld", &tick, &off, &L, &age_ns, &setter, &T, &R) != 7) return 2;
      for (i64 r = 0; r < runs; r++) {                                              // a write at w, a read at e, both in u; the tick k is handled late(k) after it is due
        i64 lo = (tick * 1000 + 999 + off) / (1000 + off), hi = tick * 1000 / (1000 - off), len = pick(lo, hi), age = (i64)((big)age_ns * U / len);
        if (setter) {                                                                // two sets that come in time, and a read between them
          i64 period = setter == 1 ? T : (i64)((big)T * tick / len), late = (i64)((big)R * U / len) < period ? (i64)((big)R * U / len) : period, due = setter == 1 ? 7 * U : 7 * U + pick(0, U - 2);
          i64 w = due + pick(late > 1, late > 1 ? late - 1 : 0), e = pick(w, due + period + pick(late > 1, late > 1 ? late - 1 : 0)); young += e / U - w / U > L; }
        i64 w = (i64)(rnd() % 50) * U + pick(0, U - 1), e = w + (rnd() % 4 ? pick(age > 4 * U ? age - 4 * U : 0, age + 4 * U) : (i64)(rnd() % (u64)(age + 8 * U)));
        if (rnd() % 4 == 0) { w = w / U * U; e = w + (L + 1) * U - 1; }                 // set at a tick, and read just before the one that would be too much
        i64 l1 = pick(0, U - 1), l2 = e / U == w / U ? l1 : pick(0, U - 1);
        i64 c1 = w / U - (w % U < l1), c2 = e / U - (e % U < l2), p1 = w % U < l1, p2 = e % U < l2;                             // the count of the ticks handled, and one that waits
        int give = c2 + p2 - (c1 + p1) <= L; old += give && (big)(e - w) * len > (big)age_ns * U; young += !give && e - w <= L * U; }
      printf("A %ld %lld %lld\n", id, old, young); continue; }
    i64 dead, share, soon = 0; if (scanf("%lld %lld %lld %lld %lld %lld %lld %lld %lld %lld %lld %lld %lld %d", &dead, &f_lo, &f_hi, &step, &count, &opens, &share, &step0, &count0, &startup, &tick, &off, &every, &nt) != 14) return 2;
    for (int i = 0; i < nt; i++) if (scanf("%d %lld %lld %d %lld %d %d", &task[i].kind, &task[i].T, &task[i].D, &task[i].n, &task[i].B, &task[i].watched, &task[i].stops) != 7) return 2;
    if (scanf("%d %lld", &mode, &path) != 2) return 2;
    i64 bad[6] = {0}, z, most[MT], all[MT]; for (i64 r = 0; r < runs; r++) bad[run(-1, &z)]++;
    for (int i = 0; i < nt; i++) { most[i] = -1; int never = 0; for (i64 r = 0; r < dead; r++) { int e = run(i, &z); if (e) bad[e]++; else if (z >= 0 && z > most[i]) most[i] = z; else if (z < 0) never++; } if (never && !task[i].watched) most[i] = -1;
      both = 1; all[i] = -1; for (i64 r = 0; r < dead; r++) { int e = run(i, &z); if (e) bad[e]++; else if (z > all[i]) all[i] = z; } both = 0; }
    for (int k = 0; k < 40 && share; k++) { i64 f = pick(f_lo, f_hi), t = (i64)(((big)share * step * count * 10000000 - 1) / f); t = pick(t / 2, t);       // a kick t after the last
      if ((big)t * f + pick(0, step * 1000000000 - 1) >= (big)step * opens * 1000000000) soon++; }
    i64 still = -1; for (i64 r = 0; r < dead; r++) { int e = run(-2, &z); if (e == 1 || e == 2) bad[e]++; else if (z > still) still = z; }
    printf("D %ld %lld %lld %lld %lld %lld %lld %lld", id, bad[0], bad[1], bad[2], bad[3], bad[4], soon, still); for (int i = 0; i < nt; i++) printf(" %lld", most[i]); for (int i = 0; i < nt; i++) printf(" %lld", all[i]); printf("\n"); }
  return 0; }
