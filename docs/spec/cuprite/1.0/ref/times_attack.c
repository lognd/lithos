/* The opponent of times.py. It knows no rule: it builds each circuit with values inside the ranges, lets it run in time, and looks
   whether the answer holds. usage: times_attack <file> <tries for each line> <seed>
   The file has lines `question => answer`. For each line it prints `ok`, or `BROKEN <what>` with the values, or for an answer that
   refuses `shown` if some values really go wrong and `unshown` if none was found. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned long long rs;
static double rnd(void) { rs ^= rs << 13; rs ^= rs >> 7; rs ^= rs << 17; return (double)(rs >> 11) / 9007199254740992.0; }
static double any(void) { double r = rnd(); return r < 0.35 ? 0 : r < 0.7 ? 1 : rnd(); }

static double num(const char *t) {
    char *e; double x = strtod(t, &e);
    if (!strncmp(e, "V/us", 4)) return x * 1e6;
    switch (*e) { case 'p': return x * 1e-12; case 'n': return x * 1e-9; case 'u': return x * 1e-6; case 'm': return x * 1e-3;
                  case 'k': return x * 1e3; case 'M': return x * 1e6; case '%': return x * 1e-2; }
    return x;
}
typedef struct { double lo, hi; int is; } Rng;
static char *line, copy[2000];
static Rng key(const char *name) {                           /* the value behind `name:` */
    char at[40]; Rng r = { 0, 0, 0 }; char *p; snprintf(at, sizeof at, " %s:", name);
    if (!(p = strstr(line, at))) return r;
    p += strlen(at); r.lo = num(p); r.is = 1;
    char *d = strstr(p, "..="), *end = strchr(p, ' '); r.hi = d && (!end || d < end) ? num(d + 3) : r.lo; return r;
}
static double in(Rng r) { return r.lo + any() * (r.hi - r.lo); }

/* a source behind r, a capacitor c at the pin, and at each sample s of c_sh behind a: how far off c_sh is at the end of a sample, at worst */
static double sampled(double r, double c, double a, double s, double ts, double every) {
    double worst = 0, pin = 0, first = rnd() < 0.5 ? 1 : -1;  /* all as distance from the voltage of the source; what c_sh brings along: up to a whole reference */
    if (r < 1e-3) r = 1e-3;
    if (a < 1e-3) a = 1e-3;
    for (int k = 0; k < 4000; k++) {
        double cap = first, was = worst;
        if (c < 1e-18) {                                     /* nothing at the pin: one capacitor behind both */
            cap *= exp(-ts / ((r + a) * s)); pin = 0;
        } else {                                             /* two capacitors: the two ways in which they settle */
            double A = -1 / (r * c) - 1 / (a * c), B = 1 / (a * c), C = 1 / (a * s), D = -1 / (a * s);
            double m = (A + D) / 2, q = sqrt((A - D) * (A - D) / 4 + B * C), l1 = m + q, l2 = m - q;
            if (l1 > 0) l1 = -1 / ((r + a) * (c + s));
            double e1 = exp(l1 * ts), e2 = exp(l2 * ts), p = pin, v = cap;
            pin = ((A - l2) * e1 - (A - l1) * e2) / (l1 - l2) * p + B * (e1 - e2) / (l1 - l2) * v;
            cap = C * (e1 - e2) / (l1 - l2) * p + ((D - l2) * e1 - (D - l1) * e2) / (l1 - l2) * v;
            pin *= exp(-(every - ts > 0 ? every - ts : 0) / (r * c));
        }
        if (fabs(cap) > worst) worst = fabs(cap);
        if (k > 3 && worst - was < 1e-12) break;
    }
    return worst;
}
static double rises(double v, double r, double c, double i) { /* from 30 to 70 percent, in small steps */
    double x = 0, t = 0, t3 = -1, dt = r * c / 4000;
    for (int k = 0; k < 200000; k++) {
        double d1 = ((v - x) / r - i) / c, d2 = ((v - x - d1 * dt) / r - i) / c, y = x + (d1 + d2) / 2 * dt;
        if (t3 < 0 && y >= 0.3 * v) t3 = t + dt * (0.3 * v - x) / (y - x);
        if (y >= 0.7 * v) return t + dt * (0.7 * v - x) / (y - x) - t3;
        x = y; t += dt;
    }
    return 1e9;
}
static double settles(double step, double slew, double tau, double count) {
    double x = 0, t = 0;
    while (step - x > count) {
        double rate = (step - x) / tau, dt = tau / 400;
        if (rate > slew) { dt = (step - x - slew * tau) / slew; if (dt < tau / 400) dt = tau / 400; rate = slew; x += rate * dt; }      /* as fast as it can */
        else x = step - (step - x) * exp(-dt / tau);
        t += dt;
    }
    return t;
}

