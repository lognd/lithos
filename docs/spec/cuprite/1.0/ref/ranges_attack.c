/* The opponent of ranges.py. It knows nothing of ranges, groups or ends: it gives every part of a board one value inside its
   file, takes one state of supplies, outputs and contacts, solves the whole board as a circuit with real diode curves, and
   looks at every limit. Then it changes single values towards the limit that is nearest, again and again.
   usage: ranges_attack <boards> <tries for each board> <seed> [<code:name>]     with a name: also shows the point
   One line for each board: the limits that some point breaks, as code:name, or `-`. The text form is that of ranges.py. A number
   that the board does not state is taken as bad as it can be. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAXN 40
#define NONE (-1e99)
#define HAS(x) ((x) > -1e98)
#define EPS 1e-7
typedef struct { double k, c; } Lev;
typedef struct { double lo, hi; } Rng;
typedef struct { char n[24], kind; int src[4], ns, sw, blocks; Rng v, in, r, vf; double i, q, drop, duty, eta, p, vr, ir, sink, leak; } Sup;
typedef struct { char n[24]; int sup, prog, nm; char mode[4][16]; Rng i[4]; double inj, most, low; } Part;
typedef struct { char n[24]; int net, part, nu, use[4], cs; Lev min, max, vil, vih, vol, voh; double leak, iol, ioh, imax, inj; Rng pull[4]; } Pin;
typedef struct { char n[24], kind; int a, b, w, by; Rng r, vf; double from, i, v, vr, p, leak; } Two;
enum { IN, ANALOG, OUT, OD, TRI, IO, AOUT };

static char net[MAXN][24];                                  /* 0 is gnd, then the supplies, then the other nets */
static int nn, ns, np, nq, nt, drain[MAXN], leaves[MAXN], safe[MAXN], shares[MAXN], nr, ng;     /* shares: the select of an output whose line has others */
static int joins[MAXN][MAXN], rules[MAXN][MAXN], ohms[MAXN][MAXN];     /* net a reaches net b through parts; also through a gate; through resistors alone */
static int hollow[MAXN], lines[MAXN], far[MAXN][MAXN];      /* nothing on the supply takes a current; the net has open-drain outputs alone; supplies behind its pulls */
static int moved[MAXN], reads[MAXN][MAXN][2], seen[MAXN][MAXN][2];     /* a contact without a gate; what an input has read with it open, closed: 1 low, 2 high, 4 neither */
static Sup S[MAXN]; static Part P[MAXN]; static Pin Q[MAXN]; static Two T[MAXN];
static struct { char n[24]; int what, isv, le; double x; } R[8];
static struct { char n[24]; int s[4], k; } G[8];
static struct { char n[4][24]; int k; } H[8]; static int nh;     /* contacts of which at most one is closed */

static unsigned long long rs;
static double rnd(void) { rs ^= rs << 13; rs ^= rs >> 7; rs ^= rs << 17; return (double)(rs >> 11) / 9007199254740992.0; }

static double num(const char *t) {
    char *e; double x = strtod(t, &e);
    switch (*e) { case 'p': return x * 1e-12; case 'n': return x * 1e-9; case 'u': return x * 1e-6; case 'm': return x * 1e-3;
                  case 'k': return x * 1e3; case 'M': return x * 1e6; }
    return x;
}
static Rng rng(const char *t) { const char *d = strstr(t, "..="); Rng r; r.lo = num(t); r.hi = d ? num(d + 3) : r.lo; return r; }
static Lev lev(const char *t) {
    Lev l = { 0, 0 }; const char *v = strstr(t, "vdd");
    if (!v) { l.c = num(t); return l; }
    l.k = v == t ? 1 : strtod(t, 0); l.c = v[3] ? num(v + 3) : 0; return l;
}
static int node(const char *n) {
    int k; for (k = 0; k < nn; k++) if (!strcmp(net[k], n)) return k;
    strcpy(net[nn], n); return nn++;
}

