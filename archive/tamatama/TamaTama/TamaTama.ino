/*
 * TamaTama — procedural Tamagotchi for Arduboy FX-C
 *
 * Build target: Arduboy Mini / FX-C (FX chip-select on HWB).
 * Requires Arduboy2 + ArduboyFX. Upload fxdata before first run.
 *
 * Core idea: SQX capsule (32 bytes) stores gene + care ledger;
 * sprites/vitals/names are expanded on query, not stored as blobs.
 */

#include "src/game.h"

Game game;

void setup() {
  game.begin();
}

void loop() {
  game.update();
  game.render();
}
