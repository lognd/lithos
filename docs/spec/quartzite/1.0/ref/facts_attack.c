// Second program for chapter 3a: it runs a body on every input and notes which values each name has at each place. It knows no range.
// The names: m: i3 and n: u3 are variables that begin with the inputs, y: u3 is a parameter, j counts in a `for`, g is a shared u3.
// What the body does not decide is drawn: what a call leaves in a name, what g holds outside a lock, whether a call fails and at which wait a limit passes.
// usage: facts_attack < programs > answers
// a program: its number, its tests (operator, two parts), its statements (kind, three numbers, first of the inner blocks, next); written by facts_attack.py
// an answer: for each place the sets of values of m, y, n, j and g, as bits; the bits of m begin at -4; then 1 if a value did not fit where it was stored
#include <stdio.h>
#include <string.h>
enum { SET, ADD, ANY, RETURN, BREAK, CONTINUE, IF, WHILE, LOOP, FOR, LOCK, WITHIN, WAIT, TRY, DEFER, CATCH };
enum { LT, LE, GT, GE, EQ, NE, AND, OR, NOT };
enum { ON, LEFT, BROKE, AGAIN, FAILED, LIMIT };                           // how a chain ends; LIMIT + k: the limit k blocks further out has passed
typedef struct { int op, a, b; } Cond;                                    // a side of a comparison: factor * name + term, as (factor + 10) * 10000 + (term + 50) * 100 + name; name 9: none
typedef struct { int kind, a, b, c, yes, no, next; } Node;
static Cond cond[64]; static Node node[64]; static int v[5], steps, left, locked, limits; static unsigned draw; static unsigned char seen[64][3][5];
static int low(int k) { return k == 0 ? -4 : 0; }
static int any(int n) { draw = draw * 1103515245u + 12345u; return (int)(draw >> 16) % n; }
static int part(int x) { int name = x % 100; if (name == 4 && !locked) v[4] = any(8); return (name == 9 ? 0 : (x / 10000 - 10) * v[name]) + x / 100 % 100 - 50; }
static int holds(int i) {
  Cond *q = &cond[i];
  if (q->op == AND) return holds(q->a) && holds(q->b);
  if (q->op == OR) return holds(q->a) || holds(q->b);
  if (q->op == NOT) return !holds(q->a);
  int a = part(q->a), b = part(q->b);
  return q->op == LT ? a < b : q->op == LE ? a <= b : q->op == GT ? a > b : q->op == GE ? a >= b : q->op == EQ ? a == b : a != b;
}
static void note(int at, int slot) { for (int k = 0; k < 5; k++) seen[at][slot][k] |= (unsigned char)(1u << (v[k] - low(k))); }
static int round8(int k, int x) { return ((x - low(k)) % 8 + 8) % 8 + low(k); }
static int run(int i);
static int loop(int i, Node *s) {
  for (int k = 0; s->kind == LOOP || holds(s->a); k++) {
    int last = k == s->b, r;
    if (++steps > 4000) return LEFT;
    note(i, last ? 2 : 1);
    r = run(last ? s->no : s->yes);
    if (last) return r;                                                   // the count is used up: a `break` there leaves the loop around
    if (r == BROKE) return ON;
    if (r != ON && r != AGAIN) return r;
  }
  return ON;
}
// runs a chain of statements. Slot 0 is behind a statement, 1 and 2 are behind the braces inside
static int run(int i) {
  for (; i >= 0; i = node[i].next) {
    Node *s = &node[i]; int r = ON;
    if (++steps > 4000) return LEFT;
    switch (s->kind) {
      case SET: { int x = part(s->b) + s->c; if (x != round8(s->a, x)) { left = 1; return LEFT; } if (s->a < 4 || locked) v[s->a] = x; break; }
      case ADD: v[s->a] = round8(s->a, v[s->a] + s->b); break;
      case ANY: v[s->a] = round8(s->a, any(8)); break;
      case CATCH: v[s->a] = round8(s->a, any(8)); if (any(2)) { note(i, 1); r = run(s->yes); } break;
      case RETURN: return LEFT;
      case BREAK: return BROKE;
      case CONTINUE: return AGAIN;
      case TRY: if (any(3) == 0) return FAILED; break;
      case WAIT: if (limits && any(3) == 0) return LIMIT + any(limits); break;
      case IF: { int t = holds(s->a); note(i, t ? 1 : 2); r = run(t ? s->yes : s->no); break; }
      case FOR: { int from = part(s->a), to = part(s->b); for (int j = from; j < to; j++) { v[3] = j; note(i, 1); r = run(s->yes); if (r != ON && r != AGAIN) break; } if (r == BROKE || r == AGAIN) r = ON; v[3] = 0; break; }
      case WHILE: case LOOP: r = loop(i, s); break;
      case LOCK: locked = 1; v[4] = any(8); note(i, 1); r = run(s->yes); locked = 0; break;
      case WITHIN: limits++; r = run(s->yes); limits--; if (r == FAILED || r == LIMIT) { note(i, 2); r = run(s->no); } else if (r > LIMIT) r--; break;
      case DEFER: {                                                       // what stands behind it goes first; with b = 1 the part runs only when an error or a limit leaves the block
        int out, before = limits;
        note(i, 0);
        out = run(s->next);
        if (!s->b || out >= FAILED) { limits = 0; note(i, 1); run(s->yes); limits = before; }
        return out;
      }
    }
    if (r != ON) return r;
    note(i, 0);
  }
  return ON;
}
int main(void) {
  int id, nc, ns;
  while (scanf("%d %d %d", &id, &nc, &ns) == 3) {
    for (int i = 0; i < nc; i++) if (scanf("%d %d %d", &cond[i].op, &cond[i].a, &cond[i].b) != 3) return 2;
    for (int i = 0; i < ns; i++) if (scanf("%d %d %d %d %d %d %d", &node[i].kind, &node[i].a, &node[i].b, &node[i].c, &node[i].yes, &node[i].no, &node[i].next) != 7) return 2;
    memset(seen, 0, sizeof seen); left = 0;
    for (int x = 0; x < 8 * 8 * 8 * 6; x++) { v[0] = x % 8 - 4; v[1] = x / 8 % 8; v[2] = x / 64 % 8; v[3] = v[4] = 0; draw = (unsigned)x * 2654435761u; steps = locked = limits = 0; run(0); }
    printf("%d", id);
    for (int i = 0; i < ns; i++) for (int k = 0; k < 3; k++) for (int j = 0; j < 5; j++) printf(" %d", seen[i][k][j]);
    printf(" %d\n", left);
  }
  return 0;
}
