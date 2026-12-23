/* Bakes the moving pictures behind the desktop client's battle effects:
   small gas and dust simulations, seen from the game's own camera pitch,
   packed as grids of frames.

     cc -O3 -march=native -ffast-math -fopenmp tools/fxbooks.c -lm -o fxbooks
     ./fxbooks <book> <seed> <cell px> <out.rgba>

   Every texel holds what the shader needs to light the cloud itself:
     r  light from the right less light from the left (0.5 = even)
     g  light from above less light from below, in the picture
     b  heat (blast, fire) or how much light gets in at all (smoke, earth)
     a  opacity
   tools/fxpack.py joins the books into the texture the game ships. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef float f32;
#define PITCH 0.98f /* the game camera's, radians */

static uint32_t rs = 1;
static f32 rnd(f32 a, f32 b) {
  rs ^= rs << 13; rs ^= rs >> 17; rs ^= rs << 5;
  return a + (b - a) * (rs >> 8) / 16777216.0f;
}
static f32 cl(f32 x, f32 a, f32 b) { return x < a ? a : x > b ? b : x; }
static f32 sst(f32 a, f32 b, f32 x) { x = cl((x - a) / (b - a), 0, 1); return x * x * (3 - 2 * x); }
static f32 mixf(f32 a, f32 b, f32 t) { return a + (b - a) * t; }

/* ---------- noise ---------- */
static uint32_t hsh(int x, int y, int z, int s) {
  uint32_t h = (uint32_t)x * 374761393u + (uint32_t)y * 668265263u + (uint32_t)z * 2147483647u + (uint32_t)s * 1274126177u;
  h = (h ^ (h >> 13)) * 1274126177u;
  return h ^ (h >> 16);
}
static f32 vn(f32 x, f32 y, f32 z, int s) {
  int ix = floorf(x), iy = floorf(y), iz = floorf(z);
  f32 fx = x - ix, fy = y - iy, fz = z - iz;
  fx = fx * fx * (3 - 2 * fx); fy = fy * fy * (3 - 2 * fy); fz = fz * fz * (3 - 2 * fz);
#define H(a, b, c) ((hsh(ix + a, iy + b, iz + c, s) & 0xffffff) / 16777216.0f)
  f32 r = mixf(mixf(mixf(H(0, 0, 0), H(1, 0, 0), fx), mixf(H(0, 1, 0), H(1, 1, 0), fx), fy),
               mixf(mixf(H(0, 0, 1), H(1, 0, 1), fx), mixf(H(0, 1, 1), H(1, 1, 1), fx), fy), fz);
#undef H
  return r * 2 - 1;
}
static f32 fbm(f32 x, f32 y, f32 z, int s, int oct) {
  f32 a = 0.5f, r = 0;
  for (int o = 0; o < oct; o++) { r += vn(x, y, z, s + o * 7) * a; x *= 2.03f; y *= 2.03f; z *= 2.03f; a *= 0.5f; }
  return r;
}

/* ---------- the gas ---------- */
typedef struct {
  int nx, ny, nz, n;
  f32 h;                 /* cell size; the floor is y = 0, x and z are centred */
  f32 *u, *v, *w;        /* velocities on cell faces */
  f32 *T, *S, *F;        /* heat, smoke, fuel */
  f32 *p, *d, *a, *b, *c, *e;
} Sim;
#define I(i, j, k) ((size_t)(k) * s->ny * s->nx + (size_t)(j) * s->nx + (i))
#define FOR(i, j, k) _Pragma("omp parallel for schedule(static)") for (int k = 0; k < s->nz; k++) for (int j = 0; j < s->ny; j++) for (int i = 0; i < s->nx; i++)

