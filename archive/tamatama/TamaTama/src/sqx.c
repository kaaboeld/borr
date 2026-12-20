#include "sqx.h"

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(SqxCapsule) == SQX_CAPSULE_SIZE, "SqxCapsule must be 32 bytes");
#endif

/* ---- tiny utils ---- */

static uint32_t rd_le32(const uint8_t *p) {
  return (uint32_t)p[0]
       | ((uint32_t)p[1] << 8)
       | ((uint32_t)p[2] << 16)
       | ((uint32_t)p[3] << 24);
}

static void wr_le32(uint8_t *p, uint32_t v) {
  p[0] = (uint8_t)(v);
  p[1] = (uint8_t)(v >> 8);
  p[2] = (uint8_t)(v >> 16);
  p[3] = (uint8_t)(v >> 24);
}

uint8_t sqx_crc8(const uint8_t *data, size_t len) {
  uint8_t crc = 0xFFu;
  size_t i, b;
  for (i = 0; i < len; ++i) {
    crc ^= data[i];
    for (b = 0; b < 8; ++b) {
      if (crc & 0x80u)
        crc = (uint8_t)((crc << 1) ^ 0x07u);
      else
        crc = (uint8_t)(crc << 1);
    }
  }
  return crc;
}

static uint32_t xorshift32(uint32_t *s) {
  uint32_t x = *s;
  x ^= x << 13;
  x ^= x >> 17;
  x ^= x << 5;
  *s = x ? x : 0xA5A5A5A5u;
  return *s;
}

static uint8_t clamp15(int v) {
  if (v < 0) return 0;
  if (v > 15) return 15;
  return (uint8_t)v;
}

static uint8_t ledger_get(const SqxCapsule *c, uint8_t i) {
  uint8_t byte = c->ledger[i >> 1];
  if (i & 1u)
    return (uint8_t)(byte & 0x0Fu);
  return (uint8_t)(byte >> 4);
}

static void ledger_set(SqxCapsule *c, uint8_t i, uint8_t op) {
  uint8_t *byte = &c->ledger[i >> 1];
  op &= 0x0Fu;
  if (i & 1u)
    *byte = (uint8_t)((*byte & 0xF0u) | op);
  else
    *byte = (uint8_t)((*byte & 0x0Fu) | (op << 4));
}

static uint32_t capsule_birth(const SqxCapsule *c) {
  return rd_le32(c->birth_tick_le);
}

static void capsule_set_birth(SqxCapsule *c, uint32_t t) {
  wr_le32(c->birth_tick_le, t);
}

/* ---- phenotype from gene ---- */

void sqx_query_phenotype(const SqxCapsule *c, SqxPhenotype *out) {
  uint32_t s = 0;
  uint8_t i;
  for (i = 0; i < SQX_GENE_SIZE; ++i)
    s = (s << 4) ^ c->gene[i] ^ (s >> 3);
  if (!s) s = 0xC0FFEEu;

  out->body       = (uint8_t)(xorshift32(&s) & 7u);
  out->eyes       = (uint8_t)(xorshift32(&s) & 7u);
  out->ears       = (uint8_t)(xorshift32(&s) & 7u);
  out->pattern    = (uint8_t)(xorshift32(&s) & 7u);
  out->temper     = (uint8_t)(xorshift32(&s) & 15u);
  out->appetite   = (uint8_t)(xorshift32(&s) & 15u);
  out->resilience = (uint8_t)(xorshift32(&s) & 15u);
  out->hue_bits   = (uint8_t)(xorshift32(&s) & 15u);
}

void sqx_query_name(const SqxCapsule *c, SqxName *out) {
  uint32_t s = 0x4E414D45u; /* 'NAME' */
  uint8_t i;
  for (i = 0; i < SQX_GENE_SIZE; ++i)
    s ^= ((uint32_t)c->gene[i] << (i & 3));
  for (i = 0; i < 4; ++i)
    out->glyphs[i] = (uint8_t)(xorshift32(&s) % 26u);
}

