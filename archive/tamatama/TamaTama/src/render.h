#pragma once
#include <Arduboy2.h>
#include "sqx.h"

void draw_sqx_sprite(Arduboy2 &a, int16_t x, int16_t y, const SqxSprite &spr);
void draw_vitals_bar(Arduboy2 &a, int16_t x, int16_t y, const char *label, uint8_t value);
void draw_name(Arduboy2 &a, int16_t x, int16_t y, const SqxName &name);
const char *stage_name(uint8_t stage);
