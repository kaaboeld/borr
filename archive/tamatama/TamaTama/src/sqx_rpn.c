#include "sqx_rpn.h"

static uint32_t rd_le32(const uint8_t *p) {
  return (uint32_t)p[0]
       | ((uint32_t)p[1] << 8)
       | ((uint32_t)p[2] << 16)
       | ((uint32_t)p[3] << 24);
}

static void wr_le32(uint8_t *p, uint32_t v) {
  p[0] = (uint8_t)v;
  p[1] = (uint8_t)(v >> 8);
  p[2] = (uint8_t)(v >> 16);
  p[3] = (uint8_t)(v >> 24);
}

static uint8_t crc8(const uint8_t *data, size_t len) {
  uint8_t crc = 0xFFu;
  size_t i, b;
  for (i = 0; i < len; ++i) {
    crc ^= data[i];
    for (b = 0; b < 8; ++b)
      crc = (crc & 0x80u) ? (uint8_t)((crc << 1) ^ 0x07u) : (uint8_t)(crc << 1);
  }
  return crc;
}

static uint32_t xs32(uint32_t *s) {
  uint32_t x = *s;
  x ^= x << 13;
  x ^= x >> 17;
  x ^= x << 5;
  *s = x ? x : 0xA5A5A5A5u;
  return *s;
}

int8_t rpn_clamp_z(int v) {
  if (v < RPN_Z_MIN) return (int8_t)RPN_Z_MIN;
  if (v > RPN_Z_MAX) return (int8_t)RPN_Z_MAX;
  return (int8_t)v;
}

static int8_t clamp7(int v) {
  if (v < -7) return -7;
  if (v > 7) return 7;
  return (int8_t)v;
}

uint8_t rpn_sigma(const uint8_t gene[RPN_GENE_SIZE]) {
  return (uint8_t)(4u + (gene[4] & 15u)); /* 4..19 */
}

void rpn_prior(const uint8_t gene[RPN_GENE_SIZE], uint16_t age, int8_t z[4]) {
  uint8_t appetite = gene[4] & 15u;
  uint8_t temper   = gene[5] & 15u;
  uint8_t frail    = gene[6] & 15u;
  uint8_t messy    = gene[7] & 15u;
  z[0] = rpn_clamp_z(5 - (int)((uint32_t)age * (appetite + 2u) / 40u));
  z[1] = rpn_clamp_z(4 - (int)((uint32_t)age * (temper + 1u) / 48u));
  z[2] = rpn_clamp_z(6 - (int)((uint32_t)age * (frail + 1u) / 80u));
  z[3] = rpn_clamp_z(5 - (int)((uint32_t)age * (messy + 2u) / 36u));
}

uint8_t rpn_predict_channel(const uint8_t gene[RPN_GENE_SIZE], uint16_t age) {
  int8_t z[4];
  uint8_t i, ch = 0;
  rpn_prior(gene, age, z);
  for (i = 1; i < 4; ++i)
    if (z[i] < z[ch]) ch = i;
  return ch;
}

int8_t rpn_quantize(int z_obs, int z_prior, uint8_t sigma) {
  int r = z_obs - z_prior;
  int half = (int)sigma / 2;
  int q;
  if (sigma == 0) sigma = 1;
  if (r >= 0)
    q = (r * 16 + half) / (int)sigma;
  else
    q = (r * 16 - half) / (int)sigma;
  return clamp7(q);
}

uint8_t rpn_denorm_vital(int z) {
  int v = rpn_clamp_z(z) + 8;
  if (v < 0) return 0;
  if (v > 15) return 15;
  return (uint8_t)v;
}

/* int4 two's complement in the low nibble */
static uint8_t pack_q(int8_t q) {
  return (uint8_t)(q & 0x0F);
}

static int8_t unpack_q(uint8_t nibble) {
  nibble &= 0x0Fu;
  if (nibble & 0x08u)
    return (int8_t)(nibble | 0xF0u); /* sign-extend */
  return (int8_t)nibble;
}