/* ---- vitals via decay + ledger replay ---- */

static void apply_op(SqxVitals *v, uint8_t op, const SqxPhenotype *ph) {
  int hunger = v->hunger;
  int happy = v->happy;
  int health = v->health;
  int clean = v->clean;
  int age = v->age;

  switch (op) {
    case SQX_OP_FEED:
      hunger -= 3; clean -= 1; happy += 1;
      break;
    case SQX_OP_PLAY:
      happy += 3; hunger += 1;
      break;
    case SQX_OP_CLEAN:
      clean = 15;
      break;
    case SQX_OP_MEDICINE:
      health += 4; happy -= 1;
      break;
    case SQX_OP_SLEEP:
      hunger += 1; happy += 1; health += 1; clean += 1;
      break;
    case SQX_OP_SCOLD:
      happy -= 2;
      break;
    case SQX_OP_PET:
      happy += 2;
      break;
    default:
      if (op >= SQX_OP_SKIP0 && op <= SQX_OP_SKIP7) {
        uint16_t skip = (uint16_t)(1u << (op - SQX_OP_SKIP0));
        age = (int)age + (int)skip;
        /* passive decay during skip */
        hunger -= (int)((skip + 3u) / 4u) + (ph->appetite > 10 ? 1 : 0);
        happy  -= (int)((skip + 5u) / 6u) + (ph->temper < 4 ? 1 : 0);
        clean  -= (int)((skip + 7u) / 8u);
        if (hunger < 3 || clean < 3)
          health -= 1 + (ph->resilience < 5 ? 1 : 0);
      }
      break;
  }

  v->hunger = clamp15(hunger);
  v->happy  = clamp15(happy);
  v->health = clamp15(health);
  v->clean  = clamp15(clean);
  v->age    = (uint16_t)(age > 65535 ? 65535 : age);
}

static uint8_t stage_from_vitals(const SqxVitals *v) {
  if (v->health == 0)
    return SQX_STAGE_GHOST;
  if (v->health < 4)
    return SQX_STAGE_SICK;
  if (v->age < 8)
    return SQX_STAGE_EGG;
  if (v->age < 40)
    return SQX_STAGE_BABY;
  if (v->age < 100)
    return SQX_STAGE_CHILD;
  if (v->age < 200)
    return SQX_STAGE_TEEN;
  return SQX_STAGE_ADULT;
}

static uint8_t mood_from_vitals(const SqxVitals *v) {
  if (v->health < 4) return 3;
  if (v->hunger < 4) return 1;
  if (v->happy < 4)  return 2;
  if (v->happy > 12) return 4;
  return 0;
}

void sqx_query_vitals(const SqxCapsule *c, uint32_t now_tick, SqxVitals *out) {
  SqxPhenotype ph;
  uint32_t birth = capsule_birth(c);
  uint32_t elapsed = (now_tick > birth) ? (now_tick - birth) : 0;
  uint8_t i;

  sqx_query_phenotype(c, &ph);

  out->hunger = 12;
  out->happy  = (uint8_t)(8 + (ph.temper / 4));
  out->health = (uint8_t)(10 + (ph.resilience / 4));
  out->clean  = 12;
  out->age    = 0;
  out->stage  = SQX_STAGE_EGG;
  out->mood   = 0;

  /* fold bias from compacted history */
  out->happy  = clamp15((int)out->happy + ((int)c->care_folded / 4) - 2);
  out->health = clamp15((int)out->health + ((int)c->care_folded / 5) - 1);

  /* time as synthetic skip ops (coarse) */
  {
    uint32_t units = elapsed; /* 1 tick ≈ 1 age unit for demo pacing */
    while (units > 0) {
      uint8_t op;
      if (units >= 128) { op = SQX_OP_SKIP7; units -= 128; }
      else if (units >= 64) { op = SQX_OP_SKIP6; units -= 64; }
      else if (units >= 32) { op = SQX_OP_SKIP5; units -= 32; }
      else if (units >= 16) { op = SQX_OP_SKIP4; units -= 16; }
      else if (units >= 8)  { op = SQX_OP_SKIP3; units -= 8; }
      else if (units >= 4)  { op = SQX_OP_SKIP2; units -= 4; }
      else if (units >= 2)  { op = SQX_OP_SKIP1; units -= 2; }
      else                  { op = SQX_OP_SKIP0; units -= 1; }
      apply_op(out, op, &ph);
    }
  }

  for (i = 0; i < c->ledger_len && i < SQX_LEDGER_MAX; ++i)
    apply_op(out, ledger_get(c, i), &ph);

  out->stage = stage_from_vitals(out);
  out->mood  = mood_from_vitals(out);
}

