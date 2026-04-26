# NeoPixel (WS2812) LED Template — Teensy 4.1

Standalone template for driving WS2812 / NeoPixel LED strips via FlexIO on the Teensy 4.1. Supports up to 8 strips time-multiplexed across FlexIO1 and FlexIO3.

## Hardware

- Teensy 4.1
- Up to 8 WS2812 LED strips (default: 16 LEDs per strip)
- Level shifter (active-low OE, active-high DIR)
- External 5V power supply for the LEDs

## Pins Used

| Function | Teensy Pin | Notes   |
| -------- | ---------- | ------- |
| Strip 0  | 33         | FlexIO1 |
| Strip 1  | 34         | FlexIO3 |
| Strip 2  | 35         | FlexIO3 |
| Strip 3  | 36         | FlexIO3 |
| Strip 4  | 37         | FlexIO3 |
| Strip 5  | 38         | FlexIO3 |
| Strip 6  | 39         | FlexIO3 |
| Strip 7  | 40         | FlexIO3 |

## What It Does

Cycles through red, green, blue, and white, lighting one pixel at a time across all 8 strips. Logs status over USB serial.

## Build & Flash

```bash
cargo objcopy --release -- -O ihex target/neopixel-template.hex
teensy_loader_cli --mcu=TEENSY41 -w target/neopixel-template.hex -v
```

## USB Serial Monitor

```bash
screen /dev/cu.usbmodem* 115200
```

**Note:** The WS2812 driver disables interrupts during bit-banging. A 2-second startup delay is included so USB can enumerate before LED writes begin.

## Dependencies

- `teensy4-bsp` — Board support package
- `ws2812-flexio` — WS2812 driver using FlexIO
- `imxrt-log` — USB serial logging
- `rtic` v2 — Real-time task framework
