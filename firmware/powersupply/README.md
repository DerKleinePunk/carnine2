# Power supply firmware

Firmware of the vehicle power supply: ignition (KL15), power-on and
shutdown timing, alive watchdog and the three relays. It runs on the
AuPrV1_1 module (ATmega88P) and, in its own build, on the controller of the
CarNine motherboard (ATmega168). Boards, protocol and states are described
in [docs/23-power-supply.md](../../docs/23-power-supply.md).

Taken over from
[DerKleinePunk/carnine](https://github.com/DerKleinePunk/carnine)
`src/powersupply/RaspberryPower/` at a84e9fa (2023-03-12), version V2.2.12.

**V2.3.0** (2026-09-25): the Pi gets 60 s instead of 30 s to boot
(`PI_BOOT_TIME`), and RUN starts with the alive counter at 3 instead of 1
(`PI_ALIVE_ON_RUN`), so a Pi that has not sent `+` yet has 3 s of grace
instead of 1.
**V2.4.1** (2026-10-16): PIBOOT ends as soon as the Pi has sent two `+`
in it (the backend sends one a second from its start), so RUN, and with it
the watchdog, ignition off with 15 s, the battery protection and the
amplifier on Rel3, starts about 25 s after the Pi gets power instead of
60 s. Only `+` counts, and only from the start of each PIBOOT, so line noise
or the signs of life of the last run cannot end it before the Pi has
booted. A silent Pi still gets the full 60 s.

**V2.4.0** (2026-10-16):
- Ignition off during PIBOOT now gives the Pi its 15 s to shut down once
  PIBOOT ends. Before, `powerOffTimer` was still 0 and the next pass cut the
  Pi's power without a shutdown.
- A lone `*` (line noise) waits at most 20 ms for its digit, then NACK.
  Before, it waited for ever; the hardware watchdog reset the chip and every
  relay dropped.
- `U`/`u` enters the bootloader only in IDLE or POWERON, while the Pi has no
  power; otherwise NACK. **Flash with the ignition off.**
- KL15 counts as off only after 1 s without a break (on counts at once), so
  a short dip no longer starts the irreversible POWEROFF.
- Battery protection: in RUN, 60 s in a row below 11.8 V start POWEROFF
  (15 s, the backend shuts the Pi down as on ignition off). With the engine
  running the voltage stays above ~13.2 V, and the starter's dip lasts only
  seconds. Afterwards the supply keeps the Pi off until the ignition was off
  or the voltage reaches 13.0 V (engine started); without that lock it would
  power the Pi up again at once. The limit is `B` plus three digits in
  0.1 V (`B118`, 9.0–14.0 V), `B000` switches it off; stored in EEPROM
  byte 3. Measuring error, not settled: with V2.3.0 carnine-pc's module
  reported 13.1–13.2 V while the multimeter showed 13.3 V at KL30
  (2026-10-16); after flashing V2.4.0 it reports 13.3 V on the same bench
  supply. Whether the debug output's load made the difference is open;
  comparing reported and measured voltage at a few points on the bench
  supply settles it.
- Debug output is off by default. The first start of V2.4.0 switches it off
  once on a module that ran an older version and sets the battery limit to
  11.8 V (EEPROM byte 2 = `0x02` marks that); `#` switches debug output on
  again for good.

Authors: Marcus Borst, Michael Nenninger.

## Build

```sh
./build.sh                    # AuPrV1_1: build/RaspberryPower.bin, .hex, .eep, .lss, .map
./build.sh BOARD=motherboard  # motherboard: the same in build/motherboard/
./build.sh clean
```

`build.sh` uses an installed `avr-gcc` (Debian/Ubuntu:
`sudo apt install gcc-avr avr-libc binutils-avr make`) and otherwise builds
in a Debian container with podman or docker. 8 MHz, `-Os`; the firmware
uses about 4.8 KB of the 8 KB flash of the ATmega88P (AuPrV1_1, the
default) and about 5.2 KB of the 16 KB of the ATmega168 (motherboard;
CI build of c49ad00).

`BOARD=motherboard` builds for the ATmega168 with `-DBOARD_MOTHERBOARD`.
That switches the pins that differ on the motherboard (Dig3 on PD6, the
amplifier on PD4, the fan on PB2 with the Pi's power), reads KL15 on ADC4
and does not read PC0 as "USB attached"; the table is in
[docs/23, On the motherboard](../../docs/23-power-supply.md#on-the-motherboard).
The AuPrV1_1 build stays byte for byte the same.

The CI builds both and keeps them in the artifact `powersupply-firmware` as
`RaspberryPower-auprv1-atmega88p.bin` and
`RaspberryPower-motherboard-atmega168.bin`, with a `SHA256SUMS`.

The current compiler warns `-Wstringop-overflow` for every `SendString` call,
because the functions are declared with `char s[50]` parameters. That is
harmless: an array parameter is a pointer, and the strings are
zero-terminated. The warnings stay until the code is touched anyway.

## Tests

```sh
./build.sh test     # or: make test; runs the tests for both boards
```

`tests/firmware_test.c` compiles `RaspberryPower.c` and `serial.c` unchanged
with the host's `cc` against stand-ins for the AVR headers (`tests/fake/`):
registers are plain variables, each pass of the main loop gets one
millisecond tick, and the hardware watchdog (about 125 ms) and `cli()` in
`ResetTheChip()` count as a chip reset. The tests drive ignition, Dig3 and
the serial line and check relays, states and answers. They run once for
each board (142 checks for the AuPrV1_1, 168 for the motherboard, which
adds its pins, KL15 on ADC4 and the switch-off without sleeping). CI runs
them.

## Flash

The `.bin` goes onto the chip with the Windows flashing tool through the
bootloader on the serial line: copy the file to the Windows machine and
write it from there. **Take the file for the chip on the board:**
`build/RaspberryPower.bin` (ATmega88P) for the AuPrV1_1,
`build/motherboard/RaspberryPower.bin` (ATmega168) for the motherboard.
The bootloader's `GetInfo` names the chip. A file for the 88 on the 168
answers `Start` with `OK` and then hangs at the first interrupt (seen
2026-12-01). The 168 has 128-byte flash pages, the 88 64-byte ones; if the
flashing tool has a setting for the chip, set it to the one on the board. How the bootloader itself is put on or
updated is a separate topic and not part of this firmware.

**Into the bootloader:** the command `U` or `u` on the serial line
(`Interpret()` → `SwitchToBootLoaderOperation()` in `RaspberryPower.c`)
waits a moment and resets the chip through the watchdog (`ResetTheChip()`);
after the reset the bootloader runs for a short time. The command gets no
ACK. With debug output on, and only while `USB_Connected()` reads pin PC0
as high, the firmware first sends "Reboot for Bootloader".

**Bootloader commands** (tried 2026-10-23 on carnine-pc): text lines ending
in CR at 38400 baud. `GetInfo` answers `CarPC Powerunit`, `ATMega88` (on
the motherboard `ATMega168`), `v0.1`;
`Start` answers `OK` and starts the firmware at once; an empty line answers
`Error`. The commands for writing the flash are only known from the Windows
flashing tool. The bootloader's source is not available; details in
docs/23-power-supply.md, "The bootloader's commands".

**The bootloader stays while bytes come in** (2026-10-21, carnine-pc): after
a reset it starts the firmware only once RX has been quiet for about 4 s, so
a Pi that keeps sending `+` holds it there; with debug output on, "Startup
V2.4.1" came about 4 s after the Pi stopped. The backend therefore sends no
`+` to a silent supply last seen outside PIBOOT and RUN, and since
2026-10-23 it sends every silent supply `Start` at once and then every 5 s,
which ends the wait (docs/23-power-supply.md, Flashing).

Note: the firmware keeps two settings in the EEPROM (debug output, power-on
delay) and writes defaults there on first start; flashing the program does
not reset them.