static uint8_t rec_dt(uint8_t rec) { return (uint8_t)(rec >> 4); }
static int8_t rec_q(uint8_t rec) { return unpack_q(rec); }

static uint8_t pack_rec(uint8_t dt, int8_t q) {
  if (dt > 15) dt = 15;
  return (uint8_t)((dt << 4) | pack_q(q));
}

static uint16_t tape_time(const RpnCapsule *c) {
  uint16_t t = 0;
  uint8_t i;
  for (i = 0; i < c->res_len && i < RPN_RES_MAX; ++i)
    t = (uint16_t)(t + rec_dt(c->res[i]));
  return t;
}

void rpn_seal(RpnCapsule *c) {
  c->crc8 = crc8((const uint8_t *)c, RPN_CAPSULE_SIZE - 1u);
}

int rpn_valid(const RpnCapsule *c) {
  if (c->magic[0] != RPN_MAGIC0 || c->magic[1] != RPN_MAGIC1) return 0;
  if (c->version != RPN_VERSION) return 0;
  if (c->res_len > RPN_RES_MAX) return 0;
  return c->crc8 == crc8((const uint8_t *)c, RPN_CAPSULE_SIZE - 1u);
}

void rpn_init(RpnCapsule *c, uint32_t seed, uint32_t birth_tick) {
  uint32_t s = seed ? seed : 0x71A70001u;
  uint8_t i;
  c->magic[0] = RPN_MAGIC0;
  c->magic[1] = RPN_MAGIC1;
  c->version = RPN_VERSION;
  c->flags = 0;
  for (i = 0; i < RPN_GENE_SIZE; ++i)
    c->gene[i] = (uint8_t)(xs32(&s) & 0xFFu);
  wr_le32(c->birth_tick_le, birth_tick);
  c->bias = 0;
  c->du = 0;
  c->dv = 0;
  c->ds = 0;
  c->res_len = 0;
  for (i = 0; i < RPN_RES_BYTES; ++i)
    c->res[i] = 0;
  rpn_seal(c);
}

/* Drop oldest record. Its q folds into bias; its Δt merges into the next. */
static void drop_oldest(RpnCapsule *c) {
  uint8_t i, dt;
  int8_t q;
  if (c->res_len == 0) return;
  dt = rec_dt(c->res[0]);
  q = rec_q(c->res[0]);
  c->bias = rpn_clamp_z((int)c->bias + (int)q);
  for (i = 1; i < c->res_len; ++i)
    c->res[i - 1] = c->res[i];
  c->res_len--;
  c->res[c->res_len] = 0;
  if (c->res_len > 0) {
    uint16_t sum = (uint16_t)rec_dt(c->res[0]) + dt;
    if (sum > 15) sum = 15;
    c->res[0] = pack_rec((uint8_t)sum, rec_q(c->res[0]));
  }
}

static void emit(RpnCapsule *c, uint8_t dt, int8_t q) {
  if (dt == 0) dt = 1;
  while (c->res_len >= RPN_RES_MAX)
    drop_oldest(c);
  c->res[c->res_len++] = pack_rec(dt, q);
}

int rpn_observe(RpnCapsule *c, uint16_t age, const int8_t z_obs[4]) {
  int8_t zp[4];
  uint8_t ch, sigma;
  int8_t q;
  uint16_t cursor = tape_time(c);
  uint16_t gap;

  if (age < cursor) age = cursor;
  gap = (uint16_t)(age - cursor);

  rpn_prior(c->gene, age, zp);
  ch = rpn_predict_channel(c->gene, age);
  sigma = rpn_sigma(c->gene);
  q = rpn_quantize(z_obs[ch], zp[ch], sigma);

  /* Matched the prior: time alone does not cost a record.
     The next surprise carries the accumulated Δt. */
  if (q == 0)
    return 0;

  if (gap == 0) {
    emit(c, 0, q); /* same tick as the cursor */
    rpn_seal(c);
    return 1;
  }
  while (gap > 15) {
    emit(c, 15, -8); /* -8 is reserved: time skip, not a residual */
    gap = (uint16_t)(gap - 15);
  }
  emit(c, (uint8_t)gap, q);
  rpn_seal(c);
  return 1;
}

