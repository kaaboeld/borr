# Arduboy FX-C — constraints for TamaTama

## Hardware

| Part        | Spec                                              |
|-------------|---------------------------------------------------|
| MCU         | ATmega32u4 @ 16 MHz                               |
| Prog flash  | 32 KB (≈29 KB after FX bootloader)                |
| SRAM        | 2.5 KB (Arduboy2 keeps 1 KB frame buffer)         |
| EEPROM      | 1 KB (first 16 B reserved by Arduboy2)            |
| FX flash    | 16 MB SPI (page erase 4 KB)                       |
| Display     | 128×64 1-bit OLED                                 |
| Input       | 6 buttons (d-pad + A/B)                           |
| Sound       | Piezo                                             |
| USB         | USB-C; i2c link on SBU pins                       |

Source: [arduboy.com FX-C](https://www.arduboy.com/shop/p/arduboy-fx-c), community docs.

## FX-C vs FX

FX-C is electrically like **Arduboy Mini** for the FX chip-select pin (**HWB**),
not classic FX (**SDA**). FX-aware sketches must be built for the Mini / FX-C
target. Wrong CS pin → glitches or no FX data.

## Persistence choices in this project

1. **Primary save:** 32-byte SQX capsule via `FX::saveGameState` / `loadGameState`
   in a `savesection` of `fxdata.txt` (4 KB save page, wear-aware append).
2. **Optional mirror:** CRC of last save in EEPROM for quick validity probe
   (not required for play).

## Build notes

- Board: Arduboy / homemade package with **Mini** or FX-C CS mapping.
- Libraries: `Arduboy2`, `ArduboyFX`.
- Upload game `.hex` as usual; build & upload `fxdata` separately
  (`fxdata-build` / IDE plugin) so the save page exists.