static f32 *vol(size_t n) { return calloc(n, sizeof(f32)); }
static void sim_new(Sim *s, int nx, int ny, int nz, f32 wide) {
  s->nx = nx; s->ny = ny; s->nz = nz; s->n = nx * ny * nz; s->h = wide / nx;
  f32 **all[] = {&s->u, &s->v, &s->w, &s->T, &s->S, &s->F, &s->p, &s->d, &s->a, &s->b, &s->c, &s->e};
  for (int i = 0; i < 12; i++) *all[i] = vol(s->n);
}
static void sim_free(Sim *s) {
  f32 *all[] = {s->u, s->v, s->w, s->T, s->S, s->F, s->p, s->d, s->a, s->b, s->c, s->e};
  for (int i = 0; i < 12; i++) free(all[i]);
}
/* Trilinear, in cell units, held at the edges. */
static inline f32 smp(const Sim *s, const f32 *q, f32 x, f32 y, f32 z) {
  x = cl(x, 0, s->nx - 1.001f); y = cl(y, 0, s->ny - 1.001f); z = cl(z, 0, s->nz - 1.001f);
  int i = x, j = y, k = z;
  f32 fx = x - i, fy = y - j, fz = z - k;
  const f32 *o = q + I(i, j, k);
  size_t dy = s->nx, dz = (size_t)s->nx * s->ny;
  f32 a = mixf(mixf(o[0], o[1], fx), mixf(o[dy], o[dy + 1], fx), fy);
  f32 b = mixf(mixf(o[dz], o[dz + 1], fx), mixf(o[dz + dy], o[dz + dy + 1], fx), fy);
  return mixf(a, b, fz);
}
static inline void vel(const Sim *s, f32 x, f32 y, f32 z, f32 *vx, f32 *vy, f32 *vz) {
  *vx = smp(s, s->u, x + 0.5f, y, z); *vy = smp(s, s->v, x, y + 0.5f, z); *vz = smp(s, s->w, x, y, z + 0.5f);
}
/* Where the flow brings each point from, and where it takes it. */
static f32 *way[6];
static void ways(const Sim *s, f32 ox, f32 oy, f32 oz, f32 dt) {
  static size_t held;
  if (held < (size_t)s->n) { for (int i = 0; i < 6; i++) { free(way[i]); way[i] = vol(s->n); } held = s->n; }
  f32 g = dt / s->h;
  FOR(i, j, k) {
    f32 x = i + ox, y = j + oy, z = k + oz, a, b, c, p, q, r;
    size_t o = I(i, j, k);
    vel(s, x, y, z, &p, &q, &r);
    vel(s, x - p * g * 0.5f, y - q * g * 0.5f, z - r * g * 0.5f, &a, &b, &c);
    way[0][o] = i - a * g; way[1][o] = j - b * g; way[2][o] = k - c * g;
    vel(s, x + p * g * 0.5f, y + q * g * 0.5f, z + r * g * 0.5f, &a, &b, &c);
    way[3][o] = i + a * g; way[4][o] = j + b * g; way[5][o] = k + c * g;
  }
}
/* Carry `q` along those ways, sharply (MacCormack, limited to what was there). */
static void carry(const Sim *s, const f32 *q, f32 *out, f32 *t1) {
  FOR(i, j, k) { size_t o = I(i, j, k); t1[o] = smp(s, q, way[0][o], way[1][o], way[2][o]); }
  FOR(i, j, k) {
    size_t at = I(i, j, k);
    if (t1[at] == 0 && q[at] == 0) { out[at] = 0; continue; }
    f32 back = smp(s, t1, way[3][at], way[4][at], way[5][at]);
    f32 x = cl(way[0][at], 0, s->nx - 1.001f), y = cl(way[1][at], 0, s->ny - 1.001f), z = cl(way[2][at], 0, s->nz - 1.001f);
    const f32 *o = q + I((int)x, (int)y, (int)z);
    size_t dy = s->nx, dz = (size_t)s->nx * s->ny;
    f32 lo = 1e9f, hi = -1e9f;
    for (int m = 0; m < 8; m++) {
      f32 e = o[(m & 1) + (m & 2 ? dy : 0) + (m & 4 ? dz : 0)];
      lo = fminf(lo, e); hi = fmaxf(hi, e);
    }
    out[at] = cl(t1[at] + 0.5f * (q[at] - back), lo, hi);
  }
}
/* A tile of eddies to stir with. */
#define EN 48
static f32 *eddy[3];
static void eddies(int seed) {
  f32 *n[3];
  for (int c = 0; c < 3; c++) {
    if (!eddy[c]) eddy[c] = vol(EN * EN * EN);
    n[c] = vol(EN * EN * EN);
    for (int o = 0; o < 2; o++) {
      int per = o ? 12 : 6;
      f32 *g = vol(per * per * per);
      for (int i = 0; i < per * per * per; i++) g[i] = (hsh(i, o, c, seed) & 0xffffff) / 8388608.0f - 1;
      for (int k = 0; k < EN; k++) for (int j = 0; j < EN; j++) for (int i = 0; i < EN; i++) {
        f32 q[3] = {i * per / (f32)EN, j * per / (f32)EN, k * per / (f32)EN}, sum = 0;
        for (int m = 0; m < 8; m++) {
          f32 w = 1; int at[3];
          for (int e = 0; e < 3; e++) {
            int b = q[e]; f32 f = q[e] - b; f = f * f * (3 - 2 * f);
            int hi = m >> e & 1;
            at[e] = (b + hi) % per; w *= hi ? f : 1 - f;
          }
          sum += w * g[(at[2] * per + at[1]) * per + at[0]];
        }
        n[c][(k * EN + j) * EN + i] += sum * (o ? 0.5f : 1);
      }
      free(g);
    }
  }
#define E(c, x, y, z) n[c][(((z) + EN) % EN * EN + ((y) + EN) % EN) * EN + ((x) + EN) % EN]
  for (int k = 0; k < EN; k++) for (int j = 0; j < EN; j++) for (int i = 0; i < EN; i++) {
    int o = (k * EN + j) * EN + i;
    eddy[0][o] = 4 * (E(2, i, j + 1, k) - E(2, i, j - 1, k) - E(1, i, j, k + 1) + E(1, i, j, k - 1)) * 0.5f;
    eddy[1][o] = 4 * (E(0, i, j, k + 1) - E(0, i, j, k - 1) - E(2, i + 1, j, k) + E(2, i - 1, j, k)) * 0.5f;
    eddy[2][o] = 4 * (E(1, i + 1, j, k) - E(1, i - 1, j, k) - E(0, i, j + 1, k) + E(0, i, j - 1, k)) * 0.5f;
  }
  for (int c = 0; c < 3; c++) free(n[c]);
}
static inline f32 tile(const f32 *q, f32 x, f32 y, f32 z) {
  int i = floorf(x), j = floorf(y), k = floorf(z);
  f32 fx = x - i, fy = y - j, fz = z - k, r = 0;
  i = (i % EN + EN) % EN; j = (j % EN + EN) % EN; k = (k % EN + EN) % EN;
  int i1 = (i + 1) % EN, j1 = (j + 1) % EN, k1 = (k + 1) % EN;
#define Q(a, b, c) q[((c) * EN + (b)) * EN + (a)]
  r = mixf(mixf(mixf(Q(i, j, k), Q(i1, j, k), fx), mixf(Q(i, j1, k), Q(i1, j1, k), fx), fy),
           mixf(mixf(Q(i, j, k1), Q(i1, j, k1), fx), mixf(Q(i, j1, k1), Q(i1, j1, k1), fx), fy), fz);
  return r;
}
/* Curl of the flow, put back where the grid smears it out. */
static void swirl(Sim *s, f32 eps, f32 dt) {
  f32 *cx = s->a, *cy = s->b, *cz = s->c, *m = s->e;
#pragma omp parallel for
  for (int k = 1; k < s->nz - 1; k++) for (int j = 1; j < s->ny - 1; j++) for (int i = 1; i < s->nx - 1; i++) {
    size_t o = I(i, j, k), dy = s->nx, dz = (size_t)s->nx * s->ny;
    f32 g = 0.5f / s->h;
    cx[o] = (s->w[o + dy] - s->w[o - dy] - s->v[o + dz] + s->v[o - dz]) * g;
    cy[o] = (s->u[o + dz] - s->u[o - dz] - s->w[o + 1] + s->w[o - 1]) * g;
    cz[o] = (s->v[o + 1] - s->v[o - 1] - s->u[o + dy] + s->u[o - dy]) * g;
    m[o] = sqrtf(cx[o] * cx[o] + cy[o] * cy[o] + cz[o] * cz[o]);
  }
#pragma omp parallel for
  for (int k = 2; k < s->nz - 2; k++) for (int j = 2; j < s->ny - 2; j++) for (int i = 2; i < s->nx - 2; i++) {
    size_t o = I(i, j, k), dy = s->nx, dz = (size_t)s->nx * s->ny;
    f32 x = m[o + 1] - m[o - 1], y = m[o + dy] - m[o - dy], z = m[o + dz] - m[o - dz];
    f32 l = 1.0f / (sqrtf(x * x + y * y + z * z) + 1e-5f), q = eps * s->h * dt * (s->S[o] + s->T[o] > 0.01f);
    x *= l; y *= l; z *= l;
    s->u[o] += q * (y * cz[o] - z * cy[o]);
    s->v[o] += q * (z * cx[o] - x * cz[o]);
    s->w[o] += q * (x * cy[o] - y * cx[o]);
  }
}
/* Make the flow neither pile up nor thin out, but for the swelling in `d`. */
static void settle(Sim *s, int its) {
  size_t dy = s->nx, dz = (size_t)s->nx * s->ny;
  FOR(i, j, k) if (j == 0) s->v[I(i, j, k)] = 0;
  FOR(i, j, k) {
    size_t o = I(i, j, k);
    f32 ur = i + 1 < s->nx ? s->u[o + 1] : s->u[o], vu = j + 1 < s->ny ? s->v[o + dy] : s->v[o], wf = k + 1 < s->nz ? s->w[o + dz] : s->w[o];
    s->e[o] = ((ur - s->u[o]) + (vu - s->v[o]) + (wf - s->w[o])) * s->h - s->d[o] * s->h * s->h;
  }
  for (int it = 0; it < its; it++) for (int c = 0; c < 2; c++) {
#pragma omp parallel for schedule(static)
    for (int k = 0; k < s->nz; k++) for (int j = 0; j < s->ny; j++) for (int i = (j + k + c) & 1; i < s->nx; i += 2) {
      size_t o = I(i, j, k);
      f32 q = 0;
      if (i > 0) q += s->p[o - 1];
      if (i + 1 < s->nx) q += s->p[o + 1];
      if (j > 0) q += s->p[o - dy];
      if (j + 1 < s->ny) q += s->p[o + dy];
      if (k > 0) q += s->p[o - dz];
      if (k + 1 < s->nz) q += s->p[o + dz];
      f32 want = (q - s->e[o]) / (j > 0 ? 6.0f : 5.0f);
      s->p[o] += 1.72f * (want - s->p[o]);
    }
  }
  FOR(i, j, k) {
    size_t o = I(i, j, k);
    f32 g = 1.0f / s->h;
    s->u[o] -= (s->p[o] - (i ? s->p[o - 1] : 0)) * g;
    if (j) s->v[o] -= (s->p[o] - s->p[o - dy]) * g;
    s->w[o] -= (s->p[o] - (k ? s->p[o - dz] : 0)) * g;
  }
}
typedef struct { f32 rise, weigh, cool, cool4, burn, swell, soot, fade, swirl, drag, stir, scale, edge; } Mix;
static void step(Sim *s, const Mix *m, f32 dt, f32 now, int seed) {
  static f32 *hold[3];
  static size_t held;
  if (held < (size_t)s->n) { for (int i = 0; i < 3; i++) { free(hold[i]); hold[i] = vol(s->n); } held = s->n; }
  ways(s, -0.5f, 0, 0, dt); carry(s, s->u, hold[0], s->b);
  ways(s, 0, -0.5f, 0, dt); carry(s, s->v, hold[1], s->b);
  ways(s, 0, 0, -0.5f, dt); carry(s, s->w, hold[2], s->b);
  ways(s, 0, 0, 0, dt);
  f32 **q[3] = {&s->T, &s->S, &s->F};
  for (int i = 0; i < 3; i++) { carry(s, *q[i], s->a, s->b); f32 *t = *q[i]; *q[i] = s->a; s->a = t; }
  memcpy(s->u, hold[0], s->n * 4); memcpy(s->v, hold[1], s->n * 4); memcpy(s->w, hold[2], s->n * 4);
  FOR(i, j, k) {
    size_t o = I(i, j, k);
    f32 T = s->T[o], F = s->F[o];
    f32 burnt = T > 0.15f ? F * (1 - expf(-m->burn * dt)) : 0;
    s->F[o] = F - burnt;
    s->S[o] = (s->S[o] + burnt * m->soot) * expf(-m->fade * dt);
    T += burnt * 1.6f;
    T -= dt * (m->cool * T + m->cool4 * T * T * T * T + m->edge * T * cl(1 - s->S[o] * 1.6f, 0, 1));
    s->T[o] = fmaxf(T, 0);
    s->d[o] = burnt / dt * m->swell;
    f32 lift = (m->rise * s->T[o] - m->weigh * s->S[o]) * dt;
    s->v[o] += lift;
    f32 k1 = expf(-m->drag * dt);
    s->u[o] *= k1; s->v[o] *= k1; s->w[o] *= k1;
  }
  if (m->stir > 0) {
    static int made;
    if (made != seed + 1) { eddies(seed); made = seed + 1; }
    f32 c = m->scale * s->h * EN / 6, tt = now * 1.3f * EN / 6;
    FOR(i, j, k) {
      size_t o = I(i, j, k);
      if (s->S[o] + s->T[o] < 0.02f) continue;
      f32 a = m->stir * dt;
      s->u[o] += a * tile(eddy[0], i * c, j * c - tt, k * c);
      s->v[o] += a * tile(eddy[1], i * c, j * c - tt, k * c);
      s->w[o] += a * tile(eddy[2], i * c, j * c - tt, k * c);
    }
  }
  if (m->swirl > 0) swirl(s, m->swirl, dt);
  settle(s, 36);
}

