#include "game.h"
#include "render.h"
#include "../fxdata/fxdata.h"

static const char *MENU_LABEL[MENU_COUNT] = {
  "Feed", "Play", "Clean", "Meds", "Pet", "Sleep", "Save", "New"
};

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

static uint16_t rd_le16(const uint8_t *p) {
  return (uint16_t)p[0] | ((uint16_t)p[1] << 8);
}

static void wr_le16(uint8_t *p, uint16_t v) {
  p[0] = (uint8_t)(v);
  p[1] = (uint8_t)(v >> 8);
}

void Game::begin() {
  a.begin();
  a.setFrameRate(30);
  FX::begin(FX_DATA_PAGE, FX_SAVE_PAGE);

  boot_millis = millis();
  dirty = false;
  menu = MENU_FEED;
  anim = 0;
  wr_le16(save.generation_le, 0);
  wr_le32(save.last_tick_le, 0);

  if (!restore()) {
    hatch_new((uint32_t)micros() ^ 0xA11CEu);
    persist();
  }
  tick_base = rd_le32(save.last_tick_le);
}

uint32_t Game::now_tick() const {
  /* ~1 tick per 8 seconds of wall time while powered */
  uint32_t elapsed_s = (millis() - boot_millis) / 1000UL;
  return tick_base + (elapsed_s / 8UL);
}

void Game::hatch_new(uint32_t seed) {
  uint32_t t = now_tick();
  uint16_t gen = (uint16_t)(rd_le16(save.generation_le) + 1u);
  sqx_capsule_init(&save.capsule, seed, t);
  wr_le32(save.last_tick_le, t);
  wr_le16(save.generation_le, gen);
  dirty = true;
}

bool Game::restore() {
  SaveBlob tmp;
  if (!FX::loadGameState((uint8_t *)&tmp, sizeof(tmp)))
    return false;
  if (!sqx_capsule_valid(&tmp.capsule))
    return false;
  save = tmp;
  return true;
}

void Game::persist() {
  wr_le32(save.last_tick_le, now_tick());
  sqx_capsule_seal(&save.capsule);
  FX::saveGameState((uint8_t *)&save, sizeof(save));
  dirty = false;
}

void Game::do_action(uint8_t menuId) {
  uint32_t t = now_tick();
  switch (menuId) {
    case MENU_FEED:  sqx_push_op(&save.capsule, SQX_OP_FEED); break;
    case MENU_PLAY:  sqx_push_op(&save.capsule, SQX_OP_PLAY); break;
    case MENU_CLEAN: sqx_push_op(&save.capsule, SQX_OP_CLEAN); break;
    case MENU_MEDS:  sqx_push_op(&save.capsule, SQX_OP_MEDICINE); break;
    case MENU_PET:   sqx_push_op(&save.capsule, SQX_OP_PET); break;
    case MENU_SLEEP: sqx_push_op(&save.capsule, SQX_OP_SLEEP); break;
    case MENU_SAVE:  persist(); return;
    case MENU_NEW:   hatch_new((uint32_t)micros()); persist(); return;
    default: return;
  }
  if (save.capsule.ledger_len >= SQX_LEDGER_MAX)
    sqx_fold_ledger(&save.capsule, t);
  dirty = true;
}

void Game::update() {
  if (!a.nextFrame())
    return;

  a.pollButtons();
  anim++;

  if (a.justPressed(LEFT_BUTTON)) {
    if (menu == 0) menu = MENU_COUNT - 1;
    else menu--;
  }
  if (a.justPressed(RIGHT_BUTTON)) {
    menu++;
    if (menu >= MENU_COUNT) menu = 0;
  }
  if (a.justPressed(A_BUTTON))
    do_action(menu);
  if (a.justPressed(B_BUTTON))
    persist();

  static uint8_t save_cd;
  if (dirty) {
    if (++save_cd >= 90) {
      persist();
      save_cd = 0;
    }
  } else {
    save_cd = 0;
  }
}

void Game::render() {
  SqxVitals vitals;
  SqxSprite spr;
  SqxName name;
  uint32_t t = now_tick();

  sqx_query_vitals(&save.capsule, t, &vitals);
  sqx_query_sprite(&save.capsule, t, anim, &spr);
  sqx_query_name(&save.capsule, &name);

  a.clear();

  a.setCursor(2, 0);
  a.print(F("TamaTama"));
  a.setCursor(70, 0);
  a.print(F("g"));
  a.print(rd_le16(save.generation_le));

  draw_name(a, 2, 10, name);
  a.setCursor(40, 10);
  a.print(stage_name(vitals.stage));

  for (uint8_t py = 0; py < spr.h; ++py) {
    for (uint8_t px = 0; px < spr.w; ++px) {
      uint16_t bitIndex = (uint16_t)py * spr.w + px;
      uint8_t byte = spr.pixels[bitIndex >> 3];
      uint8_t bit = (uint8_t)(7u - (bitIndex & 7u));
      if (byte & (1u << bit)) {
        int16_t sx = 16 + (int16_t)px * 2;
        int16_t sy = 20 + (int16_t)py * 2;
        a.drawPixel(sx, sy);
        a.drawPixel(sx + 1, sy);
        a.drawPixel(sx, sy + 1);
        a.drawPixel(sx + 1, sy + 1);
      }
    }
  }

  draw_vitals_bar(a, 70, 18, "H", vitals.hunger);
  draw_vitals_bar(a, 70, 26, "Y", vitals.happy);
  draw_vitals_bar(a, 70, 34, "P", vitals.health);
  draw_vitals_bar(a, 70, 42, "C", vitals.clean);

  a.setCursor(2, 56);
  a.print('<');
  a.print(MENU_LABEL[menu]);
  a.print('>');
  if (dirty) {
    a.setCursor(110, 56);
    a.print('*');
  }

  FX::display(CLEAR_BUFFER);
}