static void parse(char *line) {
    char *w[24], *a[12]; int n = 0, m = 0, k, sw = 0, prog = 0, blocks = 0; Rng none = { NONE, NONE }; Lev nol = { 0, NONE };
    for (char *t = strtok(line, " \t\n"); t; t = strtok(0, " \t\n")) w[n++] = t;
    if (!n || w[0][0] == '=') return;
    for (k = 1; k < n; k++) if (!strchr(w[k], ':')) {
        if (!strcmp(w[k], "switched")) sw = 1; else if (!strcmp(w[k], "blocks")) blocks = 1; else if (!strcmp(w[k], "program")) prog = 1; else if (strcmp(w[k], "or")) a[m++] = w[k];
    }
#define KEY(name) if (!strncmp(w[k], name ":", sizeof name))
#define VAL (strchr(w[k], ':') + 1)
#define EACH for (k = 1; k < n; k++)
    if (!strcmp(w[0], "port") || !strcmp(w[0], "reg") || !strcmp(w[0], "via") || !strcmp(w[0], "diodes")) {
        Sup *s = &S[++ns]; int from = 1; memset(s, 0, sizeof *s); strcpy(s->n, a[0]); strcpy(net[ns], a[0]); nn = ns + 1;
        s->kind = w[0][0] == 'r' ? (!strcmp(a[1], "linear") ? 'l' : !strcmp(a[1], "buck") ? 'k' : !strcmp(a[1], "boost") ? 'b' : 'x') : w[0][0];
        if (w[0][0] == 'r') from = 2;
        for (k = from; k < m; k++) s->src[s->ns++] = node(a[k]);
        s->sw = sw; s->blocks = blocks; s->v = s->in = s->r = s->vf = none;
        s->i = s->q = s->drop = s->duty = s->eta = s->p = s->vr = s->ir = s->sink = s->leak = NONE;
        EACH { KEY("v") s->v = rng(VAL); KEY("in") s->in = rng(VAL); KEY("r") s->r = rng(VAL); KEY("vf") s->vf = rng(VAL); KEY("i") s->i = num(VAL);
               KEY("q") s->q = num(VAL); KEY("drop") s->drop = num(VAL); KEY("duty") s->duty = num(VAL); KEY("eta") s->eta = num(VAL);
               KEY("p") s->p = num(VAL); KEY("vr") s->vr = num(VAL); KEY("ir") s->ir = num(VAL); KEY("sink") s->sink = num(VAL); KEY("leak") s->leak = num(VAL); }
    } else if (!strcmp(w[0], "part")) {
        Part *p = &P[np++]; memset(p, 0, sizeof *p); strcpy(p->n, a[0]); p->sup = node(a[1]); p->prog = prog; p->inj = p->most = p->low = NONE;
        EACH if (strchr(w[k], ':')) { KEY("inj") { p->inj = num(VAL); continue; } KEY("most") { p->most = num(VAL); continue; } KEY("low") { p->low = num(VAL); continue; }
            *strchr(w[k], ':') = 0; strcpy(p->mode[p->nm], w[k]); p->i[p->nm++] = rng(w[k] + strlen(w[k]) + 1); }
    } else if (!strcmp(w[0], "pin")) {
        Pin *q = &Q[nq++]; char own[24]; memset(q, 0, sizeof *q); strcpy(q->n, a[0]); q->net = node(a[1]); q->part = q->cs = -1;
        strcpy(own, a[0]); *strchr(own, '.') = 0; for (k = 0; k < np; k++) if (!strcmp(P[k].n, own)) q->part = k;
        for (k = 2; k < m; k++) q->use[q->nu++] = !strcmp(a[k], "in") ? IN : !strcmp(a[k], "analog") ? ANALOG : !strcmp(a[k], "out") ? OUT :
                                                  !strcmp(a[k], "od") ? OD : !strcmp(a[k], "tri") ? TRI : !strcmp(a[k], "io") ? IO : AOUT;
        q->min = q->max = q->vil = q->vih = q->vol = q->voh = nol; q->leak = q->iol = q->ioh = q->imax = NONE; q->inj = q->part < 0 ? NONE : P[q->part].inj;
        for (k = 0; k < 4; k++) q->pull[k] = none;
        EACH { KEY("min") q->min = lev(VAL); KEY("max") q->max = lev(VAL); KEY("vil") q->vil = lev(VAL); KEY("vih") q->vih = lev(VAL);
               KEY("vol") q->vol = lev(VAL); KEY("voh") q->voh = lev(VAL); KEY("leak") q->leak = num(VAL); KEY("iol") q->iol = num(VAL);
               KEY("ioh") q->ioh = num(VAL); KEY("imax") q->imax = num(VAL); KEY("inj") q->inj = num(VAL); KEY("up") q->pull[0] = rng(VAL); KEY("down") q->pull[1] = rng(VAL);
               KEY("up0") q->pull[2] = rng(VAL); KEY("down0") q->pull[3] = rng(VAL); KEY("cs") { q->cs = node(VAL); if (q->cs > ns && !safe[q->cs]) safe[q->cs] = 2; } }
    } else if (!strcmp(w[0], "res") || !strcmp(w[0], "cap") || !strcmp(w[0], "diode") || !strcmp(w[0], "contact") || !strcmp(w[0], "pot")) {
        Two *t = &T[nt++]; memset(t, 0, sizeof *t); strcpy(t->n, a[0]); t->kind = !strcmp(w[0], "contact") ? 'k' : w[0][0];
        t->a = node(a[1]); t->b = node(a[t->kind == 'p' ? 3 : 2]); t->w = t->kind == 'p' ? node(a[2]) : -1;
        t->r = t->vf = none; t->from = 0; t->i = t->v = t->vr = t->p = t->leak = NONE; t->by = -1;
        EACH { KEY("r") t->r = rng(VAL); KEY("vf") t->vf = rng(VAL); KEY("from") t->from = num(VAL); KEY("i") t->i = num(VAL);
               KEY("v") t->v = num(VAL); KEY("vr") t->vr = num(VAL); KEY("p") t->p = num(VAL); KEY("leak") t->leak = num(VAL); }
    } else if (!strcmp(w[0], "open_drain")) { for (k = 0; k < m; k++) drain[node(a[k])] = 1; }
    else if (!strcmp(w[0], "leaves")) { for (k = 0; k < m; k++) leaves[node(a[k])] = 1; }
    else if (!strcmp(w[0], "safe")) safe[node(a[0])] = !strcmp(a[1], "low") ? 1 : 2;
    else if (!strcmp(w[0], "apart")) { H[nh].k = 0; for (k = 0; k < m; k++) strcpy(H[nh].n[H[nh].k++], a[k]); nh++; }
    else if (!strcmp(w[0], "group")) { strcpy(G[ng].n, a[0]); G[ng].k = 0; for (k = 1; k < m; k++) G[ng].s[G[ng].k++] = node(a[k]); ng++; }
    else if (!strcmp(w[0], "require")) { char *d = strrchr(a[1], '.'); R[nr].isv = d[1] == 'v'; *d = 0; strcpy(R[nr].n, a[0]);
        R[nr].what = node(a[1]); R[nr].le = a[2][0] == '<'; R[nr++].x = num(a[3]); }
}

static void close_up(int m[MAXN][MAXN]) {
    for (int k = 0; k < nn; k++) for (int i = 0; i < nn; i++) for (int j = 0; j < nn; j++) m[i][j] |= m[i][k] && m[k][j];
}
static void reach(void) {
    int k, i, j; memset(joins, 0, sizeof joins); memset(ohms, 0, sizeof ohms); memset(shares, 0, sizeof shares);
    for (k = 0; k < nq; k++) for (j = 0; j < nq; j++) if (j != k && Q[k].cs > ns && Q[j].net == Q[k].net && !(Q[j].nu == 1 && Q[j].use[0] == IN)) shares[Q[k].cs] = 1;
    for (k = 0; k < nt; k++) for (j = 0; j < nq; j++) if (T[k].kind == 'k' && !strncmp(Q[j].n, T[k].n, strcspn(Q[j].n, ".")) && Q[j].nu == 1 && Q[j].use[0] == IN) T[k].by = Q[j].net;
    for (k = 0; k < nn; k++) joins[k][k] = ohms[k][k] = 1;
    for (k = 0; k < nt; k++) if ((T[k].kind == 'r' || T[k].kind == 'p') && T[k].a > ns && T[k].b > ns) ohms[T[k].a][T[k].b] = ohms[T[k].b][T[k].a] = 1;
    close_up(ohms);
    for (k = 0; k < nt; k++) { int e[3] = { T[k].a, T[k].b, T[k].w }; if (T[k].kind == 'c') continue;
        for (i = 0; i < 3; i++) for (j = 0; j < 3; j++) if (e[i] > ns && e[j] > ns) joins[e[i]][e[j]] = 1; }
    close_up(joins); memcpy(rules, joins, sizeof rules);
    for (k = 0; k < nt; k++) if (T[k].by > ns) { if (T[k].a > ns) rules[T[k].by][T[k].a] = 1; if (T[k].b > ns) rules[T[k].by][T[k].b] = 1; }
    close_up(rules);
    for (k = 1; k <= ns; k++) { hollow[k] = 1; for (j = 0; j < np; j++) if (P[j].sup == k && P[j].nm && P[j].i[0].hi > 0) hollow[k] = 0; }
    for (k = ns; k > 0; k--) if (S[k].kind == 'l' || S[k].kind == 'k' || S[k].kind == 'b' || S[k].kind == 'x' || (S[k].kind == 'v' && !S[k].sw && !hollow[k])) hollow[S[k].src[0]] = 0;
    memset(far, 0, sizeof far); memset(reads, 0, sizeof reads); memset(seen, 0, sizeof seen);
    for (i = 0; i < nn; i++) {
        int od = 0, other = 0;
        for (j = 0; j < nq; j++) for (k = 0; k < Q[j].nu; k++) if (ohms[Q[j].net][i]) { od |= Q[j].use[k] == OD; other |= Q[j].use[k] != OD && Q[j].use[k] != IN && Q[j].use[k] != ANALOG; }
        lines[i] = od && !other;
        for (k = 0; k < nt; k++) if (T[k].kind == 'r' || T[k].kind == 'd') { if (T[k].a <= ns && joins[T[k].b][i]) far[i][T[k].a] = 1; if (T[k].b <= ns && joins[T[k].a][i]) far[i][T[k].b] = 1; }
        for (j = 0; j < nq; j++) if (Q[j].part >= 0 && joins[Q[j].net][i] && (HAS(Q[j].pull[0].lo) || HAS(Q[j].pull[2].lo))) far[i][P[Q[j].part].sup] = 1;
    }
    for (k = 0; k < nt; k++) { moved[k] = T[k].kind == 'k'; for (j = 0; j < nq; j++) if (!strncmp(Q[j].n, T[k].n, strlen(T[k].n)) && Q[j].n[strlen(T[k].n)] == '.') moved[k] = 0; }
}
static int torn(const Pin *p, const Pin *q) {                /* who selects one of two outputs selects the other too: no select, one for both, one at ground */
    if (p->cs <= ns || q->cs <= ns) return 1;
    for (int k = 0; k < nn; k++) if (rules[k][p->cs] && rules[k][q->cs]) return 1;
    return 0;
}

