// Second program for the end of a handler on an AVR: the instructions of the generated code, with an interrupt at every one at which
// interrupts are on. It makes all programs of two and three tasks with short bodies and two interrupts that come at any moments, walks
// through every state, and asks: does a task start on top of one that is as high, or of a section whose ceiling is as high? does the
// processor work while a ready task lies above it? is a ready task forgotten, or run twice? does the byte come back to 0?
// usage: avr_tail_walk [variant] [part]     every part-th program of three tasks (20); variant 0 is the rule of avr_tail.py, 1 the old one (the byte has the level of the
//                                    interrupted task and never the ceiling of its section), 2 to 15 have one other mistake each
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
enum { MT = 3, DEPTH = 14, CAP = 400000, TAB = 1 << 20 };
enum { RUN, OFF, SIGNAL, SECTION, END, WAIT, STOP };                         // steps of a body
typedef struct { int kind, arg; } Step;
enum { BASE, HANDLER, TAIL, BODY };                                        // kinds of a frame
typedef struct { unsigned char kind, who, pc, sub, old, old2, sect; } Frame;  // old: the level to put back; sect: the ceiling of the open section, 0 none
// owed: the tasks that were given something to do and have not begun it, whatever the marks say; global: used by one wrong variant only
typedef struct { unsigned char n, on, byte, marks, busy, global, left[2], behind[MT], owed; Frame f[DEPTH]; } State;
static int nt, variant, ready[2]; static Step body[MT][8]; static State *all; static int count, idx[TAB], used[CAP];
static const char *wrong;
static unsigned hash(const State *s) { const unsigned char *p = (const unsigned char *)s; unsigned h = 2166136261u; for (size_t k = 0; k < sizeof *s; k++) h = (h ^ p[k]) * 16777619u; return h ^ h >> 15; }
static void add(State *s) { for (int k = s->n; k < DEPTH; k++) memset(&s->f[k], 0, sizeof(Frame)); unsigned h = hash(s) & (TAB - 1);
  while (idx[h]) { if (!memcmp(&all[idx[h] - 1], s, sizeof *s)) return; h = (h + 1) & (TAB - 1); }
  if (count == CAP) { wrong = "too large"; return; } all[count] = *s; used[count] = (int)h; idx[h] = ++count; }
static int highest(int marks) { int best = 0; for (int t = 0; t < nt; t++) if (marks >> t & 1) best = t + 1; return best; }          // task t has the level t + 1
static int truth(State *s, int frames) {                                      // the highest level that runs or is held in the lowest frames of the stack
  int m = 0; for (int k = 0; k < frames; k++) { Frame *f = &s->f[k]; int l = f->kind == BODY || (f->kind == TAIL && f->pc > 1 && f->pc < 7) ? f->who + 1 : 0; if (l > m) m = l; if (f->kind == BODY && f->sect > m) m = f->sect; } return m; }
static void push(State *s, int kind, int who) { if (s->n == DEPTH) { wrong = "too deep"; return; } Frame f = {0}; f.kind = (unsigned char)kind; f.who = (unsigned char)who; s->f[s->n++] = f; }
static void mark(State *s, int t) { s->owed |= (unsigned char)(1 << t); s->marks |= (unsigned char)(1 << t); }

