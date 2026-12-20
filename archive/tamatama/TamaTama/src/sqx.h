#pragma once
/*
 * SQX — Seed-Query Expansion codec
 * Capsule is 32 bytes. Answers are expanded on demand from gene + ledger.
 */

#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

#define SQX_MAGIC0          0x53u /* 'S' */
#define SQX_MAGIC1          0x58u /* 'X' */
#define SQX_VERSION         1u
#define SQX_CAPSULE_SIZE    32u
#define SQX_GENE_SIZE       8u
#define SQX_LEDGER_BYTES    12u
#define SQX_LEDGER_MAX      24u /* 2 nibbles per ledger byte */
#define SQX_SPRITE_W        16u
#define SQX_SPRITE_H        16u
#define SQX_SPRITE_BYTES    ((SQX_SPRITE_W * SQX_SPRITE_H) / 8u) /* 32 */

enum SqxOpcode {
  SQX_OP_NOP      = 0,
  SQX_OP_FEED     = 1,
  SQX_OP_PLAY     = 2,
  SQX_OP_CLEAN    = 3,
  SQX_OP_MEDICINE = 4,
  SQX_OP_SLEEP    = 5,
  SQX_OP_SCOLD    = 6,
  SQX_OP_PET      = 7,
  SQX_OP_SKIP0    = 8,  /* age += 1 */
  SQX_OP_SKIP1    = 9,  /* age += 2 */
  SQX_OP_SKIP2    = 10, /* age += 4 */
  SQX_OP_SKIP3    = 11, /* age += 8 */
  SQX_OP_SKIP4    = 12, /* age += 16 */
  SQX_OP_SKIP5    = 13, /* age += 32 */
  SQX_OP_SKIP6    = 14, /* age += 64 */
  SQX_OP_SKIP7    = 15  /* age += 128 */
};

enum SqxStage {
  SQX_STAGE_EGG   = 0,
  SQX_STAGE_BABY  = 1,
  SQX_STAGE_CHILD = 2,
  SQX_STAGE_TEEN  = 3,
  SQX_STAGE_ADULT = 4,
  SQX_STAGE_SICK  = 5,
  SQX_STAGE_GHOST = 6
};

enum SqxQuery {
  SQX_Q_PHENOTYPE = 1,
  SQX_Q_SPRITE    = 2,
  SQX_Q_VITALS    = 3,
  SQX_Q_STAGE     = 4,
  SQX_Q_NAME      = 5
};

typedef struct __attribute__((packed)) {
  uint8_t magic[2];
  uint8_t version;
  uint8_t flags;
  uint8_t gene[SQX_GENE_SIZE];
  uint8_t birth_tick_le[4]; /* little-endian uint32 */
  uint8_t care_folded;
  uint8_t stage_hint;
  uint8_t ledger_len;
  uint8_t ledger[SQX_LEDGER_BYTES];
  uint8_t crc8;
} SqxCapsule;

typedef struct {
  uint8_t body;      /* 0..7 silhouette */
  uint8_t eyes;      /* 0..7 */
  uint8_t ears;      /* 0..7 */
  uint8_t pattern;   /* 0..7 fill motif */
  uint8_t temper;    /* 0..15 personality */
  uint8_t appetite;  /* 0..15 decay bias */
  uint8_t resilience;/* 0..15 health bias */
  uint8_t hue_bits;  /* reserved for FX dither style */
} SqxPhenotype;

typedef struct {
  uint8_t hunger;  /* 0..15, 0 = starving */
  uint8_t happy;   /* 0..15 */
  uint8_t health;  /* 0..15 */
  uint8_t clean;   /* 0..15 */
  uint16_t age;    /* abstract age units */
  uint8_t stage;   /* SqxStage */
  uint8_t mood;    /* 0 calm, 1 hungry, 2 sad, 3 sick, 4 joy */
} SqxVitals;

typedef struct {
  uint8_t glyphs[4]; /* 0..25 letter-like indices */
} SqxName;

typedef struct {
  uint8_t pixels[SQX_SPRITE_BYTES]; /* row-major 1bpp, MSB left */
  uint8_t w;
  uint8_t h;
} SqxSprite;

/* --- capsule lifecycle --- */
void sqx_capsule_init(SqxCapsule *c, uint32_t seed, uint32_t birth_tick);
int  sqx_capsule_valid(const SqxCapsule *c);
void sqx_capsule_seal(SqxCapsule *c); /* recompute crc8 */
uint8_t sqx_crc8(const uint8_t *data, size_t len);

/* --- mutations (encoder side) --- */
int  sqx_push_op(SqxCapsule *c, uint8_t opcode); /* folds if full */
void sqx_fold_ledger(SqxCapsule *c, uint32_t now_tick);

/* --- queries (decoder side) --- */
void sqx_query_phenotype(const SqxCapsule *c, SqxPhenotype *out);
void sqx_query_vitals(const SqxCapsule *c, uint32_t now_tick, SqxVitals *out);
void sqx_query_stage(const SqxCapsule *c, uint32_t now_tick, uint8_t *stage);
void sqx_query_name(const SqxCapsule *c, SqxName *out);
void sqx_query_sprite(const SqxCapsule *c, uint32_t now_tick,
                      uint8_t frame, SqxSprite *out);

/* generic dispatcher; out points to type matching query */
int sqx_expand(const SqxCapsule *c, uint32_t now_tick,
               uint8_t query, uint8_t frame, void *out);

#ifdef __cplusplus
}
#endif
