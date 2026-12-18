# 24 – CAN Adapter (MCP2515 on SPI0)

**Status:** preparation (2026-09-27). No CAN adapter is chosen yet. Since
#137 (535b827, 2026-12-18) the backend can read the reverse gear from one
CAN message on any SocketCAN interface, see
[Reverse gear from CAN](#reverse-gear-from-can); nothing else in carnine2
talks CAN yet. This page fixes the pins so that nothing else takes them,
and collects what is needed to bring up `can0` once an adapter is chosen. Open points are marked **TODO**. They
depend on the car and on the module bought for it, so they are found out
before fitting, not guessed here.

## Why

[07 – Deployment View](07-deployment.md) names an MCP2515 on SPI as one way
to reach the vehicle's CAN bus. The Pi already uses several GPIOs for the
[power supply](23-power-supply.md), so the CAN pins are reserved now.

## The MCP2515

From the Microchip data sheet (DS20001801J):

- Stand-alone CAN controller, CAN 2.0B up to 1 Mb/s, standard and extended
  frames, two receive buffers, six 29-bit filters and two masks.
- SPI interface up to 10 MHz, SPI modes 0,0 and 1,1.
- Supply 2.7–5.5 V.
- Clock from a crystal or an external clock: up to 25 MHz at 2.7–5.5 V,
  up to 40 MHz at 4.5–5.5 V. The data sheet lists 4, 8, 16 and 20 MHz
  crystals as tested.
- One general interrupt output **INT**, active low.
- It is only the controller. The bus lines CANH/CANL need a separate
  transceiver (XCVR in figure 1-2 of the data sheet); modules usually
  carry one.
- Loopback mode sends frames from the transmit to the receive buffers
  without putting anything on the bus, for development and testing.

## Pins on the Pi 4

The adapter sits on SPI0, chip select CE0, with its interrupt on
**GPIO 25**. Michael fixed GPIO 25 on 2026-09-27.

| Signal | GPIO | Header pin | MCP2515 pin |
|---|---|---|---|
| MOSI | GPIO 10 | 19 | SI |
| MISO | GPIO 9 | 21 | SO |
| SCLK | GPIO 11 | 23 | SCK |
| CE0 | GPIO 8 | 24 | CS |
| Interrupt | GPIO 25 | 22 | INT |
| GND | – | e.g. 20 | VSS |
| 3.3 V (only for a module on 3.3 V, see [Levels](#levels)) | – | e.g. 17 | VDD |

SPI0 pin mapping from the Raspberry Pi documentation. CE1 (GPIO 7, pin 26)
stays free for a second device on SPI0. Pin 1, the other 3.3 V pin, feeds Michael's IO board;
pins 17 and 20 are kept free for the adapter (2026-10-06).

These pins do not collide with what carnine2 already uses:

- uart5 to the power supply on GPIO 12/13 (pins 32/33),
- `gpio-poweroff` on GPIO 5 (pin 29),
- the CPU fan on pins 4 (5 V) and 6 (GND) on both test units,
- hardware PWM on GPIO 18 (pin 12, case fan) and GPIO 19 (pin 35, display
  backlight), `pwm-2chan` in the image,
- I2C on GPIO 2/3 (`dtparam=i2c_arm=on` in the image), with the IO board at
  0x20 and the DS3231 clock at 0x68/0x57; keep it free,
- GPIO 0/1 are reserved for a HAT ID EEPROM.
- the reverse gear input on GPIO 26 (pin 37), see
  [below](#reverse-gear-input-gpio-26).

uart4 would sit on GPIO 8/9 and is therefore not used; see
[Wiring to the Pi 4](23-power-supply.md#wiring-to-the-pi-4).

### Levels

The Pi's GPIOs are 3.3 V: outputs drive 3.3 V, and inputs take 3.3 V, not
5 V (Raspberry Pi documentation, "GPIO and the 40-pin header"). From the
MCP2515 data sheet (table 13-1):

- SO and INT drive close to the MCP2515's own supply (VOH = VDD − 0.5 V
  and VDD − 0.7 V). With VDD = 5 V they would put about 5 V on GPIO 9 and
  GPIO 25.
- SCK, CS and SI need 0.7 × VDD as high level, 3.5 V at VDD = 5 V, more
  than the Pi's 3.3 V.

An MCP2515 at 3.3 V fits the Pi directly. At 5 V it needs level shifting
on these lines.

**TODO (vehicle-dependent, find out before fitting):** which module is
used, whether its MCP2515 runs on 3.3 V or 5 V, and whether its transceiver
needs 5 V. That decides whether level shifting is needed.

## Device tree

The overlay `mcp2515-can0` (Raspberry Pi overlay README) configures an
MCP2515 on spi0.0:

```
dtoverlay=mcp2515-can0,oscillator=<Hz>,interrupt=25
```

| Parameter | Meaning | Default in the overlay source |
|---|---|---|
| `oscillator` | clock frequency of the CAN controller in Hz | 16000000 |
| `spimaxfrequency` | maximum SPI clock in Hz | 10000000 |
| `interrupt` | GPIO of the interrupt line | 25 |

- The defaults come from `mcp2515-can0-overlay.dts`; GPIO 25 is already
  the default, `interrupt=25` only makes it visible.
- The overlay switches SPI0 on itself and disables `spidev0.0`, so no
  `dtparam=spi=on` is needed for it.
- The generic overlay `mcp2515` does the same with `spi0-0` and the
  parameter `speed` instead of `spimaxfrequency`.
- `oscillator` must match the crystal on the module. A wrong value gives
  a wrong bit rate, and the adapter then cannot talk to the bus.

**TODO (vehicle-dependent, find out before fitting):** the crystal on the
chosen module (e.g. 8 or 16 MHz). It gives `oscillator=`.

The image does not load the overlay today.

## Bringing up can0

The SocketCAN commands below come from the kernel documentation
("SocketCAN – Controller Area Network", section on netlink). The bit rate
must be set before the interface goes up:

```bash
ip link set can0 up type can bitrate <bit/s>
ip -details link show can0
```

- `restart-ms 100` restarts the controller automatically after bus-off.
- `ip -details link show can0` shows state, bit timing and the clock the
  driver uses; it must match `oscillator=`.
- [07 – Deployment View](07-deployment.md) has an example with 500000.

**TODO (vehicle-dependent, find out before fitting):** the bit rate of the
bus and where it is tapped. 07 says "500 kbps or 1 Mbps (vehicle-specific)";
it differs from car to car and between the buses of one car.

## Testing

`candump` and `cansend` come from [can-utils](https://github.com/linux-can/can-utils).
The image does not install the package.

Without a bus, in the controller's loopback mode:

```bash
ip link set can0 down
ip link set can0 type can bitrate 500000 loopback on
ip link set can0 up
candump can0 &
cansend can0 123#DEADBEEF
```

`candump` shows the frame although nothing goes out on the bus. The kernel
driver `mcp251x` supports loopback, listen-only and triple sampling. This tests
SPI, interrupt and driver. The bit rate here is only an example, loopback
does not need the right one. For the real bus, bring the interface up again
with `loopback off`.

On the bus, first listen only, so a wrong bit rate does not disturb the
car:

```bash
ip link set can0 down
ip link set can0 type can bitrate <bit/s> listen-only on
ip link set can0 up
candump can0
```

`cansend` frame format: `<can_id>#<data>`, e.g. `123#DEADBEEF`
(usage text of `cansend`).

Without any adapter, a virtual interface `vcan0` does for the software.
`resources/tools/can/vcan-test.sh` creates one in a user and network
namespace of its own and runs the backend's CAN tests against it, without
root; CI does the same with `sudo` on every push.

## Reverse gear from CAN

`[reverse_gear] source = "can"` (#137) reads the gear from a bit field of
one message: `data[can_byte] & can_mask == can_value` means in. Interface,
identifier (11 or 29 bit), byte, mask, value and the timeout come from the
configuration, because they depend on the car; configuration and rules in
[07 – Reversing camera](07-deployment.md#reversing-camera).

- The backend opens a raw SocketCAN socket on `can_interface` (default
  `can0`) with a kernel filter on the identifier. It does not set the bit
  rate or bring the interface up; that is done as in
  [Bringing up can0](#bringing-up-can0).
- No message for `timeout_ms` (default 500 ms) makes the gear unknown,
  never out.
- It only listens; it never sends on the bus.

**TODO (vehicle-dependent, find out before fitting):** which message
carries the reverse gear in the car, in which byte and bits, and how often
it comes (the timeout must be longer than its interval). `candump` in
listen-only mode while putting the gear in and out shows it.

## Reverse gear input (GPIO 26)

Where the car's CAN bus is not read, the reverse gear comes from a GPIO
input (#137; Michael fixed GPIO 26 on 2026-11-20). The backend side is in place,
configured with `[reverse_gear]` (see
[07 – Reversing camera](07-deployment.md#reversing-camera)).

| Signal | GPIO | Header pin |
|---|---|---|
| Reverse gear in | GPIO 26 | 37 |
| GND | – | 39 |

- **At most 3.3 V on the pin** (see [Levels](#levels)). The reversing light
  carries the car's 12 V, so it must not go to the pin directly.
- **Optocoupler wanted:** reversing light → series resistor → LED of the
  optocoupler; its transistor pulls GPIO 26 to ground, so "gear in" reads
  low. That is the default `active_low = true` with the Pi's internal
  pull-up (`bias = "pull_up"`); an external 10 kΩ to 3.3 V works as well.
  The coupler also keeps spikes from the car's supply away from the Pi.
- **Debouncing** is done by the kernel (`debounce_ms`, default 50 ms).
- The pin does not collide with the CAN pins above.

## Sources

- Microchip MCP2515 data sheet, DS20001801J:
  https://ww1.microchip.com/downloads/en/DeviceDoc/MCP2515-Stand-Alone-CAN-Controller-with-SPI-20001801J.pdf
- Raspberry Pi overlay README, `mcp2515` and `mcp2515-can0`:
  https://github.com/raspberrypi/linux/blob/rpi-6.12.y/arch/arm/boot/dts/overlays/README
- Overlay source with the defaults:
  https://github.com/raspberrypi/linux/blob/rpi-6.12.y/arch/arm/boot/dts/overlays/mcp2515-can0-overlay.dts
- Raspberry Pi documentation, SPI0 pin mapping:
  https://github.com/raspberrypi/documentation/blob/master/documentation/asciidoc/computers/raspberry-pi/spi-bus-on-raspberry-pi.adoc
- Raspberry Pi documentation, GPIO levels:
  https://github.com/raspberrypi/documentation/blob/master/documentation/asciidoc/computers/raspberry-pi/gpio-on-raspberry-pi.adoc
- Linux kernel driver `mcp251x` (supported control modes):
  https://github.com/raspberrypi/linux/blob/rpi-6.12.y/drivers/net/can/spi/mcp251x.c
- Linux kernel documentation, SocketCAN:
  https://www.kernel.org/doc/html/latest/networking/can.html
- can-utils, `cansend` usage: https://github.com/linux-can/can-utils