static void one(State *p) {                                                 // one instruction of the frame on top
  Frame *f = &p->f[p->n - 1]; int V = variant;
#define s (*p)
  if (f->kind == BASE) { if (s.on && s.owed) wrong = "a ready task waits for the background"; return; }
  if (f->kind == HANDLER) { switch (f->pc) {
      case 0: if (V == 13) s.on = 1; for (int t = 0; t < nt; t++) if (ready[f->who] >> t & 1) mark(p, t); f->pc = 1; break;
      case 1: f->pc = 2; if (V == 2 && s.busy) break; push(p, TAIL, 0); s.busy++; break;                                    // 2: a guard: one tail at a time
      default: s.n--; s.on = 1; }                                              // reti
    return; }
  if (f->kind == TAIL) { int t = highest(s.marks), low = s.byte;
    if (V == 14 && s.marks) for (t = 1; !(s.marks >> (t - 1) & 1); t++) ;                                                  // 14: the lowest ready task
    switch (f->pc) {
      case 0: if (V == 3 ? t && t >= low && t : t > low) { f->who = (unsigned char)(t - 1); f->pc = 1; if (!(s.owed >> (t - 1) & 1)) wrong = "a task runs, and nobody gave it work"; s.owed &= (unsigned char)~(1 << (t - 1)); } else { s.n--; s.busy--; } break;
      case 1: f->old = s.byte; if (V == 8) s.global = s.byte; f->pc = 2; break;
      case 2: if (V != 4 && V != 7) s.byte = f->who + 1; f->pc = 3; break;
      case 3: if (V != 5 && V != 6) s.marks &= (unsigned char)~(1 << f->who); f->pc = 4; break;
      case 4: if (V != 15) s.on = 1; f->pc = 5; break;                                                                        // 15: tasks run with interrupts off
      case 5: { int t = f->who; if (V == 7) s.byte = f->who + 1;                                                              // 7: the level comes into the byte after interrupts are on
 for (int k = 0; k < s.n; k++) if (s.f[k].kind == BODY && s.f[k].who == t) wrong = "a task on top of itself";
        if (t + 1 <= truth(p, s.n - 1)) wrong = "a task on top of one that is as high, or of a section that is";
        f->pc = 6; push(p, BODY, t); s.f[s.n - 1].pc = s.behind[t]; break; }
      case 6: s.on = 0; if (V == 4) s.byte = f->who + 1; if (V == 5) s.marks &= (unsigned char)~(1 << f->who); f->pc = 7; break;      // 5: the mark is cleared after the run
      case 7: s.byte = V == 8 ? s.global : f->old; if (V == 6) s.marks &= (unsigned char)~(1 << f->who); f->pc = V == 9 ? 8 : 0; break;   // 9: one task for each handler
      default: s.n--; s.busy--; }
    return; }
  int t = f->who; Step b = body[t][f->pc];
  if (s.on && f->sub == 0 && highest(s.owed) > truth(p, s.n)) { wrong = "the processor works, and a higher task is ready"; return; }
  switch (b.kind) {
    case RUN: if (!s.on) wrong = "a task runs with interrupts off"; f->pc++; break;
    case OFF: if (f->sub == 0) { s.on = 0; f->sub = 1; } else { s.on = 1; f->sub = 0; f->pc++; } break;
    case SIGNAL: if (f->sub == 0) { s.on = 0; f->sub = 1; } else if (f->sub == 1) { mark(p, b.arg); f->sub = 2; } else if (f->sub == 2) { f->sub = 3; if (V != 10) { push(p, TAIL, 0); s.busy++; } } else { s.on = 1; f->sub = 0; f->pc++; } break;
    case SECTION: if (f->sub == 0) { f->old2 = s.byte; f->sub = 1; } else { if (V != 1 && b.arg > s.byte) s.byte = (unsigned char)b.arg; f->sect = (unsigned char)b.arg; f->sub = 0; f->pc++; } break;
    case END: if (f->sub == 0) { s.on = 0; f->sub = 1; } else if (f->sub == 1) { s.byte = V == 11 ? 0 : f->old2; f->sect = 0; f->sub = 2; } else if (f->sub == 2) { f->sub = 3; if (V != 1 && V != 12) { push(p, TAIL, 0); s.busy++; } } else { s.on = 1; f->sub = 0; f->pc++; } break;
    case WAIT: s.behind[t] = f->pc + 1; s.n--; break;
    default: s.behind[t] = 0; s.n--; }
#undef s
}
static void go(State s) { int k = 0; do one(&s); while (!s.on && !wrong && s.n > 1 && ++k < 1000); if (k == 1000) wrong = "interrupts stay off"; if (!wrong) add(&s); }   // to the next place at which one can come