/* ---------- the picture ---------- */
typedef struct {
  f32 cy;        /* height the picture is centred on */
  f32 wide;      /* metres across (and down, times `tall`) */
  f32 tall;
  f32 thick, dark; /* how opaque, how much the cloud shades itself */
  f32 hot;       /* opacity of glowing gas on its own */
  f32 pitch;
  f32 rough;     /* fine break-up the grid is too coarse for */
  f32 soft;      /* keep the outer edge of the picture empty */
  int heat;
} View;
#define LG 112
/* One frame into `out` at (px, py). */
static void bake(const Sim *s, const View *v, uint8_t *out, int stride, int px, int py, int cw, int ch, int seed) {
  f32 sp = sinf(v->pitch), cp = cosf(v->pitch);
  f32 half = v->wide * 0.5f, up = half * v->tall, deep = v->wide * 0.62f;
  int gw = LG, gh = LG * v->tall, gd = LG;
  size_t n = (size_t)gw * gh * gd;
  static f32 *D, *L[6];
  static size_t cap;
  if (cap < n) { free(D); D = vol(n); for (int i = 0; i < 6; i++) { free(L[i]); L[i] = vol(n); } cap = n; }
  /* view to grid: x right, y up the picture, z towards the camera */
#define GRID(X, Y, Z, gx, gy, gz) \
  f32 gx = (X) / s->h + s->nx * 0.5f - 0.5f, gy = (v->cy + (Y) * cp + (Z) * sp) / s->h - 0.5f, gz = (-(Y) * sp + (Z) * cp) / s->h + s->nz * 0.5f - 0.5f;
#define OUT(gx, gy, gz) (gx < 0 || gy < -0.5f || gz < 0 || gx > s->nx - 1 || gy > s->ny - 1 || gz > s->nz - 1)
#pragma omp parallel for
  for (int k = 0; k < gd; k++) for (int j = 0; j < gh; j++) for (int i = 0; i < gw; i++) {
    f32 X = ((i + 0.5f) / gw * 2 - 1) * half, Y = ((j + 0.5f) / gh * 2 - 1) * up, Z = ((k + 0.5f) / gd * 2 - 1) * deep;
    GRID(X, Y, Z, x, y, z)
    D[((size_t)k * gh + j) * gw + i] = OUT(x, y, z) ? 0 : smp(s, s->S, x, y, z) + v->hot * 0.25f * sst(0.05f, 0.5f, smp(s, s->T, x, y, z));
  }
  size_t st[3] = {1, gw, (size_t)gw * gh};
  int dim[3] = {gw, gh, gd};
  f32 dl[3] = {v->wide / gw, 2 * up / gh, 2 * deep / gd};
#pragma omp parallel for
  for (int ax = 0; ax < 6; ax++) {
    int a = ax / 2, b = (a + 1) % 3, c = (a + 2) % 3;
    for (int q = 0; q < dim[c]; q++) for (int r = 0; r < dim[b]; r++) {
      f32 sum = 0;
      size_t at = q * st[c] + r * st[b];
      /* even: lit from the positive end */
      for (int m = 0; m < dim[a]; m++) {
        size_t o = at + (ax & 1 ? m : dim[a] - 1 - m) * st[a];
        sum += D[o] * dl[a];
        L[ax][o] = expf(-v->dark * (sum - D[o] * dl[a] * 0.5f));
      }
    }
  }
  int steps = 150;
  f32 ds = 2 * deep / steps;
#pragma omp parallel for schedule(dynamic, 8)
  for (int y = 0; y < ch; y++) for (int x = 0; x < cw; x++) {
    f32 X = ((x + 0.5f) / cw * 2 - 1) * half, Y = (1 - (y + 0.5f) / ch * 2) * up;
    f32 t = 1, l[6] = {0}, heat = 0, wsum = 0;
    f32 li = (X / half * 0.5f + 0.5f) * gw - 0.5f, lj = (Y / up * 0.5f + 0.5f) * gh - 0.5f;
    li = cl(li, 0, gw - 1.001f); lj = cl(lj, 0, gh - 1.001f);
    int i0 = li, j0 = lj;
    f32 fi = li - i0, fj = lj - j0;
    for (int m = 0; m < steps && t > 0.004f; m++) {
      f32 Z = deep - (m + 0.5f) * ds;
      GRID(X, Y, Z, gx, gy, gz)
      if (OUT(gx, gy, gz)) continue;
      f32 S = smp(s, s->S, gx, gy, gz), T = smp(s, s->T, gx, gy, gz);
      f32 den = S + v->hot * sst(0.05f, 0.5f, T);
      if (den < 0.002f) continue;
      if (v->rough > 0) {
        f32 q = 26.0f / v->wide * s->h;
        den *= cl(1 + v->rough * fbm(gx * q, gy * q, gz * q, seed, 3) * 2.2f, 0, 3);
      }
      f32 al = 1 - expf(-v->thick * den * ds);
      f32 wt = t * al;
      size_t o = ((size_t)cl(gd - 1 - m * gd / steps, 0, gd - 1) * gh + j0) * gw + i0;
      for (int q = 0; q < 6; q++) {
        const f32 *z = L[q] + o;
        l[q] += wt * mixf(mixf(z[0], z[1], fi), mixf(z[gw], z[gw + 1], fi), fj);
      }
      heat += wt * T;
      wsum += wt;
      t *= 1 - al;
    }
    f32 a = 1 - t, q = 1 / fmaxf(wsum, 1e-5f);
    f32 ex = fabsf(X / half), ey = fabsf(Y / up);
    a *= (1 - sst(1 - v->soft, 0.995f, ex)) * (1 - sst(1 - v->soft, 0.995f, ey));
    f32 lr = (l[0] - l[1]) * q, ud = (l[2] - l[3]) * q, mean = (l[0] + l[1] + l[2] + l[3] + l[4] + l[5]) * q / 6;
    uint8_t *c = out + ((size_t)(py + y) * stride + px + x) * 4;
    c[0] = cl(lr * 0.5f + 0.5f, 0, 1) * 255 + 0.5f;
    c[1] = cl(ud * 0.5f + 0.5f, 0, 1) * 255 + 0.5f;
    c[2] = cl(v->heat ? heat * q : mean, 0, 1) * 255 + 0.5f;
    c[3] = cl(a, 0, 1) * 255 + 0.5f;
    if (c[3] < 2) { c[0] = c[1] = 128; c[2] = v->heat ? 0 : 128; c[3] = 0; }
  }
}

