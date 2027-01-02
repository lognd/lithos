/* The second program for chapter 17: it walks through a run tick by tick and looks at the nets, as somebody at the bench would.
   It knows no list of changes in advance, computes no overlap of intervals and no fraction of a window in one go.
   usage: expect_ticks < file      the format of expect.py; prints one line of results for each run
   One unit of the file is cut into so many ticks that half a bit and a fifth of a bounce are whole numbers of ticks. */
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { L = 64, W = 400, C = 128, B = 256 };
static char line[L][4096], *word[L][W];
static int words[L], lines;

typedef struct { char name[32]; int changes; long at[C]; double value[C]; int is_switch; long bounce; } Track;
typedef struct { char name[32]; int n; long at[C]; } Event;
static Track track[16];
static Event event[16];
static int tracks, events;
static long scale, length;

static long gcd(long a, long b) { return b ? gcd(b, a % b) : a; }

/* a fraction such as 78125/9 */
static void fraction(const char *s, long *p, long *q) {
    char *slash = strchr(s, '/');
    *p = atol(s);
    *q = slash ? atol(slash + 1) : 1;
}

/* what a contact shows at a tick: the last change says the new state, the time since then whether it still bounces */
static double shown(const Track *t, long tick) {
    int k = 0;
    while (k + 1 < t->changes && t->at[k + 1] <= tick) k++;
    if (!t->is_switch || k == 0) return t->value[k];
    long since = tick - t->at[k];
    return 5 * since >= t->bounce && 5 * since < 4 * t->bounce ? t->value[k - 1] : t->value[k];
}

static Track *find(const char *name, size_t n) {
    for (int i = 0; i < tracks; i++)
        if (strlen(track[i].name) == n && !strncmp(track[i].name, name, n)) return &track[i];
    fprintf(stderr, "no net %s\n", name);
    exit(2);
}

/* does the probe fire at this tick? somebody compares with what was there one tick ago */
static int fires(const char *probe, long tick) {
    for (int i = 0; i < events; i++)
        if (!strcmp(event[i].name, probe)) {
            int n = 0;
            for (int k = 0; k < event[i].n; k++) n += event[i].at[k] == tick;
            return n;
        }
    const char *dot = strrchr(probe, '.');
    const Track *t = find(probe, dot - probe);
    if (tick == 0) return 0;
    double now = shown(t, tick), before = shown(t, tick - 1);
    if (!strcmp(dot, ".rose")) return now == 1 && before == 0;
    if (!strcmp(dot, ".fell")) return now == 0 && before == 1;
    return now != before;
}

typedef struct { long from, to, count, high; int bad, bytes, byte[B]; } Window;
static Window window[1024];
static int windows;

static void open_window(long from, long to) {
    if (from < to && to <= length) {
        memset(&window[windows], 0, sizeof(Window));
        window[windows].from = from;
        window[windows++].to = to;
    }
}

static double low_end, high_end;
static void band(const char *s) {
    const char *dots = strstr(s, "..");
    long p, q;
    low_end = -1e300, high_end = 1e300;
    if (dots != s) { fraction(s, &p, &q); low_end = strchr(s, '/') && strchr(s, '/') < dots ? (double)p / q : atof(s); }
    if (dots[2]) { fraction(dots + 2, &p, &q); high_end = strchr(dots + 2, '/') ? (double)p / q : atof(dots + 2); }
}

/* the terminal: idle, in the start bit, in a data bit, in the stop bit; it looks at the net when its clock says so */
static void terminal(const Track *net, long bit) {
    int state = -1, byte = 0;                         /* -1 idle, 0 start bit, 1..8 data, 9 stop */
    long next = 0, begin = 0;
    double before = net->value[0];
    for (long tick = 0; tick < length; tick++) {
        double now = shown(net, tick);
        if (state >= 0 && tick == next) {
            if (state == 0) { if (now != 0) state = -1; else { state = 1; byte = 0; next += bit; } }
            else if (state <= 8) { byte |= (now == 1) << (state - 1); state++; next += bit; }
            else {
                for (int w = 0; w < windows; w++)
                    if (window[w].from <= begin && begin < window[w].to) window[w].byte[window[w].bytes++] = now == 1 ? byte : -1;
                state = -1;
            }
        }
        if (state == -1 && tick > 0 && before == 1 && now == 0) { state = 0; begin = tick; next = tick + bit / 2; }
        before = now;
    }
}

