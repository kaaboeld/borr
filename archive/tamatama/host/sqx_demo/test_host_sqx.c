/* Host unit smoke-test for SQX (no Arduino). Build:
 *   cc -std=c99 -Wall -Wextra -o test_host_sqx \
 *      test_host_sqx.c ../../TamaTama/src/sqx.c -I../../TamaTama/src
 */
#include <stdio.h>
#include <string.h>
#include "sqx.h"

int main(void) {
  SqxCapsule c;
  SqxSprite spr;
  SqxVitals v;
  SqxName name;
  SqxPhenotype ph;
  uint8_t stage;
  int ok = 1;

  if (sizeof(SqxCapsule) != SQX_CAPSULE_SIZE) {
    printf("FAIL sizeof capsule=%zu want %u\n", sizeof(SqxCapsule), SQX_CAPSULE_SIZE);
    return 1;
  }

  sqx_capsule_init(&c, 0xDEADBEEFu, 10);
  if (!sqx_capsule_valid(&c)) {
    puts("FAIL init invalid");
    return 1;
  }

  sqx_push_op(&c, SQX_OP_FEED);
  sqx_push_op(&c, SQX_OP_PLAY);
  sqx_push_op(&c, SQX_OP_PET);

  if (!sqx_expand(&c, 50, SQX_Q_PHENOTYPE, 0, &ph)) ok = 0;
  if (!sqx_expand(&c, 50, SQX_Q_VITALS, 0, &v)) ok = 0;
  if (!sqx_expand(&c, 50, SQX_Q_STAGE, 0, &stage)) ok = 0;
  if (!sqx_expand(&c, 50, SQX_Q_NAME, 0, &name)) ok = 0;
  if (!sqx_expand(&c, 50, SQX_Q_SPRITE, 3, &spr)) ok = 0;

  printf("phenotype body=%u eyes=%u ears=%u pattern=%u\n",
         ph.body, ph.eyes, ph.ears, ph.pattern);
  printf("vitals H=%u Y=%u P=%u C=%u age=%u stage=%u mood=%u\n",
         v.hunger, v.happy, v.health, v.clean, v.age, v.stage, v.mood);
  printf("name %c%c%c%c stage_q=%u sprite=%ux%u\n",
         'A' + name.glyphs[0], 'A' + name.glyphs[1],
         'A' + name.glyphs[2], 'A' + name.glyphs[3],
         stage, spr.w, spr.h);

  /* ASCII dump */
  for (uint8_t y = 0; y < spr.h; ++y) {
    for (uint8_t x = 0; x < spr.w; ++x) {
      uint16_t idx = (uint16_t)y * spr.w + x;
      uint8_t bit = (uint8_t)(7u - (idx & 7u));
      putchar((spr.pixels[idx >> 3] & (1u << bit)) ? '#' : '.');
    }
    putchar('\n');
  }

  puts(ok ? "OK" : "FAIL");
  return ok ? 0 : 1;
}