static int walk(void) { State s; memset(&s, 0, sizeof s); s.on = 1; s.left[0] = 2; s.left[1] = 1; count = 0; wrong = NULL; push(&s, BASE, 0); add(&s);
  for (int k = 0; k < count && !wrong; k++) { s = all[k];
    if (s.on) for (int h = 0; h < 2; h++) if (s.left[h]) { State q = s; q.left[h]--; q.on = 0; push(&q, HANDLER, h); if (!wrong) go(q); }        // the interrupt comes now
    if (s.n == 1 && !s.left[0] && !s.left[1]) { if (s.marks || s.owed) wrong = "a ready task is forgotten"; if (s.byte) wrong = "the byte does not come back"; if (!s.on) wrong = "interrupts stay off"; }
    if (!wrong && s.n > 1) go(s); else if (!wrong) one(&s); }
  for (int k = 0; k < count; k++) idx[used[k]] = 0;
  return count; }

static int shapes(int t, Step out[40][8]) {                                 // the bodies of task t: work, a lock, a signal, sections with every ceiling, a wait
  int n = 0; Step stop = {STOP, 0}, run = {RUN, 0};
#define PUT(...) do { Step x[] = {__VA_ARGS__, stop}; memcpy(out[n++], x, sizeof x); } while (0)
  PUT(run); PUT(((Step){OFF, 0}), run); PUT(run, ((Step){WAIT, 0}), run);
  for (int u = 0; u < nt; u++) if (u != t) { PUT(((Step){SIGNAL, u}), run); for (int c = t + 1; c <= nt + 1; c++) PUT(((Step){SECTION, c}), ((Step){SIGNAL, u}), run, ((Step){END, 0})); }
  for (int c = t + 1; c <= nt + 1; c++) { PUT(((Step){SECTION, c}), run, ((Step){END, 0})); PUT(run, ((Step){SECTION, c}), run, ((Step){END, 0}), run); }
  return n; }

int main(int argc, char **argv) { variant = argc > 1 ? atoi(argv[1]) : 0; int part = argc > 2 ? atoi(argv[2]) : 20; all = malloc(sizeof(State) * CAP); long programs = 0, bad = 0; long long states = 0; const char *seen[16]; long times[16]; int kinds = 0;
  static Step s[MT][40][8];
  for (nt = 2; nt <= 3; nt++) { int n[MT] = {1, 1, 1}; for (int t = 0; t < nt; t++) n[t] = shapes(t, s[t]);
    for (int a = 0; a < n[0]; a++) for (int b = 0; b < n[1]; b++) for (int c = 0; c < n[2]; c++) {
      if (nt == 3 && (a * 7 + b * 3 + c) % part) continue;                     // of three tasks every so manieth program
      memcpy(body[0], s[0][a], sizeof body[0]); memcpy(body[1], s[1][b], sizeof body[1]); if (nt == 3) memcpy(body[2], s[2][c], sizeof body[2]);
      for (ready[0] = 1; ready[0] < 1 << nt; ready[0]++) for (ready[1] = 1; ready[1] < 1 << nt; ready[1]++) {
        if (nt == 3 && ready[0] == 7) continue;
        states += walk(); programs++;
        if (wrong) { bad++; int k = 0; while (k < kinds && strcmp(seen[k], wrong)) k++; if (k == kinds) { seen[kinds] = wrong; times[kinds++] = 0; } times[k]++; } } } }
  printf("variant %d: %ld programs, %lld states, %ld go wrong", variant, programs, states, bad); for (int k = 0; k < kinds; k++) printf("%s %s %ld", k ? "," : ":", seen[k], times[k]); printf("\n");
  return bad != 0; }