/* the limits: how far the worst point so far goes beyond each, and that point */
#define GENES 340
typedef struct { char id[40]; double worst; double g[GENES]; } Lim;
static Lim L[200]; static int nl; static double *now;
static int judge;                                            /* 0: this point does not stand still, nothing may be read from it */
static void hit(const char *code, const char *who, double beyond) {
    char id[40]; int k;
    if (!judge || beyond != beyond) return;
    snprintf(id, sizeof id, "%s:%s", code, who);
    for (k = 0; k < nl; k++) if (!strcmp(L[k].id, id)) break;
    if (k == nl) { if (nl == 200) return; strcpy(L[nl].id, id); L[nl++].worst = -1e300; }
    if (beyond > L[k].worst) { L[k].worst = beyond; memcpy(L[k].g, now, sizeof L[k].g); }
}
static double rel(double x, double lim) { return (x - lim - 1e-10) / (fabs(lim) + 1e-6); }

/* the circuit: V[a] - V[b] = r*i + e for each link */
typedef struct { int a, b; double r, e, i, rev; int seg; double v0, v1, from; int isd, out; } Link;      /* out: an output, 1 with its drop, 2 without, 3 lets go */
static Link K[120]; static int nk; static double V[MAXN], push[MAXN]; static int fixedv[MAXN];
static double loose[MAXN], leaked[MAXN];                    /* where a net stands that nothing holds; what parts that block let into a supply */
static int solve(void) {
    static double A[MAXN + 120][MAXN + 121]; int at[MAXN], n = 0, m, k, c, q, j;
    for (k = 0; k < nn; k++) at[k] = fixedv[k] ? -1 : n++;
    m = n + nk;
    for (k = 0; k < m; k++) for (c = 0; c <= m; c++) A[k][c] = 0;
    for (k = 0; k < nn; k++) if (at[k] >= 0) { A[at[k]][at[k]] = 1e-13; A[at[k]][m] = push[k] + 1e-13 * loose[k]; }
    for (k = 0; k < nk; k++) {
        Link *l = &K[k]; int row = n + k; double r = l->r, e = l->e;
        if (l->isd) {                                        /* a diode: open, on its way up, or conducting */
            if (l->seg == 0) { A[row][row] = 1; continue; }
            if (l->seg == 2) {                               /* the first current of its table: the voltage finds itself */
                A[row][row] = 1; A[row][m] = l->from;
                if (at[l->a] >= 0) A[at[l->a]][row] += 1;
                if (at[l->b] >= 0) A[at[l->b]][row] -= 1;
                continue;
            }
            r = l->seg == 1 ? l->r : 0; e = l->seg == 1 ? l->v0 : l->v1;
        }
        if (l->out == 3) { A[row][row] = 1; continue; }
        if (l->out == 2) e = -l->rev;
        A[row][row] = -(r > 1e-9 ? r : 1e-9); A[row][m] = e;
        if (at[l->a] >= 0) { A[row][at[l->a]] += 1; A[at[l->a]][row] += 1; } else A[row][m] -= V[l->a];
        if (at[l->b] >= 0) { A[row][at[l->b]] -= 1; A[at[l->b]][row] -= 1; } else A[row][m] += V[l->b];
    }
    for (c = 0; c < m; c++) {
        for (q = c, k = c + 1; k < m; k++) if (fabs(A[k][c]) > fabs(A[q][c])) q = k;
        if (fabs(A[q][c]) < 1e-16) return 0;
        if (q != c) for (j = c; j <= m; j++) { double t = A[c][j]; A[c][j] = A[q][j]; A[q][j] = t; }
        for (k = 0; k < m; k++) if (k != c && A[k][c] != 0) { double f = A[k][c] / A[c][c]; for (j = c; j <= m; j++) A[k][j] -= f * A[c][j]; }
    }
    for (k = 0; k < nn; k++) if (at[k] >= 0) V[k] = A[at[k]][m] / A[at[k]][at[k]];
    for (k = 0; k < nk; k++) K[k].i = A[n + k][m] / A[n + k][n + k];
    return 1;
}
static int settle(void) {
    for (int k = 0; k < nk; k++) { K[k].seg = 0; if (K[k].out) K[k].out = 1; }
    for (int turn = 0; turn < 60; turn++) {
        int worst = -1, to = 0; double by = 1e-9;
        if (!solve()) return 0;
        for (int k = 0; k < nk; k++) if (K[k].isd) {
            Link *l = &K[k]; double v = V[l->a] - V[l->b];
            if (l->seg == 0 && v - l->v0 > by) { by = v - l->v0; worst = k; to = l->from > 0 ? 1 : 3; }
            if ((l->seg == 1 || (l->seg == 3 && l->from == 0)) && -l->i * 1e3 > by) { by = -l->i * 1e3; worst = k; to = 0; }
            if (l->seg == 1 && (l->i - l->from) * 1e3 > by) { by = (l->i - l->from) * 1e3; worst = k; to = l->r > 0 ? 3 : 2; }
            if (l->seg == 2 && v - l->v1 > by) { by = v - l->v1; worst = k; to = 3; }
            if (l->seg == 2 && l->v0 - v > by) { by = l->v0 - v; worst = k; to = 1; }
            if (l->seg == 3 && l->from > 0 && (l->from - l->i) * 1e3 > by) { by = (l->from - l->i) * 1e3; worst = k; to = l->r > 0 ? 1 : 2; }
        }
        if (worst < 0) for (int k = 0; k < nk && worst < 0; k++) if (K[k].out) {      /* an output drops only when it gives current (low: takes it) */
            Link *l = &K[k]; double v = V[l->a] - V[l->b];
            if (l->out == 1 && l->i < -1e-13) { l->out = 3; worst = -2; break; }
            if (l->out == 3 && v < -l->rev - 1e-9) { l->out = 2; worst = -2; break; }      /* pushed beyond its supply it gives way, by its drop */
            if (l->out == 3 && v > l->e + 1e-9) { l->out = 1; worst = -2; break; }
            if (l->out == 2 && l->i > 1e-13) { l->out = 3; worst = -2; break; }
        }
        if (worst == -1) return 1;
        if (worst >= 0) K[worst].seg = to;
    }
    return 0;
}
static Link *add(int a, int b, double r, double e) { Link *l = &K[nk++]; memset(l, 0, sizeof *l); l->a = a; l->b = b; l->r = r; l->e = e; return l; }
static double in(Rng r, double g) { return r.lo + g * (r.hi - r.lo); }
static double at(Lev l, double s) { return l.k * s + l.c; }