/* ---------- the books ---------- */
static uint8_t *page;
static int W, H;
static void sheet(int w, int h) { W = w; H = h; page = calloc((size_t)w * h, 4); }

/* A shell going off on the ground: a burst of burning gas that rolls over
   itself, climbs and goes to soot. */
static void blast(int seed, int cell, int cols, int rows, int res) {
  Sim sim, *s = &sim;
  sim_new(s, res, res, res, 2.8f);
  rs = seed * 7919 + 1;
  /* Fingers: directions the gas breaks out along. */
  enum { K = 15 };
  f32 dir[K][4];
  for (int i = 0; i < K; i++) {
    f32 a = rnd(0, 6.283f), e = rnd(0.0f, 1.45f);
    dir[i][0] = cosf(a) * cosf(e); dir[i][1] = sinf(e); dir[i][2] = sinf(a) * cosf(e); dir[i][3] = rnd(0.5f, 1.0f);
  }
  f32 R = 0.17f;
  FOR(i, j, k) {
    f32 x = (i + 0.5f - s->nx * 0.5f) * s->h, y = (j + 0.5f) * s->h, z = (k + 0.5f - s->nz * 0.5f) * s->h;
    f32 r = sqrtf(x * x + y * y + z * z) + 1e-5f;
    f32 lobe = 0;
    for (int q = 0; q < K; q++) lobe = fmaxf(lobe, powf(cl((x * dir[q][0] + y * dir[q][1] + z * dir[q][2]) / r, 0, 1), 14) * dir[q][3]);
    f32 edge = R * (0.72f + 0.62f * lobe + 0.35f * fbm(x * 9, y * 9, z * 9, seed, 4));
    f32 in = 1 - sst(edge * 0.75f, edge, r);
    size_t o = I(i, j, k);
    f32 rich = fbm(x * 11, y * 11, z * 11, seed + 5, 3);
    s->T[o] = in * cl(0.85f + 0.9f * rich, 0.3f, 1.1f); s->F[o] = in * cl(0.75f + 1.5f * rich, 0.05f, 1.5f); s->S[o] = in * 0.3f;
    f32 sp = in * (1.1f + 3.4f * lobe) * (0.35f + r / R);
    s->u[o] = x / r * sp; s->v[o] = y / r * sp * 1.1f; s->w[o] = z / r * sp;
  }
  Mix m = {.rise = 3.3f, .weigh = 0.25f, .cool = 0.6f, .cool4 = 2.2f, .burn = 7.5f, .swell = 4.6f, .soot = 1.7f, .fade = 0.12f, .swirl = 10, .drag = 0.5f, .stir = 1.9f, .scale = 6, .edge = 2.6f};
  View v = {.cy = 0.50f, .wide = 1.85f, .tall = 1, .thick = 11, .dark = 7.5f, .hot = 0.9f, .pitch = PITCH, .rough = 0.55f, .soft = 0.07f, .heat = 1};
  int frames = cols * rows;
  f32 total = 2.1f, now = 0;
  for (int f = 0; f < frames; f++) {
    /* More pictures early, while it moves fast. */
    f32 want = total * powf((f + 0.35f) / (frames - 1), 1.75f);
    while (now < want - 1e-4f) {
      f32 dt = fminf(now < 0.12f ? 0.006f : now < 0.4f ? 0.011f : 0.018f, want - now);
      step(s, &m, dt, now, seed);
      now += dt;
    }
    bake(s, &v, page, W, f % cols * cell, f / cols * cell, cell, cell, seed);
    fprintf(stderr, "blast %d frame %d t %.2f\n", seed, f, now);
  }
  sim_free(s);
}