int main(int argc, char **argv) {
    static char text[2000]; FILE *f = argc == 4 ? fopen(argv[1], "r") : 0; long points = 0; int tries;
    if (!f) return 2;
    tries = atoi(argv[2]);
    while (fgets(text, sizeof text, f)) {
        char *want = strstr(text, " => "), kind[20], what[200] = ""; int bad = 0, refused = 0; line = text;
        if (!want) continue;
        *want = 0; want += 4; want[strcspn(want, "\n")] = 0; sscanf(text, "%19s", kind);
        rs = 88172645463325252ULL ^ (strtoull(argv[3], 0, 10) * 2654435761ULL + strlen(text) * 97 + (unsigned char)text[strlen(text) / 2] * 31);
        for (int k = 0; k < 20; k++) rnd();
        double w1 = 0, w2 = 0, w3 = 0; char *p;
        if (!strcmp(kind, "converter")) {
            int bits = (int)key("bits").lo; refused = !strncmp(want, "weak", 4); double e = refused ? 1.25 : num(want + 5);
            Rng S = key("csh"), A = key("rain"), R = key("rsrc"), C = key("c"), T = key("sample"), E = key("every");
            for (int k = 0; k < tries && !bad; k++, points++) {
                double s = S.hi * (rnd() < 0.6 ? 1 : 0.05 + 0.95 * rnd()), a = A.hi * any(), r = R.hi * any(), c = in(C), ts = T.lo, ev = E.lo > ts ? E.lo : ts;
                double off = sampled(r, c, a, s, ts, ev) * ldexp(1, bits);
                if (off > e * (1 + 1e-9)) { bad = 1; snprintf(what, sizeof what, "%.3g counts: s %.3g a %.3g r %.3g c %.3g ts %.3g every %.3g", off, s, a, r, c, ts, ev); }
            }
        } else if (!strcmp(kind, "bus")) {
            Rng V = key("v"), R = key("r"), C = key("c"), I = key("leak"); refused = !strcmp(want, "never"); w1 = refused ? 1e8 : num(want);
            for (int k = 0; k < tries / 20 + 2 && !bad; k++, points++) {
                double v = k ? in(V) : V.lo, r = k ? in(R) : R.hi, c = k ? in(C) : C.hi, i = k ? I.hi * any() : I.hi, t = rises(v, r, c, i);
                if (t > w1 * (1 + 1e-6)) { bad = 1; snprintf(what, sizeof what, "%.6g s: v %.4g r %.4g c %.3g i %.3g", t, v, r, c, i); }
            }
        } else if (!strcmp(kind, "chain")) {
            Rng V = key("vref"), S = key("step"), R = key("r"), G = key("gain"), W = key("slew"), T = key("t1"), M = key("margin");
            w1 = num(want + 6); w2 = num(strstr(want, "range") + 6);
            for (int k = 0; k < tries / 20 + 2 && !bad; k++, points++) {
                double late = 1 + M.hi * (k ? any() : 1), step = S.hi * (k ? 0.2 + 0.8 * any() : 1), count = V.lo / ldexp(1, (int)key("bits").lo);
                double t = settles(step, (k ? in(W) : W.lo) / late, (k ? in(T) : T.hi) * late / log(100), count);
                if (t > w1 * (1 + 1e-4)) { bad = 1; snprintf(what, sizeof what, "settles in %.6g s", t); }
                if (w2 * in(R) * in(G) > S.lo * (1 + 1e-9)) { bad = 1; snprintf(what, sizeof what, "%.6g A leave the range", w2); }
            }
        } else if (!strcmp(kind, "bridge")) {
            Rng Q = key("qg"), I = key("ioff"), D = key("skew"), M = key("margin"); w1 = num(want); w2 = strstr(want, "fall") ? num(strstr(want, "fall") + 5) : 0;
            if (!Q.is || !I.is || !D.is) { bad = 1; refused = !strncmp(want, "missing", 7); snprintf(what, sizeof what, "without this number the gate can take any time"); }
            for (int k = 0; k < tries && !bad; k++, points++) {  /* one gate is emptied, the other is filled: when is the first one empty, when does the second begin */
                double gap = M.is ? M.hi : 20e-9, d = 1e-7 * rnd(), skew = D.hi * any(), empty = d + skew + Q.hi * any() / (I.lo * (1 + (rnd() < 0.5) * rnd())), begins = w1 + d;
                if (empty > d + w2 + 1e-15) { bad = 1; snprintf(what, sizeof what, "outputs that come back after this time find a gate that is still on for %.3g s", empty - d - w2); }
                if (empty + gap > begins + 1e-15) { bad = 1; snprintf(what, sizeof what, "both on for %.3g s", empty + gap - begins); }
            }
        } else if (!strcmp(kind, "window")) {
            Rng Fr = key("f"), M = key("max"), D = key("dead"), V = key("valid"), E = key("end"); refused = strncmp(want, "fits", 4) != 0;
            for (int k = 0; k < tries && !bad; k++, points++) {  /* one period, the low side on around its middle; the high side goes off, and a dead time later the low side comes on */
                double T = 1 / (k ? in(Fr) : Fr.hi), duty = k ? M.hi * any() : M.hi, dead = D.hi, off = duty * T / 2, on = T - off, low = off + dead, sample = T / 2;
                if (sample - low < V.hi - 1e-15 || on - sample < E.hi - 1e-15) { bad = 1; snprintf(what, sizeof what, "%.4g s before, %.4g s behind", sample - low, on - sample); }
            }
        } else if (!strcmp(kind, "ripple")) {
            Rng V = key("v"), Fr = key("f"), L = key("l"); w1 = num(want);
            for (int k = 0; k < tries / 20 + 2 && !bad; k++, points++) {
                double v = V.hi * (k ? any() : 1), T = 1 / (k ? in(Fr) : Fr.lo), l = k ? in(L) : L.lo, d = k ? rnd() : 0.5, i = 0, lo = 0, hi = 0, sum = 0; int n = 2000;
                for (int j = 0; j < n; j++) { double u = (j < d * n ? v : 0) - d * v; i += u / l * T / n; if (i < lo) lo = i; if (i > hi) hi = i; sum += i; }
                double far = fmax(hi - sum / n, sum / n - lo);
                if (far > w1 * 1.002) { bad = 1; snprintf(what, sizeof what, "%.5g A", far); }
            }
        } else if (!strcmp(kind, "ntc")) {
            int low = strstr(text, "side:low") != 0, bits = (int)key("bits").lo, n = 0; double count = key("count").lo, off = key("off").hi, t[40], lo[40], hi[40]; Rng R = key("r"); refused = !strcmp(want, "none");
            if (!refused) sscanf(want, "%lfdegC %lfdegC", &w1, &w2);
            strcpy(copy, strstr(text, " rows:") + 6);
            for (p = strtok(copy, ","); p; p = strtok(0, ",")) { t[n] = num(p); char *q = strchr(p, '/') + 1, *d = strstr(q, "..="); lo[n] = num(q); hi[n] = d ? num(d + 3) : lo[n]; n++; }
            for (int k = 0; k < tries && !bad; k++, points++) {  /* some thermistor of this table, and every temperature at which it gives this count */
                double r[40], fix = in(R), step = rnd() < 0.5 ? 0.5 : 0, error = (2 * any() - 1) * off, bend = 0.3 + 3 * rnd(); int ok = 1;
                for (int j = 0; j < n; j++) { r[j] = lo[j] + any() * (hi[j] - lo[j]); if (j && r[j] >= r[j - 1]) ok = 0; }
                if (!ok) continue;
                for (int j = 0; j < 400; j++) {
                    double T = t[0] - 20 + (t[n - 1] - t[0] + 40) * (j + rnd()) / 400, x; int m = 0;
                    if (T < t[0]) x = r[0] * exp((t[0] - T) * 0.05); else if (T > t[n - 1]) x = r[n - 1] * exp((t[n - 1] - T) * 0.05);
                    else { while (m < n - 2 && T > t[m + 1]) m++; x = r[m + 1] + (r[m] - r[m + 1]) * pow((t[m + 1] - T) / (t[m + 1] - t[m]), bend); }
                    double share = low ? x / (x + fix) : fix / (x + fix);
                    if (fmin(fmax(floor(share * ldexp(1, bits) + step + error), 0), ldexp(1, bits) - 1) != count) continue;      /* a converter that is wrong by its error, with one of the two habits of sheets */
                    if (refused ? T < t[0] || T > t[n - 1] : T < w1 - 1e-6 || T > w2 + 1e-6) { bad = 1; snprintf(what, sizeof what, "it can be %.4g degC", T); }
                }
            }
        } else if (!strcmp(kind, "divider") || !strcmp(kind, "amplifier")) {
            int div = kind[0] == 'd'; char *o = strstr(want, "offset"); sscanf(want, "scale %lf %lf", &w1, &w2); w3 = num(o + 7);
            Rng O = key("off"), V = key("vref"); double steps = ldexp(1, (int)key("bits").lo);
            for (int k = 0; k < tries && !bad; k++, points++) {
                double vref = in(V), wrong = O.hi * vref / steps * (2 * any() - 1), true_, seen, zero = div ? 0 : 0.5;
                if (div) {
                    double rt = in(key("top")), rb = in(key("bottom")), i = key("leak").hi * (2 * any() - 1), pin = vref * rnd();
                    true_ = pin + rt * (pin / rb + i); seen = (pin + wrong) / vref;
                } else {
                    double r = in(key("r")), g = in(key("gain")), vo = key("voff").hi * (2 * any() - 1); true_ = (rnd() - 0.5) * vref / (r * g);
                    seen = zero + (true_ * r + vo) * g / vref + wrong / vref;
                }
                double x = (seen - zero) * vref, a = x * w1, b = x * w2;
                if (true_ < fmin(a, b) - w3 * (1 + 1e-6) - 1e-12 || true_ > fmax(a, b) + w3 * (1 + 1e-6) + 1e-12) { bad = 1; snprintf(what, sizeof what, "%.6g, said were %.6g to %.6g", true_, fmin(a, b) - w3, fmax(a, b) + w3); }
            }
        }
        printf("%s%s\n", refused ? bad ? "shown " : "unshown" : bad ? "BROKEN " : "ok", bad ? what : "");
    }
    fprintf(stderr, "%ld points\n", points);
    return 0;
}