void sqx_query_stage(const SqxCapsule *c, uint32_t now_tick, uint8_t *stage) {
  SqxVitals v;
  sqx_query_vitals(c, now_tick, &v);
  *stage = v.stage;
}

/* ---- procedural 1bpp sprite ---- */

static void spr_clear(SqxSprite *s) {
  uint8_t i;
  s->w = SQX_SPRITE_W;
  s->h = SQX_SPRITE_H;
  for (i = 0; i < SQX_SPRITE_BYTES; ++i)
    s->pixels[i] = 0;
}

static void spr_plot(SqxSprite *s, int x, int y) {
  uint8_t byte, bit;
  if (x < 0 || y < 0 || x >= (int)SQX_SPRITE_W || y >= (int)SQX_SPRITE_H)
    return;
  byte = (uint8_t)((y * SQX_SPRITE_W + x) >> 3);
  bit  = (uint8_t)(7u - ((uint8_t)x & 7u));
  s->pixels[byte] |= (uint8_t)(1u << bit);
}

static void draw_body(SqxSprite *s, uint8_t body, uint8_t stage) {
  int cx = 8, cy = 9;
  int rx = 5, ry = 4;
  int x, y;

  if (stage == SQX_STAGE_EGG) {
    for (y = 4; y <= 12; ++y)
      for (x = 5; x <= 10; ++x)
        if ((x - 7) * (x - 7) * 2 + (y - 8) * (y - 8) < 18)
          spr_plot(s, x, y);
    return;
  }
  if (stage == SQX_STAGE_GHOST) {
    for (y = 3; y <= 12; ++y)
      for (x = 4; x <= 11; ++x)
        if ((x - 7) * (x - 7) + (y - 7) * (y - 7) < 20)
          if (((x + y) & 1) == 0) spr_plot(s, x, y);
    return;
  }

  switch (body % 4) {
    case 0: rx = 5; ry = 4; break; /* round */
    case 1: rx = 6; ry = 3; break; /* wide */
    case 2: rx = 4; ry = 5; break; /* tall */
    default: rx = 5; ry = 5; break;
  }
  if (stage <= SQX_STAGE_BABY) { rx -= 1; ry -= 1; cy = 10; }
  if (stage == SQX_STAGE_TEEN) { rx += 0; ry += 1; }
  if (stage == SQX_STAGE_ADULT) { rx += 1; ry += 1; }

  for (y = cy - ry; y <= cy + ry; ++y)
    for (x = cx - rx; x <= cx + rx; ++x) {
      int dx = x - cx, dy = y - cy;
      if (dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry)
        spr_plot(s, x, y);
    }
}

static void draw_ears(SqxSprite *s, uint8_t ears, uint8_t stage) {
  if (stage == SQX_STAGE_EGG || stage == SQX_STAGE_GHOST) return;
  switch (ears % 4) {
    case 0: /* spikes */
      spr_plot(s, 4, 4); spr_plot(s, 4, 3); spr_plot(s, 5, 4);
      spr_plot(s, 11, 4); spr_plot(s, 11, 3); spr_plot(s, 10, 4);
      break;
    case 1: /* floppy */
      spr_plot(s, 3, 6); spr_plot(s, 3, 7); spr_plot(s, 4, 7);
      spr_plot(s, 12, 6); spr_plot(s, 12, 7); spr_plot(s, 11, 7);
      break;
    case 2: /* horns */
      spr_plot(s, 5, 2); spr_plot(s, 5, 3); spr_plot(s, 6, 3);
      spr_plot(s, 10, 2); spr_plot(s, 10, 3); spr_plot(s, 9, 3);
      break;
    default: /* antenna */
      spr_plot(s, 7, 2); spr_plot(s, 8, 2); spr_plot(s, 7, 1);
      break;
  }
}