/* A free puff of smoke: it billows, spreads and comes apart. */
static void puff(int seed, int cell, int cols, int rows, int res) {
  Sim sim, *s = &sim;
  sim_new(s, res, res, res, 2.0f);
  rs = seed * 104729 + 3;
  f32 mid = 1.0f;
  enum { K = 9 };
  f32 b[K][4];
  for (int i = 0; i < K; i++) {
    f32 a = rnd(0, 6.283f), e = asinf(rnd(-0.9f, 0.9f)), d = i ? rnd(0.1f, 0.24f) : 0;
    b[i][0] = cosf(a) * cosf(e) * d; b[i][1] = sinf(e) * d; b[i][2] = sinf(a) * cosf(e) * d; b[i][3] = rnd(0.13f, 0.23f);
  }
  FOR(i, j, k) {
    f32 x = (i + 0.5f - s->nx * 0.5f) * s->h, y = (j + 0.5f) * s->h - mid, z = (k + 0.5f - s->nz * 0.5f) * s->h;
    f32 d = 1e9f;
    for (int q = 0; q < K; q++) d = fminf(d, sqrtf((x - b[q][0]) * (x - b[q][0]) + (y - b[q][1]) * (y - b[q][1]) + (z - b[q][2]) * (z - b[q][2])) - b[q][3]);
    d += 0.26f * fbm(x * 6, y * 6, z * 6, seed, 5);
    f32 in = (1 - sst(-0.05f, 0.03f, d)) * cl(0.75f + 1.6f * fbm(x * 5 + 9, y * 5, z * 5, seed + 3, 3), 0.1f, 1.3f), r = sqrtf(x * x + y * y + z * z) + 1e-4f;
    size_t o = I(i, j, k);
    s->S[o] = in; s->F[o] = in; s->T[o] = in * 0.5f;
    f32 sp = in * 1.1f;
    s->u[o] = x / r * sp; s->v[o] = y / r * sp; s->w[o] = z / r * sp;
  }
  Mix m = {.rise = 0, .weigh = 0, .cool = 0.8f, .burn = 3.0f, .swell = 1.0f, .soot = 0, .fade = 0.45f, .swirl = 10, .drag = 0.9f, .stir = 2.1f, .scale = 5.5f};
  View v = {.cy = mid, .wide = 1.75f, .tall = 1, .thick = 8, .dark = 6.5f, .hot = 0, .pitch = PITCH, .rough = 0.9f, .soft = 0.1f};
  int frames = cols * rows;
  f32 total = 2.4f, now = 0;
  for (int f = 0; f < frames; f++) {
    f32 want = 0.1f + total * powf((f + 0.0f) / (frames - 1), 1.35f);
    while (now < want - 1e-4f) { f32 dt = fminf(0.016f, want - now); step(s, &m, dt, now, seed); now += dt; }
    bake(s, &v, page, W, f % cols * cell, f / cols * cell, cell, cell, seed);
    fprintf(stderr, "puff %d frame %d t %.2f\n", seed, f, now);
  }
  sim_free(s);
}

