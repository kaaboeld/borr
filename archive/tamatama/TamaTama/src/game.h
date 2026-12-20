#pragma once
#include <Arduboy2.h>
#include <ArduboyFX.h>
#include "sqx.h"

enum MenuId : uint8_t {
  MENU_FEED = 0,
  MENU_PLAY,
  MENU_CLEAN,
  MENU_MEDS,
  MENU_PET,
  MENU_SLEEP,
  MENU_SAVE,
  MENU_NEW,
  MENU_COUNT
};

struct __attribute__((packed)) SaveBlob {
  SqxCapsule capsule;
  uint8_t last_tick_le[4]; /* last wall tick when saved */
  uint8_t generation_le[2];
};

class Game {
public:
  void begin();
  void update();
  void render();

private:
  Arduboy2 a;
  SaveBlob save;
  bool dirty;
  uint8_t menu;
  uint8_t anim;
  uint32_t boot_millis;
  uint32_t tick_base; /* save.last_tick mirrored at boot */

  uint32_t now_tick() const;
  void hatch_new(uint32_t seed);
  void do_action(uint8_t menuId);
  void persist();
  bool restore();
};
