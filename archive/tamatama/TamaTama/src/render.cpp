#include "render.h"

void draw_sqx_sprite(Arduboy2 &a, int16_t x, int16_t y, const SqxSprite &spr) {
  for (uint8_t py = 0; py < spr.h; ++py) {
    for (uint8_t px = 0; px < spr.w; ++px) {
      uint16_t bitIndex = (uint16_t)py * spr.w + px;
      uint8_t byte = spr.pixels[bitIndex >> 3];
      uint8_t bit = (uint8_t)(7u - (bitIndex & 7u));
      if (byte & (1u << bit))
        a.drawPixel(x + px, y + py);
    }
  }
}

void draw_vitals_bar(Arduboy2 &a, int16_t x, int16_t y, const char *label, uint8_t value) {
  a.setCursor(x, y);
  a.print(label);
  a.drawRect(x + 10, y, 34, 6);
  uint8_t w = (uint8_t)((value * 32u) / 15u);
  if (w)
    a.fillRect(x + 11, y + 1, w, 4);
}

void draw_name(Arduboy2 &a, int16_t x, int16_t y, const SqxName &name) {
  a.setCursor(x, y);
  for (uint8_t i = 0; i < 4; ++i)
    a.write((uint8_t)('A' + name.glyphs[i]));
}

const char *stage_name(uint8_t stage) {
  switch (stage) {
    case SQX_STAGE_EGG:   return "EGG";
    case SQX_STAGE_BABY:  return "BABY";
    case SQX_STAGE_CHILD: return "KID";
    case SQX_STAGE_TEEN:  return "TEEN";
    case SQX_STAGE_ADULT: return "ADULT";
    case SQX_STAGE_SICK:  return "SICK";
    case SQX_STAGE_GHOST: return "GHOST";
    default: return "?";
  }
}