/* Flames standing on the ground, going round in a loop. */
static void fire(int seed, int cell, int cols, int rows, int res) {
  Sim sim, *s = &sim;
  sim_new(s, res, res * 5 / 4, res, 1.7f);
  int frames = cols * rows, fold = frames / 3;
  Mix m = {.rise = 7.0f, .weigh = 0, .cool = 1.9f, .cool4 = 1.5f, .burn = 6.0f, .swell = 1.4f, .soot = 0.5f, .fade = 1.1f, .swirl = 9, .drag = 0.4f, .stir = 1.8f, .scale = 7};
  View v = {.cy = 0.56f, .wide = 1.62f, .tall = 1, .thick = 8, .dark = 5, .hot = 1.0f, .pitch = PITCH, .rough = 0.4f, .soft = 0.08f, .heat = 1};
  uint8_t *all = calloc((size_t)cell * cell * (frames + fold), 4);
  f32 now = 0, gap = 0.045f;
  for (int f = 0; f < frames + fold; f++) {
    f32 want = 1.4f + f * gap;
    while (now < want - 1e-4f) {
      f32 dt = fminf(0.015f, want - now);
      FOR(i, j, k) {
        f32 x = (i + 0.5f - s->nx * 0.5f) * s->h, y = (j + 0.5f) * s->h, z = (k + 0.5f - s->nz * 0.5f) * s->h;
        f32 n = vn(x * 7, now * 2.2f, z * 7, seed) * 0.6f + vn(x * 15, now * 4, z * 15, seed + 4) * 0.4f;
        f32 r = sqrtf(x * x + z * z) + n * 0.12f;
        if (r < 0.34f && y < 0.07f) {
          size_t o = I(i, j, k);
          f32 g = sst(0.34f, 0.2f, r) * cl(0.55f + n, 0, 1);
          s->F[o] = fmaxf(s->F[o], g * 0.9f); s->T[o] = fmaxf(s->T[o], g * 0.8f);
        }
      }
      step(s, &m, dt, now, seed);
      now += dt;
    }
    bake(s, &v, all, cell, 0, f * cell, cell, cell, seed);
    fprintf(stderr, "fire %d frame %d\n", seed, f);
  }
  /* The last few fade into the ones before the first. */
  for (int f = 0; f < frames; f++) {
    const uint8_t *a = all + (size_t)(f + fold) * cell * cell * 4, *b = all + (size_t)(f + fold - frames) * cell * cell * 4;
    f32 k = f + fold >= frames ? cl((f + fold - frames + 0.5f) / fold, 0, 1) : 0;
    for (int y = 0; y < cell; y++) for (int x = 0; x < cell; x++) for (int c = 0; c < 4; c++) {
      size_t o = ((size_t)y * cell + x) * 4 + c;
      f32 p = a[o], aa = a[o - c + 3];
      if (k > 0) {
        f32 ba = b[o - c + 3], tot = mixf(aa, ba, k);
        p = c == 3 ? tot : tot > 0.5f ? (p * aa * (1 - k) + b[o] * ba * k) / tot : p;
      }
      page[((size_t)(f / cols * cell + y) * W + f % cols * cell + x) * 4 + c] = p + 0.5f;
    }
  }
  free(all);
  sim_free(s);
}

/* Smoke standing over something that burns. Not a simulation: a train of
   billows, each born at the foot, climbing, swelling and rolling outwards.
   The train repeats, so the picture loops without a seam. */