static int is_skip(int8_t q) { return q == -8; }

void rpn_renorm(RpnCapsule *c) {
  int sum = 0;
  int n = 0;
  int mean, i;

  for (i = 0; i < (int)c->res_len; ++i) {
    int8_t q = rec_q(c->res[i]);
    if (is_skip(q)) continue;
    sum += q;
    n++;
  }
  if (n == 0) {
    rpn_seal(c);
    return;
  }
  mean = sum / n;
  if (mean == 0) {
    rpn_seal(c);
    return;
  }
  /* Peel the constant. Each event still occupies a slot: decode adds
     `q + bias` on that event's predicted channel, so a tape of zeros
     plus one bias reconstructs a flat correction. */
  c->bias = rpn_clamp_z((int)c->bias + mean);
  for (i = 0; i < (int)c->res_len; ++i) {
    uint8_t dt = rec_dt(c->res[i]);
    int8_t q = rec_q(c->res[i]);
    if (!is_skip(q))
      q = clamp7((int)q - mean);
    c->res[i] = pack_rec(dt, q);
  }
  rpn_seal(c);
}

void rpn_vitals(const RpnCapsule *c, uint16_t age, uint8_t out[4]) {
  int8_t zp[4];
  int acc[4] = {0, 0, 0, 0};
  uint16_t t = 0;
  uint8_t i, k;
  uint8_t sigma = rpn_sigma(c->gene);

  for (i = 0; i < c->res_len && i < RPN_RES_MAX; ++i) {
    uint8_t dt = rec_dt(c->res[i]);
    int8_t q = rec_q(c->res[i]);
    if (dt == 0) {
      if (t > age) break;
    } else {
      if ((uint32_t)t + dt > age) break;
      t = (uint16_t)(t + dt);
    }
    if (is_skip(q)) continue;
    /* Channel is recomputed, not stored. bias is the peeled mean, so each
       event contributes q+bias on the channel the prior named at time t. */
    acc[rpn_predict_channel(c->gene, t)] += (int)q + (int)c->bias;
  }

  rpn_prior(c->gene, age, zp);
  for (k = 0; k < 4; ++k) {
    int z = (int)zp[k] + (acc[k] * (int)sigma) / 16;
    out[k] = rpn_denorm_vital(z);
  }
}

int rpn_pixel(const RpnCapsule *c, int u, int v, uint8_t stage) {
  /* Pose is in the same -7..7 units; 16 normalized steps per unit. */
  int du = (int)c->du * 16;
  int dv = (int)c->dv * 16;
  int scale = 128 + (int)c->ds * 8; /* 1.0 ± small */
  int uu, vv;
  int rx, ry;
  int32_t left, right;

  if (scale < 32) scale = 32;
  uu = (int)(((int32_t)(u - du) * 128) / scale);
  vv = (int)(((int32_t)(v - dv) * 128) / scale);

  rx = 56 + (int)(c->gene[0] & 31u);
  ry = 48 + (int)(c->gene[1] & 31u);
  if (stage == 0) { /* egg: rounder, smaller */
    rx = 40;
    ry = 48;
  } else if (stage >= 4 && stage != 6) {
    rx += 8;
    ry += 6;
  } else if (stage == 6) {
    /* ghost: checker, still inside the relative ellipse */
    if (((uu + vv) & 32) == 0) return 0;
  }

  left = (int32_t)uu * uu * (int32_t)ry * ry
       + (int32_t)vv * vv * (int32_t)rx * rx;
  right = (int32_t)rx * rx * (int32_t)ry * ry;
  return left <= right;
}

/* birth accessor kept for callers that want the time origin */
uint32_t rpn_birth(const RpnCapsule *c) {
  return rd_le32(c->birth_tick_le);
}