static const char *judge(int e) {
    char **w = word[e];
    int n = words[e], text = !strcmp(w[2], "text"), at = text ? 6 : 5;
    windows = 0;
    if (n == at) open_window(0, length);
    else if (!strcmp(w[at], "after")) open_window(atol(w[at + 1]) * scale, length);
    else if (!strcmp(w[at], "during")) open_window(atol(w[at + 1]) * scale, atol(strstr(w[at + 1], "..") + 2) * scale);
    else if (n == at + 2) open_window(0, atol(w[at + 1]) * scale);
    else
        for (long tick = 0; tick < length; tick++)
            for (int k = fires(w[at + 3], tick); k > 0; k--) open_window(tick, tick + atol(w[at + 1]) * scale);
    if (!windows) return "open";
    if (text) {
        long p, q;
        int want[B], wants = 0;
        fraction(w[4], &p, &q);
        terminal(find(w[3], strlen(w[3])), p * scale / q);
        for (char *s = strtok(w[5], ","); s; s = strtok(NULL, ",")) if (*s != '-') want[wants++] = atoi(s);
        for (int i = 0; i < windows; i++) {
            int same = window[i].bytes == wants;
            for (int k = 0; same && k < wants; k++) same = window[i].byte[k] == want[k];
            if (!same) return "failed";
        }
        return "passed";
    }
    band(w[4]);
    const Track *t = !strcmp(w[2], "count") ? NULL : find(w[3], strlen(w[3]));
    for (long tick = 0; tick < length; tick++) {
        int fired = t ? 0 : fires(w[3], tick);
        double now = t ? shown(t, tick) : 0;
        for (int i = 0; i < windows; i++)
            if (window[i].from <= tick && tick < window[i].to) {
                window[i].count += fired;
                window[i].high += now == 1;
                window[i].bad |= now < low_end || now > high_end;
            }
    }
    for (int i = 0; i < windows; i++) {
        double part = (double)window[i].high / (double)(window[i].to - window[i].from);
        int good = !t ? window[i].count >= low_end && window[i].count <= high_end
                 : !strcmp(w[2], "high") ? part >= low_end - 1e-12 && part <= high_end + 1e-12 : !window[i].bad;
        if (!good) return "failed";
    }
    return "passed";
}

static void run(void) {
    tracks = events = 0;
    scale = 1;
    for (int i = 0; i < lines; i++) {                  /* how fine the ticks have to be */
        long q = 1, p;
        if (!strcmp(word[i][0], "switch")) q = 5;
        if (!strcmp(word[i][0], "expect") && !strcmp(word[i][2], "text")) { fraction(word[i][4], &p, &q); q *= 2; }
        scale = scale / gcd(scale, q) * q;
    }
    for (int i = 0; i < lines; i++) {
        char **w = word[i];
        if (!strcmp(w[0], "run")) length = atol(w[1]) * scale;
        else if (!strcmp(w[0], "event")) {
            Event *v = &event[events++];
            strcpy(v->name, w[1]);
            v->n = 0;
            for (int k = 2; k < words[i]; k++) v->at[v->n++] = atol(w[k]) * scale;
        } else if (strcmp(w[0], "expect")) {
            Track *t = &track[tracks++];
            int k = 2;
            strcpy(t->name, w[1]);
            t->is_switch = !strcmp(w[0], "switch");
            t->bounce = t->is_switch ? atol(w[k++]) * scale : 0;
            t->changes = 1;
            t->at[0] = 0;
            t->value[0] = atof(w[k++]);
            for (; k < words[i]; k++) {
                double v = atof(strchr(w[k], ':') + 1);
                if (v == t->value[t->changes - 1]) continue;
                t->at[t->changes] = atol(w[k]) * scale;
                t->value[t->changes++] = v;
            }
        }
    }
    int first = 1;
    for (int i = 0; i < lines; i++)
        if (!strcmp(word[i][0], "expect")) {
            char name[64];
            strcpy(name, word[i][1]);
            printf("%s%s:%s", first ? "" : " ", name, judge(i));
            first = 0;
        }
    putchar('\n');
}

int main(void) {
    char buffer[4096];
    int more = 1;
    while (more) {
        more = fgets(buffer, sizeof buffer, stdin) != NULL;
        if (more) {
            char *hash = strchr(buffer, '#');
            if (hash) *hash = 0;
            char *s = buffer;
            while (isspace((unsigned char)*s)) s++;
            if (*s && *s != '=') {
                strcpy(line[lines], s);
                words[lines] = 0;
                for (char *p = strtok(line[lines], " \t\r\n"); p; p = strtok(NULL, " \t\r\n")) word[lines][words[lines]++] = p;
                lines++;
                continue;
            }
            if (*s == '=' || hash) continue;
        }
        if (lines) run();
        lines = 0;
    }
    return 0;
}