static void column(int seed, int cell, int cols, int rows, int res) {
  Sim sim, *s = &sim;
  sim_new(s, res, res * 2, res, 1.45f);
  enum { M = 13, LAPS = 3 };
  int frames = cols * rows;
  /* Looked at level: the shader stands the picture upright in the world. */
  View v = {.cy = 1.42f, .wide = 1.45f, .tall = 2, .thick = 15, .dark = 7.0f, .hot = 0, .pitch = 0.0f, .rough = 0.75f, .soft = 0.06f};
  f32 b[M][5];
  rs = seed * 6007 + 5;
  for (int i = 0; i < M; i++) {
    b[i][0] = rnd(0, 6.283f); b[i][1] = rnd(0.15f, 1); b[i][2] = rnd(0.75f, 1.25f); b[i][3] = rnd(0, 50); b[i][4] = rnd(0.7f, 1.35f);
  }
  for (int f = 0; f < frames; f++) {
    f32 c[M * LAPS][12];
    int n = 0;
    for (int l = 0; l < LAPS; l++) for (int i = 0; i < M; i++) {
      f32 a = (f / (f32)frames + l + (i + 0.5f) / M) / LAPS; /* 0-1 of its life */
      if (a >= 1) a -= 1;
      f32 y = 0.02f + 2.75f * powf(a, 0.86f), k = y / 2.75f;
      f32 out = (0.03f + 0.30f * k) * b[i][1], wob = b[i][0] + 0.5f * sinf(a * 4 + b[i][3]);
      f32 *q = c[n++];
      q[0] = cosf(wob) * out; q[1] = y; q[2] = sinf(wob) * out;
      q[3] = (0.10f + 0.30f * powf(k, 0.8f)) * b[i][2];
      q[4] = sst(0, 0.03f, a) * (1 - sst(0.72f, 1.0f, a)) * (1.25f - 0.85f * k);
      q[5] = b[i][3]; q[6] = a * 5.0f * b[i][4]; /* how far it has rolled */
      q[7] = cosf(b[i][0]); q[8] = sinf(b[i][0]);
      q[9] = 0.30f + 0.5f * k; /* how soft its edge has gone */
    }
    FOR(i, j, k) {
      f32 x = (i + 0.5f - s->nx * 0.5f) * s->h, y = (j + 0.5f) * s->h, z = (k + 0.5f - s->nz * 0.5f) * s->h, clear = 1;
      for (int m = 0; m < n; m++) {
        const f32 *q = c[m];
        f32 X = (x - q[0]) / q[3], Y = (y - q[1]) / q[3], Z = (z - q[2]) / q[3], r2 = X * X + Y * Y + Z * Z;
        if (r2 > 2.4f || q[4] <= 0) continue;
        /* outwards and down over the shoulder */
        f32 e = X * q[7] + Z * q[8], w = -X * q[8] + Z * q[7], cr = cosf(q[6]), sr = sinf(q[6]);
        f32 E = e * cr + Y * sr, V = Y * cr - e * sr;
        f32 d = sqrtf(r2) - 0.92f + 0.95f * fbm(E * 1.7f + q[5], V * 1.7f, w * 1.7f, seed + 11, 4);
        clear *= 1 - 0.95f * cl(q[4] * 0.8f, 0, 1) * (1 - sst(-q[9], 0.06f, d));
      }
      s->S[I(i, j, k)] = (1 - clear) * 1.15f;
    }
    bake(s, &v, page, W, f % cols * cell, f / cols * cell * 2, cell, cell * 2, seed);
    fprintf(stderr, "column %d frame %d\n", seed, f);
  }
  sim_free(s);
}

/* Earth thrown up by a burst: fingers of soil on their way up and over. */
static void earth(int seed, int cell, int cols, int rows, int res) {
  Sim sim, *s = &sim;
  sim_new(s, res, res * 9 / 10, res, 2.2f);
  rs = seed * 15485863 + 11;
  enum { J = 64, N = 200000 };
  f32 (*p)[8] = malloc(sizeof(f32[8]) * N);
  f32 jet[J][5];
  for (int i = 0; i < J; i++) {
    f32 a = rnd(0, 6.283f), out = powf(rnd(0, 1), 0.75f) * 0.8f;
    jet[i][0] = cosf(a) * out; jet[i][1] = 1; jet[i][2] = sinf(a) * out;
    f32 l = sqrtf(1 + out * out);
    for (int c = 0; c < 3; c++) jet[i][c] /= l;
    jet[i][3] = rnd(2.0f, 5.2f) * (1 - out * 0.38f); jet[i][4] = rnd(0.006f, 0.03f);
  }
  for (int i = 0; i < N; i++) {
    const f32 *j = jet[(int)rnd(0, J - 0.01f)];
    /* Slower bits trail behind the head of each finger. */
    f32 k = powf(rnd(0, 1), 0.6f), sp = j[3] * (0.12f + 0.88f * k), sc = j[4] * (1.8f - k) * 4.0f;
    f32 a = rnd(0, 6.283f), q = sqrtf(rnd(0, 1)) * 0.07f;
    p[i][0] = cosf(a) * q; p[i][1] = 0.01f; p[i][2] = sinf(a) * q;
    for (int c = 0; c < 3; c++) p[i][3 + c] = j[c] * sp + (rnd(-1, 1) + rnd(-1, 1)) * sc * 0.5f * (c == 1 ? 0.5f : 1);
    p[i][6] = rnd(0.7f, 2.6f);              /* drag: fines hang, clods fly on */
    p[i][7] = 1;
  }
  View v = {.cy = 0.5f, .wide = 2.1f, .tall = 1, .thick = 15, .dark = 6.0f, .hot = 0, .pitch = PITCH, .rough = 1.0f, .soft = 0.07f};
  int frames = cols * rows;
  f32 total = 1.5f, now = 0;
  for (int f = 0; f < frames; f++) {
    f32 want = total * powf((f + 0.6f) / (frames - 0.4f), 1.35f);
    while (now < want - 1e-4f) {
      f32 dt = fminf(0.008f, want - now);
#pragma omp parallel for
      for (int i = 0; i < N; i++) {
        f32 g = expf(-p[i][6] * dt);
        f32 sx = vn(p[i][0] * 4, p[i][1] * 4, p[i][2] * 4 + now, seed), sz = vn(p[i][0] * 4 + 9, p[i][1] * 4, p[i][2] * 4 + now, seed + 1);
        p[i][3] = p[i][3] * g + sx * dt * 0.9f; p[i][5] = p[i][5] * g + sz * dt * 0.9f;
        p[i][4] = p[i][4] * g - 4.6f * dt / (1 + p[i][6] * 0.55f);
        for (int c = 0; c < 3; c++) p[i][c] += p[i][3 + c] * dt;
        if (p[i][1] < 0.012f) { p[i][1] = 0.012f; p[i][4] = 0; p[i][3] *= 0.9f; p[i][5] *= 0.9f; p[i][7] *= expf(-dt * 5); }
      }
      now += dt;
    }
    /* Into the grid, wider as it spreads, then thinned as it settles. */
    memset(s->S, 0, s->n * 4);
    f32 hang = 1 - sst(0.62f, 1.0f, now / total);
    for (int i = 0; i < N; i++) {
      f32 x = p[i][0] / s->h + s->nx * 0.5f - 0.5f, y = p[i][1] / s->h - 0.5f, z = p[i][2] / s->h + s->nz * 0.5f - 0.5f;
      if (x < 1 || z < 1 || x > s->nx - 3 || z > s->nz - 3 || y > s->ny - 3) continue;
      y = fmaxf(y, 0);
      int a = x, b = y, c = z;
      f32 fx = x - a, fy = y - b, fz = z - c, q = p[i][7] * 0.10f * (res / 128.0f) * (res / 128.0f) * (res / 128.0f);
      for (int m = 0; m < 8; m++) s->S[I(a + (m & 1), b + (m >> 1 & 1), c + (m >> 2))] += q * (m & 1 ? fx : 1 - fx) * (m & 2 ? fy : 1 - fy) * (m & 4 ? fz : 1 - fz);
    }
    int blur = (int)(0.6f + now * 1.3f);
    for (int b = 0; b < blur; b++) {
      size_t dy = s->nx, dz = (size_t)s->nx * s->ny;
      memcpy(s->a, s->S, s->n * 4);
#pragma omp parallel for
      for (int k = 1; k < s->nz - 1; k++) for (int j = 0; j < s->ny - 1; j++) for (int i = 1; i < s->nx - 1; i++) {
        size_t o = I(i, j, k);
        s->S[o] = s->a[o] * 0.4f + 0.1f * (s->a[o - 1] + s->a[o + 1] + s->a[j ? o - dy : o] + s->a[o + dy] + s->a[o - dz] + s->a[o + dz]);
      }
    }
    FOR(i, j, k) { size_t o = I(i, j, k); s->S[o] = fminf(s->S[o] * (0.3f + 0.7f * hang), 1.6f); }
    bake(s, &v, page, W, f % cols * cell, f / cols * cell, cell, cell, seed);
    fprintf(stderr, "earth %d frame %d t %.2f\n", seed, f, now);
  }
  free(p);
  sim_free(s);
}