static void draw_eyes(SqxSprite *s, uint8_t eyes, uint8_t mood, uint8_t frame) {
  int ly = 7, ry = 7;
  int blink = ((frame & 7u) == 0);
  if (mood == 2) { ly = 8; ry = 8; }      /* sad */
  if (mood == 4) { ly = 6; ry = 6; }      /* joy */
  if (mood == 3) { /* X eyes */
    spr_plot(s, 5, 7); spr_plot(s, 6, 8); spr_plot(s, 6, 7); spr_plot(s, 5, 8);
    spr_plot(s, 9, 7); spr_plot(s, 10, 8); spr_plot(s, 10, 7); spr_plot(s, 9, 8);
    return;
  }
  if (blink) {
    spr_plot(s, 5, ly); spr_plot(s, 6, ly);
    spr_plot(s, 9, ry); spr_plot(s, 10, ry);
    return;
  }
  switch (eyes % 4) {
    case 0:
      spr_plot(s, 5, ly); spr_plot(s, 9, ry);
      break;
    case 1:
      spr_plot(s, 5, ly); spr_plot(s, 6, ly);
      spr_plot(s, 9, ry); spr_plot(s, 10, ry);
      break;
    case 2:
      spr_plot(s, 5, ly); spr_plot(s, 5, ly + 1);
      spr_plot(s, 10, ry); spr_plot(s, 10, ry + 1);
      break;
    default:
      spr_plot(s, 6, ly); spr_plot(s, 9, ry);
      break;
  }
}

static void draw_pattern(SqxSprite *s, uint8_t pattern, uint8_t stage) {
  int x, y;
  if (stage == SQX_STAGE_EGG || stage == SQX_STAGE_GHOST) return;
  for (y = 8; y <= 12; ++y)
    for (x = 5; x <= 10; ++x) {
      int on = 0;
      switch (pattern % 4) {
        case 0: on = ((x + y) & 1); break;
        case 1: on = ((x & 1) == 0); break;
        case 2: on = (y == 10); break;
        default: on = ((x * 3 + y) % 5 == 0); break;
      }
      if (on) spr_plot(s, x, y);
    }
}

static void draw_mouth(SqxSprite *s, uint8_t mood) {
  if (mood == 1) { /* open hungry */
    spr_plot(s, 7, 11); spr_plot(s, 8, 11); spr_plot(s, 7, 12); spr_plot(s, 8, 12);
  } else if (mood == 2) {
    spr_plot(s, 7, 12); spr_plot(s, 8, 12);
  } else if (mood == 4) {
    spr_plot(s, 6, 11); spr_plot(s, 7, 12); spr_plot(s, 8, 12); spr_plot(s, 9, 11);
  } else {
    spr_plot(s, 7, 11); spr_plot(s, 8, 11);
  }
}

void sqx_query_sprite(const SqxCapsule *c, uint32_t now_tick,
                      uint8_t frame, SqxSprite *out) {
  SqxPhenotype ph;
  SqxVitals v;
  sqx_query_phenotype(c, &ph);
  sqx_query_vitals(c, now_tick, &v);
  spr_clear(out);
  draw_body(out, ph.body, v.stage);
  draw_ears(out, ph.ears, v.stage);
  draw_pattern(out, ph.pattern, v.stage);
  draw_eyes(out, ph.eyes, v.mood, frame);
  draw_mouth(out, v.mood);
  if (v.clean < 4 && v.stage != SQX_STAGE_EGG && v.stage != SQX_STAGE_GHOST) {
    /* mess indicator */
    spr_plot(out, 2, 14); spr_plot(out, 3, 14); spr_plot(out, 13, 14);
  }
}

