/* Middle-out archive shaped like Q_rsqrt.
 * cc -std=c99 -Wall -Wextra -O2 -o /tmp/middle_out middle_out.c -lm -lz
 *
 * A document that means "c/sqrt(x) plus a few dents" is stored as a scale
 * (the center) and the residual left after one Newton step. Byte identity
 * is not the score. Relative error of the meaning is.
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <zlib.h>

enum { N = 256, KNOTS = 256 };

static float rsqrt_quake(float x, uint32_t magic, int newton) {
  union { float f; uint32_t u; } v;
  float half = 0.5f * x;
  v.f = x;
  v.u = magic - (v.u >> 1);
  if (newton)
    v.f = v.f * (1.5f - half * v.f * v.f);
  return v.f;
}

static float max_rel(uint32_t magic, int newton) {
  float worst = 0.f;
  int i;
  for (i = 1; i <= 20000; ++i) {
    float x = 0.05f + (float)i * 0.01f;
    float y = rsqrt_quake(x, magic, newton);
    float rel = fabsf(y * sqrtf(x) - 1.f);
    if (rel > worst) worst = rel;
  }
  return worst;
}

/* Document: smooth  c/sqrt(x)  with three semantic dents. */
static void make_doc(float *d, float scale) {
  int i;
  for (i = 0; i < N; ++i) {
    float x = 0.25f + (float)i;
    float dent = 1.f;
    if (i >= 40 && i <= 42) dent = 1.18f; /* one "feed" */
    if (i == 180) dent = 0.82f;           /* one "scare" */
    d[i] = scale * dent / sqrtf(x);
  }
}

static void make_noise(float *d, uint32_t seed) {
  int i;
  uint32_t s = seed;
  for (i = 0; i < N; ++i) {
    s = s * 1664525u + 1013904223u;
    d[i] = (float)(s >> 8) / 16777216.f;
  }
}

static float prior_at(float scale, int i) {
  return scale * rsqrt_quake(0.25f + (float)i, 0x5f3759dfu, 1);
}

typedef struct {
  uint16_t index;
  int8_t q; /* residual in units of 0.5% of the prior, after Newton */
} Knot;

typedef struct {
  float scale;
  uint16_t n;
  Knot knots[KNOTS];
} Archive;

static int archive_bytes(const Archive *a) {
  return (int)(sizeof(float) + sizeof(uint16_t) + a->n * (sizeof(uint16_t) + sizeof(int8_t)));
}

static void encode(Archive *a, const float *doc, float scale, float tol) {
  int i, n = 0;
  a->scale = scale;
  for (i = 0; i < N; ++i) {
    float g = prior_at(scale, i);
    float rel = (doc[i] - g) / g;
    int q;
    if (fabsf(rel) <= tol) continue;
    q = (int)lrintf(rel / 0.005f);
    if (q > 127) q = 127;
    if (q < -127) q = -127;
    if (q == 0) continue;
    if (n >= KNOTS) break;
    a->knots[n].index = (uint16_t)i;
    a->knots[n].q = (int8_t)q;
    n++;
  }
  a->n = (uint16_t)n;
}

static void decode(const Archive *a, float *out) {
  int i, k = 0;
  for (i = 0; i < N; ++i) {
    float y = prior_at(a->scale, i);
    if (k < (int)a->n && a->knots[k].index == (uint16_t)i) {
      y *= 1.f + 0.005f * (float)a->knots[k].q;
      k++;
    }
    out[i] = y;
  }
}

static float max_meaning_err(const float *doc, const float *out) {
  float worst = 0.f;
  int i;
  for (i = 0; i < N; ++i) {
    float rel = fabsf(out[i] - doc[i]) / fabsf(doc[i]);
    if (rel > worst) worst = rel;
  }
  return worst;
}

static int zlib_size(const void *src, int n) {
  uLongf cap = compressBound((uLong)n);
  unsigned char *dst = malloc(cap);
  int rc;
  if (!dst) return -1;
  rc = compress2(dst, &cap, src, (uLong)n, Z_BEST_COMPRESSION);
  free(dst);
  return rc == Z_OK ? (int)cap : -1;
}

static void report(const char *name, const float *doc, float scale, float tol) {
  Archive a;
  float out[N];
  int z = zlib_size(doc, (int)sizeof(float) * N);
  encode(&a, doc, scale, tol);
  decode(&a, out);
  printf("%s\n", name);
  printf("  raw floats          %4d B\n", (int)(N * sizeof(float)));
  printf("  zlib                %4d B\n", z);
  printf("  middle-out          %4d B   knots=%u/%d\n", archive_bytes(&a), a.n, N);
  printf("  max relative error  %.4f\n", max_meaning_err(doc, out));
  if (a.n > N / 2)
    printf("  prior missed: almost every sample is a knot (quantization, not generation)\n");
}

int main(void) {
  float doc[N], noise[N];
  printf("max |y*sqrt(x)-1| on (0.05 .. 200], sample grid\n");
  printf("  0x5f3759df  guess      %.5f\n", max_rel(0x5f3759dfu, 0));
  printf("  0x5f37642f  guess      %.5f   (Lomont, better before Newton)\n",
         max_rel(0x5f37642fu, 0));
  printf("  0x5f3759df  + 1 Newton %.5f   (Quake constant, after the step)\n",
         max_rel(0x5f3759dfu, 1));
  printf("  0x5f37642f  + 1 Newton %.5f\n", max_rel(0x5f37642fu, 1));
  printf("\n");
  make_doc(doc, 3.5f);
  report("curve c/sqrt(x) + 3 dents", doc, 3.5f, 0.02f);
  printf("\n");
  make_noise(noise, 0xA11CEu);
  report("uniform noise (no shared prior)", noise, 1.f, 0.02f);
  return 0;
}