/* What comes out of a gun: a tongue of fire along +x, gone in a blink. */
static void jet(int seed, int cell, int cols, int res) {
  Sim sim, *s = &sim;
  sim_new(s, res, res / 2, res / 2, 2.0f);
  Mix m = {.rise = 0.6f, .weigh = 0, .cool = 1.6f, .cool4 = 4.0f, .burn = 9, .swell = 1.7f, .soot = 1.1f, .fade = 1.5f, .swirl = 12, .drag = 1.6f, .stir = 5, .scale = 6, .edge = 3};
  View v = {.cy = 0.5f, .wide = 2.0f, .tall = 0.5f, .thick = 12, .dark = 7, .hot = 1.1f, .pitch = 0, .rough = 0.5f, .soft = 0.06f, .heat = 1};
  f32 now = 0;
  for (int f = 0; f < cols; f++) {
    f32 want = 0.012f + 0.42f * powf(f / (cols - 1.0f), 1.7f);
    while (now < want - 1e-4f) {
      f32 dt = fminf(0.004f, want - now);
      if (now < 0.055f) FOR(i, j, k) {
        f32 x = (i + 0.5f) * s->h, y = (j + 0.5f) * s->h - 0.5f, z = (k + 0.5f - s->nz * 0.5f) * s->h;
        f32 r = sqrtf(y * y + z * z), g = 1 - sst(0.035f, 0.075f, r + 0.03f * vn(y * 30, z * 30, now * 40, seed));
        if (x > 0.09f || g <= 0) continue;
        size_t o = I(i, j, k);
        s->T[o] = fmaxf(s->T[o], g); s->F[o] = fmaxf(s->F[o], g); s->S[o] = fmaxf(s->S[o], g * 0.4f);
        s->u[o] = 17.0f * g * (1 + 0.35f * vn(y * 40, z * 40, now * 60, seed + 2));
        s->v[o] = y * 26 * g; s->w[o] = z * 26 * g;
      }
      step(s, &m, dt, now, seed);
      now += dt;
    }
    bake(s, &v, page, W, f * cell, 0, cell, cell, seed);
    fprintf(stderr, "jet %d frame %d t %.3f\n", seed, f, now);
  }
  sim_free(s);
}

int main(int argc, char **argv) {
  if (argc < 5) { fprintf(stderr, "fxbooks blast|puff|fire|column|earth|jet <seed> <cell> <out> [grid]\n"); return 1; }
  int seed = atoi(argv[2]), cell = atoi(argv[3]), res = argc > 5 ? atoi(argv[5]) : 128;
  const char *b = argv[1];
  if (!strcmp(b, "blast")) { sheet(cell * 8, cell * 4); blast(seed, cell, 8, 4, res); }
  else if (!strcmp(b, "puff")) { sheet(cell * 8, cell * 2); puff(seed, cell, 8, 2, res); }
  else if (!strcmp(b, "fire")) { sheet(cell * 8, cell * 3); fire(seed, cell, 8, 3, res); }
  else if (!strcmp(b, "column")) { sheet(cell * 8, cell * 8); column(seed, cell, 8, 4, res); }
  else if (!strcmp(b, "earth")) { sheet(cell * 8, cell * 2); earth(seed, cell, 8, 2, res); }
  else if (!strcmp(b, "jet")) { sheet(cell * 8, cell); jet(seed, cell, 8, res); }
  else return 1;
  FILE *f = fopen(argv[4], "wb");
  uint32_t hd[2] = {W, H};
  fwrite(hd, 4, 2, f);
  fwrite(page, 4, (size_t)W * H, f);
  fclose(f);
  return 0;
}
