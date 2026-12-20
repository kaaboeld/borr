/* cc -std=c99 -Wall -Wextra -o /tmp/test_rpn \
 *    host/sqx_demo/test_rpn.c TamaTama/src/sqx_rpn.c -ITamaTama/src
 */
#include <stdio.h>
#include "sqx_rpn.h"

static int fail(const char *msg) {
  printf("FAIL %s\n", msg);
  return 1;
}

int main(void) {
  RpnCapsule c;
  int8_t z[4], obs[4];
  uint8_t vit[4], prior_v[4];
  uint16_t age;
  int matched = 0, surprises = 0, stored_before, pixels = 0;
  int x, y;

  if (sizeof(RpnCapsule) != RPN_CAPSULE_SIZE)
    return fail("capsule size");

  rpn_init(&c, 0xC0FFEEu, 0);
  if (!rpn_valid(&c))
    return fail("init crc");

  for (age = 0; age < 80; ++age) {
    uint8_t ch;
    rpn_prior(c.gene, age, z);
    ch = rpn_predict_channel(c.gene, age);
    obs[0] = z[0]; obs[1] = z[1]; obs[2] = z[2]; obs[3] = z[3];
    if ((age % 10u) != 0) {
      matched += (rpn_observe(&c, age, obs) == 0);
    } else {
      obs[ch] = rpn_clamp_z((int)obs[ch] + 6);
      if (rpn_observe(&c, age, obs))
        surprises++;
    }
  }

  stored_before = c.res_len;
  printf("events=80 matched_omitted=%d surprises=%d records=%d\n",
         matched, surprises, stored_before);
  printf("absolute nibble bytes=%d  rpn bytes=%u (capsule %u)\n",
         80 / 2, (unsigned)stored_before, (unsigned)sizeof(c));

  if (surprises < 4) return fail("expected surprises");
  if (stored_before != surprises) return fail("matched events leaked into the tape");
  if (stored_before >= 40) return fail("not denser than absolute nibbles");

  rpn_vitals(&c, 20, vit);
  rpn_prior(c.gene, 20, z);
  for (x = 0; x < 4; ++x)
    prior_v[x] = rpn_denorm_vital(z[x]);
  printf("at t=20 prior H=%u Y=%u P=%u C=%u\n",
         prior_v[0], prior_v[1], prior_v[2], prior_v[3]);
  printf("at t=20 recon H=%u Y=%u P=%u C=%u bias=%d\n",
         vit[0], vit[1], vit[2], vit[3], (int)c.bias);
  {
    uint8_t ch = rpn_predict_channel(c.gene, 0);
    int lifted = 0, untouched = 0;
    for (x = 0; x < 4; ++x) {
      if ((uint8_t)x == ch) lifted = (vit[x] > prior_v[x]);
      else if (vit[x] == prior_v[x]) untouched++;
    }
    if (!lifted) return fail("predicted channel did not rise");
    if (untouched < 1) return fail("residual spilled onto every channel");
  }

  {
    uint8_t before[4];
    rpn_vitals(&c, 40, before);
    rpn_renorm(&c);
    rpn_vitals(&c, 40, vit);
    printf("after renorm records=%u bias=%d\n", c.res_len, (int)c.bias);
    if (!rpn_valid(&c)) return fail("renorm crc");
    if (c.res_len != (uint8_t)stored_before) return fail("renorm dropped timing");
    if (c.bias == 0) return fail("renorm did not peel the mean");
    for (x = 0; x < 4; ++x)
      if (vit[x] != before[x]) return fail("renorm changed reconstruction");
  }

  c.du = 1;
  c.dv = -1;
  c.ds = 1;
  rpn_seal(&c);
  for (y = -64; y <= 64; y += 8) {
    for (x = -64; x <= 64; x += 8)
      pixels += rpn_pixel(&c, x, y, 2);
  }
  printf("pose pixels=%d\n", pixels);
  if (pixels < 8) return fail("sprite empty");

  printf("OK\n");
  return 0;
}