/* one point: g[] says for every free choice where it stands between its ends */
static void point(double *g) {
    int k, j, on[MAXN] = { 0 }, live[MAXN], use[MAXN], act[MAXN], out[MAXN], waits[MAXN], weak[MAXN] = { 0 }, w = 0, mode, lt[MAXN][2], lo[MAXN], lc[MAXN]; double high[MAXN] = { 0 }, all = 0, quiet = 0, lk[MAXN], u[MAXN][4];
    double load[MAXN] = { 0 }, back[MAXN] = { 0 }, drops[MAXN][4], u0[MAXN], rest[MAXN], takes[MAXN] = { 0 }, seep[MAXN], own[MAXN]; int via[MAXN], loosed[MAXN] = { 0 };
#define G01 (g[w++])
    double full[MAXN], rise[MAXN], stop[MAXN]; int ramp = G01 > 0.7;       /* ramp: the supplies are on their way up, each one somewhere between 0 and its voltage */
    now = g; judge = 1; nk = 0;
    for (k = 0; k < nn; k++) { fixedv[k] = k <= ns; V[k] = 0; push[k] = 0; }
    for (k = 1; k <= ns; k++) {                                 /* the supplies */
        Sup *s = &S[k]; double a = G01, t = G01, d = G01; int f = 0, m = 1; rest[k] = G01; rise[k] = G01; stop[k] = G01; double top = 0;
        for (j = 0; j < s->ns; j++) { f |= on[s->src[j]]; m &= on[s->src[j]]; if (high[s->src[j]] > top) top = high[s->src[j]]; drops[k][j] = G01; }
        high[k] = HAS(s->v.lo) ? s->v.hi : top;
        on[k] = s->kind == 'p' ? a > 0.3 : s->kind == 'd' ? f : m && (!s->sw || a > 0.3);
        u0[k] = t;
        if (on[k] && HAS(s->v.lo)) V[k] = full[k] = in(s->v, t); else if (!on[k]) { V[k] = d > 0.7 && !hollow[k] ? t * high[k] : 0; loosed[k] = d > 0.4 && hollow[k]; }     /* where nothing takes a current: a net like others */
    }
    double none = G01; mode = (int)(G01 * 3.99); double height = G01;      /* none: how many pins of a processor are still as the reset left them */
    for (k = 0; k < np; k++) lk[k] = G01;
    for (k = 1; k <= ns; k++) if (on[k] && high[k] > all) all = high[k];
    int from = w, turns = 1;
    for (k = 1; k <= ns; k++) { load[k] = 0; if (S[k].kind == 'v') turns = 6; }
    for (int turn = 0; turn < turns; turn++) {                 /* loads and the supplies behind parts depend on each other */
        for (k = 1; k <= ns; k++) if (ramp && on[k] && HAS(S[k].v.lo)) {      /* no regulator gives more than it gets, but one that boosts, and that one needs its least input */
            double a = S[k].ns ? V[S[k].src[0]] : 1e9, v = rise[k] * full[k], best[4 * MAXN]; int nb = 0, up = S[k].kind == 'b' || S[k].kind == 'x';
            for (j = 0; j < np; j++) if (HAS(P[j].low)) { best[nb++] = P[j].low * (1 + 1e-9); best[nb++] = P[j].low * 1.01; }      /* the moments at which a part begins to work, or a regulator */
            for (j = 1; j <= ns; j++) if (HAS(S[j].in.lo)) best[nb++] = S[j].in.lo * (1 + 1e-9);
            if (stop[k] > 0.3 && nb) { double x = best[(int)(rise[k] * (nb - 1e-6))]; if (x < full[k]) v = x; }
            V[k] = up ? a >= (HAS(S[k].in.lo) ? S[k].in.lo : 0) ? v : 0 : v < a ? v : a; }
        else if (on[k] && S[k].kind == 'd') {
            V[k] = 0;
            for (j = 0; j < S[k].ns; j++) if (on[S[k].src[j]] && V[S[k].src[j]] - drops[k][j] * S[k].vf.hi > V[k]) V[k] = V[S[k].src[j]] - drops[k][j] * S[k].vf.hi;
        }
        w = from; nk = 0; quiet = 0;
        for (k = 1; k <= ns; k++) { via[k] = -1; fixedv[k] = !(on[k] && S[k].kind == 'v') && !loosed[k]; if (!fixedv[k] && !loosed[k]) { if (!turn) V[k] = V[S[k].src[0]]; via[k] = nk; add(S[k].src[0], k, in(S[k].r, u0[k]), 0); } }
        for (k = 0; k < nt; k++) {                                  /* the parts with two ends */
            Two *t = &T[k]; double x = G01, y = G01, z = G01; lt[k][0] = lt[k][1] = -1; seep[k] = 0;
            if (t->kind == 'r') { lt[k][0] = nk; add(t->a, t->b, in(t->r, x), 0); }
            if (t->kind == 'k') for (j = 0; j < nh; j++) {
                int mine = 0, other = 0, a, b; for (a = 0; a < H[j].k; a++) { mine |= !strcmp(H[j].n[a], t->n); for (b = 0; b < k; b++) other |= !strcmp(H[j].n[a], T[b].n) && lt[b][0] >= 0; }
                if (mine && other) y = 0; }
            if (t->kind == 'k' && y > 0.5) { lt[k][0] = nk; add(t->a, t->b, in(t->r, x), 0); }
            if (t->kind == 'd' || (t->kind == 'k' && y <= 0.5)) {      /* what it leaks while it blocks, from b to a; a contact also the other way */
                double q = HAS(t->leak) ? t->leak : t->kind == 'd' ? 1e-3 : 0; seep[k] = t->kind == 'd' ? q * z : q * (2 * z - 1); }
            if (t->kind == 'p') { double r = in(t->r, x); lt[k][0] = nk; add(t->a, t->w, r * y, 0); lt[k][1] = nk; add(t->w, t->b, r * (1 - y), 0); }
            if (t->kind == 'd') { Link *l; lt[k][0] = nk; l = add(t->a, t->b, 0, 0); l->isd = 1; l->from = t->from; l->v1 = in(t->vf, x); l->v0 = t->from > 0 ? y * l->v1 : l->v1;
            if (t->from > 0 && G01 > 0.5) l->r = (l->v1 - l->v0) / t->from; }      /* a slope up to the first current, or a knee */
        }
        for (k = 0; k < nq; k++) {                                  /* the pins */
            Pin *q = &Q[k]; double a = G01, b = G01, c = G01, d = G01, e = G01, f = G01; int s = q->part < 0 ? 0 : P[q->part].sup, prog = q->part >= 0 && P[q->part].prog;
            double leak = HAS(q->leak) ? q->leak : 1e-3, vs = V[s];
            live[k] = q->part < 0 || (on[s] && !(ramp && HAS(P[q->part].low) && vs < P[q->part].low)); use[k] = q->use[(int)(a * 0.999 * q->nu)]; waits[k] = prog && G01 < none;
            act[k] = use[k] != IN && use[k] != ANALOG && live[k] && !waits[k];
            out[k] = 0; lo[k] = lc[k] = -1; quiet += HAS(q->leak) ? q->leak : 0;
            if (act[k]) out[k] = use[k] == OUT || use[k] == AOUT ? 1 + (b > 0.5) : use[k] == OD ? b > 0.5 : (int)(b * 2.999);
            if (out[k] && use[k] == AOUT) {                     /* an amplifier holds its voltage: it takes current to ground, or gives it from its supply */
                lo[k] = nk; if (out[k] == 1) add(q->net, 0, 0, c * vs); else add(s, q->net, 0, c * vs);
            } else {
            weak[k] = out[k] && G01 > 0.85;                     /* beyond the current for which its level is stated: any level */
            if (out[k] == 1) { lo[k] = nk; add(q->net, 0, 0, c * (weak[k] ? vs : HAS(q->vol.c) ? at(q->vol, vs) : 0.5 * vs))->out = 1; }
            if (out[k] == 2) { double h = weak[k] ? 0 : HAS(q->voh.c) ? at(q->voh, vs) : 0.5 * vs; Link *l; lo[k] = nk; l = add(s, q->net, 0, c * (h < vs ? vs - h : 0)); l->out = 1; l->rev = weak[k] ? 0 : l->e; }
            }
            int held = !prog || !(use[k] == OUT || use[k] == AOUT || (use[k] == ANALOG && b > 0.5));      /* a processor has its pull while the pin reads; a converter may take it off */
            for (j = 0; j < 4; j++) if (HAS(q->pull[j].lo) && (live[k] ? (j < 2) == !waits[k] && (j > 1 || held) : (prog ? ramp && j > 1 : j < 2) && b > 0.5)) add(j & 1 ? q->net : s, j & 1 ? 0 : q->net, in(q->pull[j], d), 0);
            if (q->part >= 0 && q->max.k > 0) { Link *l; lc[k] = nk; l = add(q->net, s, 0, 0); l->isd = 1; l->v0 = l->v1 = q->max.c + 20 * e * e * e; }
            u[k][1] = 2 * f - 1; if (u[k][1] > 0 && !(live[k] && all > 0)) u[k][1] = 0;
            u[k][1] *= leak; u[k][2] = q->part < 0 ? all : vs;
        }
        if (w > GENES) { fprintf(stderr, "too many choices\n"); exit(2); }
        for (k = 0; k < nn; k++) push[k] = loose[k] = 0;
        for (k = 1; k <= ns; k++) if (!fixedv[k]) push[k] = -takes[k];
        for (k = 1; k <= ns; k++) if (loosed[k]) {              /* what an open switch before it and the diodes behind it let through */
            leaked[k] = S[k].ns && S[k].kind == 'v' && on[S[k].src[0]] ? rest[k] * (HAS(S[k].ir) ? S[k].ir : 1) : 0;
            for (j = 1; j <= ns; j++) for (int i = 0; i < S[j].ns; i++) if (S[j].kind == 'd' && on[j] && S[j].src[i] == k) leaked[k] += u0[k] * (HAS(S[j].ir) ? S[j].ir : 1);
            push[k] += leaked[k]; loose[k] = u0[k] * all; }
        for (k = 0; k < nq; k++) { double x = G01 > 0.5 ? height : G01; if (u[k][2] * x > loose[Q[k].net]) loose[Q[k].net] = u[k][2] * x; }
        for (k = 0; k < nq; k++) if (!fixedv[Q[k].net]) push[Q[k].net] += u[k][1];
        for (k = 0; k < nt; k++) { if (!fixedv[T[k].a]) push[T[k].a] += seep[k]; if (!fixedv[T[k].b]) push[T[k].b] -= seep[k]; }
        for (j = 0; ; j++) {
            int again = 0;
            if (!settle()) { judge = 0; return; }
            for (k = 0; k < nq; k++) { double x = u[k][1]; int n = Q[k].net;         /* a pin leaks to its supply or to ground, never beyond */
                if (x && !fixedv[n] && ((x > 0 && V[n] > u[k][2] + 1e-9) || (x < 0 && V[n] < -1e-9))) { push[n] -= x; u[k][1] = 0; again = 1; } }
            for (k = 0; k < nt; k++) { double x = seep[k], v = V[T[k].b] - V[T[k].a];      /* from the higher net to the lower one alone */
                if (x && (x > 0 ? v < 1e-9 : v > -1e-9)) { if (!fixedv[T[k].a]) push[T[k].a] -= x; if (!fixedv[T[k].b]) push[T[k].b] += x; seep[k] = 0; again = 1; } }
            for (k = 1; k <= ns; k++) if (loosed[k] && leaked[k] > 0 && V[k] > all) { push[k] -= leaked[k]; leaked[k] = 0; again = 1; }
            if (!again || j > 12) break;
        }
        for (k = 0; k <= ns; k++) load[k] = back[k] = own[k] = 0;
        for (k = 0; k < nq; k++) if (Q[k].net <= ns) own[Q[k].net] -= u[k][1];
        for (k = 0; k < nt; k++) { if (T[k].a <= ns) own[T[k].a] -= seep[k]; if (T[k].b <= ns) own[T[k].b] += seep[k]; }
        for (k = 0; k <= ns; k++) load[k] = own[k];             /* what leaks out of a supply */
        for (k = 0; k < nk; k++) { int own = 0; for (j = 1; j <= ns; j++) own |= !fixedv[j] && via[j] == k; if (own) continue; if (K[k].a <= ns) load[K[k].a] += K[k].i; if (K[k].b <= ns) load[K[k].b] -= K[k].i; }
        for (k = ns; k > 0; k--) {
            Sup *s = &S[k];
            if (!on[k] && s->ns && s->kind != 'd' && on[s->src[0]]) { back[k] += HAS(s->ir) ? s->ir : s->kind == 'v'; load[s->src[0]] += HAS(s->ir) ? s->ir : 0; }      /* an open switch leaks */
            else if (!on[k] && s->kind != 'p' && s->kind != 'd' && !s->blocks && back[k] - load[k] > 0) load[s->src[0]] -= back[k] - load[k];
            if (!on[k]) continue;
            for (j = 0; j < np; j++) if (P[j].sup == k) {
                int m = 0, i; for (i = 0; i < P[j].nm; i++) if (i == mode) m = i;
                load[k] += P[j].nm ? in(P[j].i[m], lk[j]) : 10;
            }
            double x = load[k] > 0 ? load[k] : 0, q = HAS(s->q) ? s->q : 1;
            takes[k] = load[k] - own[k];                        /* without what flows through its nets: that is in the circuit */
            for (j = 0; j < nk; j++) { int own = 0, i; for (i = 1; i <= ns; i++) own |= !fixedv[i] && via[i] == j; if (own) continue; if (K[j].a == k) takes[k] -= K[j].i; if (K[j].b == k) takes[k] += K[j].i; }
            if (s->kind == 'l') load[s->src[0]] += x + q * rest[k];
            if (s->kind == 'k' || s->kind == 'b' || s->kind == 'x') load[s->src[0]] += x * V[k] / (V[s->src[0]] * (HAS(s->eta) ? s->eta + (1 - s->eta) * (1 - rest[k]) : 0.05)) + q * rest[k];
            if (s->kind == 'v') load[s->src[0]] += load[k];
            if (s->kind == 'd') for (j = 0; j < s->ns; j++) { int a = s->src[j];
                if (on[a] && V[a] - drops[k][j] * s->vf.hi > V[k] - 1e-9) { load[a] += x; x = 0; }
                else if (!on[a]) back[a] += HAS(s->ir) ? s->ir : 1;
                else if (V[k] > V[a]) load[a] -= HAS(s->ir) ? s->ir : 1; }
        }
    }
    /* does the point stand still? nothing that is off can give a current; a regulator takes none, its output would rise */
    int still = 1, huge = 0;
    quiet = quiet * (1 + 1e-6) + 1e-10;
    for (k = 0; k < nk; k++) if (fabs(K[k].i) > 1e5) huge = 1;
    for (k = 1; k <= ns; k++) {
        double sink = HAS(S[k].sink) ? S[k].sink : 0;
        if (!on[k] && !loosed[k] && V[k] > 1e-9 && back[k] - load[k] <= quiet) still = 0;      /* what the pins leak lifts no supply on which a part takes it */
        if (on[k] && S[k].kind != 'p' && load[k] < -fmax(sink, quiet) && !ramp && V[k] < high[k] - 1e-9 && HAS(S[k].v.lo)) judge = 0;
    }
    for (k = 0; k < nt; k++) if (T[k].by > ns && safe[T[k].by]) for (j = 0; j < nq; j++) if (!strncmp(Q[j].n, T[k].n, strcspn(Q[j].n, ".")) && HAS(Q[j].vil.c)) {
        double vs = Q[j].part < 0 ? 0 : V[P[Q[j].part].sup]; int closed = lt[k][0] >= 0, low = V[Q[j].net] <= at(Q[j].vil, vs), up = V[Q[j].net] >= at(Q[j].vih, vs);
        if (closed ? (safe[T[k].by] == 1 ? low : up) : (safe[T[k].by] == 1 ? up : low)) judge = 0;
    }
    for (k = 0; k < nq; k++) if (weak[k] && (!HAS(out[k] == 1 ? Q[k].iol : Q[k].ioh) || K[lo[k]].i <= (out[k] == 1 ? Q[k].iol : Q[k].ioh))) judge = 0;
    for (k = 0; k < nq; k++) if (out[k] && use[k] == AOUT && K[lo[k]].i < -1e-9 && !(out[k] == 2 && K[lo[k]].e < 1e-9)) judge = 0;
    for (k = 0; k < nq && ramp; k++) if (Q[k].part >= 0) { int d = P[Q[k].part].sup; if (live[k] != (on[d] && !(HAS(P[Q[k].part].low) && V[d] < P[Q[k].part].low))) return; }      /* it works where it was taken to */
    if (!judge || !still) return;                            /* the rest asks for a point that lasts */
    int idle[MAXN];                                          /* nobody drives the select of this output, and its chip reads it as low: it is on whatever else the program selects */
    for (k = 0; k < nq; k++) { int c = Q[k].cs, low = 0, held = 0; for (j = 0; j < nq; j++) if (c > ns) {
            held |= act[j] && rules[Q[j].net][c]; low |= Q[j].net == c && Q[j].part == Q[k].part && HAS(Q[j].vil.c) && V[c] <= at(Q[j].vil, V[P[Q[k].part].sup]); }
        Part *p = Q[k].part < 0 ? 0 : &P[Q[k].part]; double vs = p ? V[p->sup] : 0;      /* below its least supply nothing is known of a part */
        int works = p && on[p->sup] && vs >= (HAS(p->low) ? p->low : 0); idle[k] = low && !held && works;
        for (j = 0; j < nq && ramp; j++) if (c > ns && works && !held && Q[j].net == c && Q[j].part == Q[k].part && HAS(Q[j].vil.c)) hit("C50201", net[c], at(Q[j].vih, vs) - V[c] - EPS); }
    /* which outputs stand against each other */
    for (k = 0; k < nq; k++) if (out[k]) {
        if (Q[k].net <= ns) hit("C50301", net[Q[k].net], 1);
        for (j = 0; j < k; j++) if (out[j] && Q[j].net == Q[k].net && Q[k].net > ns && (out[j] != out[k] || use[j] == AOUT || use[k] == AOUT) && (use[j] != TRI || use[k] != TRI || torn(&Q[j], &Q[k]) || idle[j] || idle[k]))
            hit(drain[Q[k].net] ? "C50303" : "C50301", net[Q[k].net], 1);
        for (j = 0; j < k; j++) if (out[j] && Q[j].net == Q[k].net) judge = 0;      /* two at once: nothing else is read here */
    }
    if (!judge) return;
    if (ramp) return;                                        /* the rest asks for supplies that stand still */
    for (k = 0; k < ng; k++) { int a = 0; for (j = 0; j < G[k].k; j++) a += on[G[k].s[j]]; hit("C52101", G[k].n, a && a < G[k].k ? 1 : -1); }
    /* (c) and (d): the level at each input */
    for (k = 0; k < nq; k++) {
        Pin *q = &Q[k]; int n = q->net, mine = 0, driven = 0, tri = 0, drives = -1; double vs = q->part < 0 ? 0 : V[P[q->part].sup];
        if (!live[k] || !HAS(q->vil.c)) continue;
        if (n <= ns) { double x = V[n] - at(q->vil, vs), y = at(q->vih, vs) - V[n]; if (q->nu == 1 && use[k] == IN) hit("C50201", q->n, (x < y ? x : y) - EPS); continue; }
        for (j = 0; j < nq; j++) if (rules[Q[j].net][n]) {
            if (Q[j].part >= 0 && P[Q[j].part].prog && use[j] != IN && use[j] != ANALOG) { mine = 1; driven |= act[j]; }
            tri |= use[j] == TRI; if (out[j]) drives = j;
        }
        double low = V[n] - at(q->vil, vs), up = at(q->vih, vs) - V[n];
        if (safe[n] && !driven) hit("C50201", net[n], fmax(safe[n] == 1 ? low : up, shares[n] ? up : -1) - EPS);
        if (leaves[n] || use[k] == OUT || use[k] == AOUT || use[k] == ANALOG || (mine && !driven) || waits[k]) continue;
        if (tri && drives < 0) continue;
        for (j = 0; j < nq; j++) if (out[j] && use[j] != AOUT && joins[Q[j].net][n]) {     /* beyond the stated current the level can be anything */
            double lim = out[j] == 1 ? Q[j].iol : Q[j].ioh;
            hit(drain[Q[j].net] ? "C50302" : "C50801", net[Q[j].net], huge ? -1 : rel(K[lo[j]].i, HAS(lim) ? lim : 2e-6) - EPS);
        }
        int near = 0, level = 0;                             /* the output on this net, or the only one behind resistors, says which level it is */
        for (j = 0; j < nq; j++) if (out[j] && ohms[Q[j].net][n]) { int is = use[j] == AOUT ? 0 : out[j]; if (Q[j].net == n) { level = is; near = 1; break; } near++; level = is; }
        if (drives < 0 && lines[n]) {                        /* outputs that only pull low have let go: high, if a supply behind a pull is on, or there is none */
            int some = 0, any = 0; for (j = 1; j <= ns; j++) if (far[n][j]) { any = 1; some |= on[j]; }
            if (some || !any) { near = 1; level = 2; }
        }
        for (j = 0; j < nt; j++) if (moved[j] && ((T[j].a > ns && ohms[T[j].a][n]) || (T[j].b > ns && ohms[T[j].b][n]))) {
            int closed = lt[j][0] >= 0; reads[j][k][closed] |= low <= EPS ? 1 : up <= EPS ? 2 : 4; seen[j][k][closed]++; }
        hit(drives >= 0 ? "C50801" : "level", net[n], (near == 1 && level ? (level == 1 ? low : up) : low < up ? low : up) - EPS);
    }
    /* (a) voltages, (b) currents */
    for (j = 0; j < np && !huge; j++) {                      /* a part as a whole: its supply pins, its ground pins, all that goes in beyond the limits */
        double low = 0, up = 0, in0 = 0, i = P[j].nm && on[P[j].sup] ? in(P[j].i[mode < P[j].nm ? mode : 0], lk[j]) : 0;
        for (k = 0; k < nq; k++) if (Q[k].part == j) { if (out[k] == 1) low += K[lo[k]].i; if (out[k] == 2) up += K[lo[k]].i; if (lc[k] >= 0) in0 += K[lc[k]].i; }
        if (HAS(P[j].most)) hit("C50601", P[j].n, rel(fmax(low, up) + i, P[j].most) - EPS);
        if (HAS(P[j].inj)) hit("C50501", P[j].n, rel(in0, P[j].inj) - EPS);
    }
    for (k = 0; k < nq; k++) {
        Pin *q = &Q[k]; int n = q->net; double vs = q->part < 0 ? 0 : V[P[q->part].sup], inj = q->inj;
        if (n && n <= ns && !on[n] && !(q->nu == 1 && use[k] == IN)) continue;                /* the limits of a supply pin count while the supply is on */
        if (!HAS(q->max.c)) hit("C50501", q->n, 1);
        else if (lc[k] >= 0 && HAS(inj)) hit("C50501", q->n, rel(n <= ns ? (V[n] > at(q->max, vs) + EPS ? 1e9 : -1) : K[lc[k]].i, inj) - EPS);
        else hit("C50501", q->n, V[n] - at(q->max, vs) - EPS);
        if (HAS(q->min.c)) hit("C50501", q->n, at(q->min, vs) - V[n] - EPS);
        int read = 0; for (j = 0; j < nq; j++) read |= joins[n][Q[j].net] && HAS(Q[j].vil.c) && use[j] != OUT && use[j] != AOUT && use[j] != ANALOG && !leaves[Q[j].net];
        if (out[k] && !huge && (HAS(q->imax) || (!read && use[k] != AOUT))) { double lim = HAS(q->imax) ? q->imax : out[k] == 1 ? q->iol : q->ioh; hit("C50601", q->n, rel(K[lo[k]].i, HAS(lim) ? lim : 2e-6) - EPS); }
    }
    for (k = 0; k < nt; k++) {
        Two *t = &T[k]; double v = V[t->a] - V[t->b], i = lt[k][0] < 0 ? 0 : K[lt[k][0]].i;
        if (t->kind == 'c' || t->kind == 'k') hit("C50501", t->n, HAS(t->v) ? fmax(rel(v, t->v), rel(-v, HAS(t->vr) ? t->vr : t->v)) - EPS : 1);
        if (t->kind == 'd') hit("C50501", t->n, HAS(t->vr) ? rel(-v, t->vr) - EPS : 1);
        if (t->kind == 'r' && HAS(t->i)) hit("C50601", t->n, rel(fabs(i), t->i) - EPS);
        if (t->kind == 'd' || t->kind == 'k') hit("C50601", t->n, rel(fabs(i), HAS(t->i) ? t->i : 0) - EPS);
        if (t->kind == 'r') { hit("C50701", t->n, rel(fabs(i * v), HAS(t->p) ? t->p : 0.05) - EPS); hit("C50601", t->n, rel(fabs(i), 1e5)); }
        if (t->kind == 'p') { double j2 = K[lt[k][1]].i, m = fabs(i) > fabs(j2) ? fabs(i) : fabs(j2); char x[40]; strcpy(x, t->n); strcat(x, ".wiper");
            hit("C50601", x, rel(m, 1e5)); if (m < 1e5) hit("C50701", t->n, rel(fabs(i * (V[t->a] - V[t->w])) + fabs(j2 * (V[t->w] - V[t->b])), HAS(t->p) ? t->p : 0.05) - EPS); }
    }
    for (k = 1; k <= ns; k++) {
        Sup *s = &S[k]; double a = s->ns ? V[s->src[0]] : 0;
        for (j = 1; j < s->ns; j++) if (V[s->src[j]] > a) a = V[s->src[j]];
        if (loosed[k]) continue;
        if (!on[k]) { if (!huge) hit("C50401", s->n, rel(back[k] - load[k], HAS(s->leak) ? s->leak : quiet) - EPS); continue; }
        if (huge) continue;
        hit("C50601", s->n, HAS(s->i) ? rel(load[k], s->i) - EPS : 1);
        if (s->kind == 'p' || (s->kind != 'v' && V[k] >= high[k] - 1e-9)) hit("C50401", s->n, rel(-load[k], HAS(s->sink) ? s->sink : quiet) - EPS);
        for (j = 0; j < s->ns; j++) if (s->kind == 'd') hit("C50501", s->n, HAS(s->vr) ? rel(V[k] - V[s->src[j]], s->vr) - EPS : 1);
        if (HAS(s->v.lo) && s->ns) {
            double most = s->kind == 'l' ? (HAS(s->drop) ? a - s->drop : -1) : s->kind == 'k' ? (HAS(s->duty) ? a * s->duty : -1) : 1e9;
            hit("C53116", s->n, HAS(s->in.lo) ? fmax(rel(a, s->in.hi), rel(s->in.lo, a)) - EPS : 1);
            hit("C53116", s->n, rel(V[k], most) - EPS);
            if (s->kind == 'b') hit("C53116", s->n, rel(a, V[k]) - EPS);
            if (s->kind == 'l') hit("C50701", s->n, rel((a - V[k]) * (load[k] > 0 ? load[k] : 0) + a * (HAS(s->q) ? s->q : 1) * rest[k], HAS(s->p) ? s->p : 0.05) - EPS);
        }
    }
    for (k = 0; k < nr; k++) { double x = R[k].isv ? V[R[k].what] : load[R[k].what]; if (R[k].what > ns || on[R[k].what]) hit("C53732", R[k].n, (R[k].le ? 1 : -1) * rel(x, R[k].x) - EPS); }
}

