#pragma once
/*
 * SQX-RPN — relative procedural coding with a following normalization.
 * Answers are Prior(gene, query, t) + scaled residual, then range-normalized.
 * See docs/SQX-RPN.md.
 */

#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RPN_MAGIC0       0x53u
#define RPN_MAGIC1       0x58u
#define RPN_VERSION      2u
#define RPN_CAPSULE_SIZE 32u
#define RPN_GENE_SIZE    8u
#define RPN_RES_BYTES    10u
#define RPN_RES_MAX      10u /* one (dt,q) pair per byte */
#define RPN_Z_MIN        (-8)
#define RPN_Z_MAX        7

typedef struct __attribute__((packed)) {
  uint8_t magic[2];
  uint8_t version;
  uint8_t flags;
  uint8_t gene[RPN_GENE_SIZE];
  uint8_t birth_tick_le[4];
  int8_t bias; /* peeled mean of residuals, in q-units */
  int8_t du;   /* pose, relative to canonical body, -7..7 */
  int8_t dv;
  int8_t ds;
  uint8_t res_len;
  uint8_t res[RPN_RES_BYTES]; /* high nibble: dt 0..15; low nibble: q as int4 */
  uint8_t crc8;
} RpnCapsule;

/* Procedural prior in normalized vital space z ∈ [-8, +7]. */
void rpn_prior(const uint8_t gene[RPN_GENE_SIZE], uint16_t age, int8_t z[4]);

/* Channel the prior currently "asks" to be cared for. Not stored. */
uint8_t rpn_predict_channel(const uint8_t gene[RPN_GENE_SIZE], uint16_t age);

/* Quantizer step from the gene. Not stored. */
uint8_t rpn_sigma(const uint8_t gene[RPN_GENE_SIZE]);

int8_t rpn_clamp_z(int v);
int8_t rpn_quantize(int z_obs, int z_prior, uint8_t sigma);
uint8_t rpn_denorm_vital(int z); /* z → 0..15 */

void rpn_init(RpnCapsule *c, uint32_t seed, uint32_t birth_tick);
void rpn_seal(RpnCapsule *c);
int rpn_valid(const RpnCapsule *c);
uint32_t rpn_birth(const RpnCapsule *c);

/*
 * Observe four normalized vitals at `age`.
 * Writes a residual only when the predicted channel disagrees with the prior.
 * Returns 1 if a surprise was stored, 0 if it matched (or was folded away).
 */
int rpn_observe(RpnCapsule *c, uint16_t age, const int8_t z_obs[4]);

/* Peel the mean residual into `bias` and re-center the tape. */
void rpn_renorm(RpnCapsule *c);

/* Reconstruct game-scale vitals (0..15) at `age`. */
void rpn_vitals(const RpnCapsule *c, uint16_t age, uint8_t out[4]);

/*
 * Relative sprite test. (u,v) are centered pixels in -128..127 (−1..+1).
 * Pose (du,dv,ds) shifts that frame before the gene's implicit shape.
 * Returns 1 if the pixel is on.
 */
int rpn_pixel(const RpnCapsule *c, int u, int v, uint8_t stage);

#ifdef __cplusplus
}
#endif