/* ---- capsule init / validate / mutate ---- */

void sqx_capsule_init(SqxCapsule *c, uint32_t seed, uint32_t birth_tick) {
  uint32_t s = seed ? seed : 0x71A70001u;
  uint8_t i;

  c->magic[0] = SQX_MAGIC0;
  c->magic[1] = SQX_MAGIC1;
  c->version = SQX_VERSION;
  c->flags = 0;
  for (i = 0; i < SQX_GENE_SIZE; ++i)
    c->gene[i] = (uint8_t)(xorshift32(&s) & 0xFFu);
  capsule_set_birth(c, birth_tick);
  c->care_folded = 8;
  c->stage_hint = SQX_STAGE_EGG;
  c->ledger_len = 0;
  for (i = 0; i < SQX_LEDGER_BYTES; ++i)
    c->ledger[i] = 0;
  sqx_capsule_seal(c);
}

void sqx_capsule_seal(SqxCapsule *c) {
  c->crc8 = sqx_crc8((const uint8_t *)c, SQX_CAPSULE_SIZE - 1u);
}

int sqx_capsule_valid(const SqxCapsule *c) {
  if (c->magic[0] != SQX_MAGIC0 || c->magic[1] != SQX_MAGIC1)
    return 0;
  if (c->version != SQX_VERSION)
    return 0;
  if (c->ledger_len > SQX_LEDGER_MAX)
    return 0;
  return c->crc8 == sqx_crc8((const uint8_t *)c, SQX_CAPSULE_SIZE - 1u);
}

void sqx_fold_ledger(SqxCapsule *c, uint32_t now_tick) {
  SqxVitals v;
  uint8_t keep = 8;
  uint8_t i, src;

  sqx_query_vitals(c, now_tick, &v);
  c->care_folded = clamp15(
      (int)c->care_folded / 2
      + (int)v.happy / 4
      + (int)v.health / 4
      + (int)v.clean / 5);
  c->stage_hint = v.stage;

  if (c->ledger_len <= keep)
    return;

  src = (uint8_t)(c->ledger_len - keep);
  for (i = 0; i < keep; ++i)
    ledger_set(c, i, ledger_get(c, (uint8_t)(src + i)));
  c->ledger_len = keep;
  for (i = keep; i < SQX_LEDGER_MAX; ++i)
    ledger_set(c, i, SQX_OP_NOP);
  sqx_capsule_seal(c);
}

int sqx_push_op(SqxCapsule *c, uint8_t opcode) {
  if (c->ledger_len >= SQX_LEDGER_MAX) {
    /* fold using birth as approx now; caller should fold with real now first */
    sqx_fold_ledger(c, capsule_birth(c) + c->ledger_len);
  }
  if (c->ledger_len >= SQX_LEDGER_MAX)
    return 0;
  ledger_set(c, c->ledger_len, opcode);
  c->ledger_len++;
  sqx_capsule_seal(c);
  return 1;
}

int sqx_expand(const SqxCapsule *c, uint32_t now_tick,
               uint8_t query, uint8_t frame, void *out) {
  if (!sqx_capsule_valid(c) || !out)
    return 0;
  switch (query) {
    case SQX_Q_PHENOTYPE:
      sqx_query_phenotype(c, (SqxPhenotype *)out);
      return 1;
    case SQX_Q_SPRITE:
      sqx_query_sprite(c, now_tick, frame, (SqxSprite *)out);
      return 1;
    case SQX_Q_VITALS:
      sqx_query_vitals(c, now_tick, (SqxVitals *)out);
      return 1;
    case SQX_Q_STAGE: {
      uint8_t st;
      sqx_query_stage(c, now_tick, &st);
      *(uint8_t *)out = st;
      return 1;
    }
    case SQX_Q_NAME:
      sqx_query_name(c, (SqxName *)out);
      return 1;
    default:
      return 0;
  }
}