static void tell(void) {
    for (int k = 1; k < nn; k++) printf("  %s %.6gV", net[k], V[k]);
    printf("\n ");
    for (int k = 0; k < nk; k++) if (!K[k].isd || K[k].seg) printf(" %s>%s %.4gohm %.4gV %.4gA;", net[K[k].a], net[K[k].b], K[k].r, K[k].isd ? K[k].v1 : K[k].e, K[k].i);
    printf("\n");
}

static double any(void) { double r = rnd(); return r < 0.4 ? 0 : r < 0.8 ? 1 : rnd(); }

int main(int argc, char **argv) {
    FILE *f = fopen(argv[1], "r"); char line[1000]; int tries = atoi(argv[2]), k, t, more = 1; long points = 0; static double g[GENES];
    if (argc < 4 || !f) return 2;
    while (more) {
        char *c; int any_line = 0;
        nn = 1; ns = np = nq = nt = nr = ng = nh = nl = 0; strcpy(net[0], "gnd"); memset(drain, 0, sizeof drain); memset(leaves, 0, sizeof leaves); memset(safe, 0, sizeof safe);
        while ((more = fgets(line, sizeof line, f) != 0)) {
            if ((c = strchr(line, '#'))) *c = 0;
            if (strspn(line, " \t\n") == strlen(line)) { if (any_line) break; continue; }
            any_line = 1; parse(line);
        }
        if (!any_line) continue;
        reach();
        rs = 88172645463325252ULL ^ (strtoull(argv[3], 0, 10) * 2654435761ULL);
        for (t = 0; t < tries; t++) {
            if (t < tries / 4 || !nl || rnd() < 0.1) for (k = 0; k < GENES; k++) g[k] = any();
            else {                                               /* from the worst point of one limit that still holds: change a few values */
                int best = (int)(rnd() * nl), n = 1 + (int)(rnd() * 3);
                for (k = 0; k < 6 && L[best].worst > 0; k++) best = (int)(rnd() * nl);
                memcpy(g, L[best].g, sizeof g);
                while (n--) g[(int)(rnd() * GENES * (rnd() < 0.7 ? 0.4 : 1))] = any();
            }
            point(g); points++;
        }
        for (k = 0; k < nt; k++) for (t = 0; t < nq; t++) if (moved[k] && seen[k][t][0] > 60 && seen[k][t][1] > 60 && reads[k][t][0] == reads[k][t][1] && reads[k][t][0] < 3) {
            judge = 1; now = g; hit("C50302", net[Q[t].net], 1); }      /* a key that never changed what this input reads */
        for (k = t = 0; k < nl; k++) if (L[k].worst > 0) printf("%s%s", t++ ? " " : "", L[k].id);
        printf("%s\n", t ? "" : "-");
        for (k = 0; k < nl && argc > 4; k++) if (!strcmp(L[k].id, argv[4])) { static double h[GENES]; memcpy(h, L[k].g, sizeof h); printf("  %s by %g\n", L[k].id, L[k].worst); point(h); tell(); }
    }
    fprintf(stderr, "%ld points\n", points);
    return 0;
}
