# Firmware of the vehicle power supply (docs/23-power-supply.md), at 8 MHz.
# Needs avr-gcc, avr-libc and binutils-avr; ./build.sh runs this in a
# container when they are not installed.
#
# BOARD picks the hardware:
#   auprv1       AuPrV1_1 module, ATmega88P (default)  -> build/
#   motherboard  CarNine motherboard, ATmega168        -> build/motherboard/
# The motherboard has Dig3, the amplifier and the fan on other pins
# (BOARD_MOTHERBOARD in RaspberryPower.c).

BOARD ?= auprv1
ifeq ($(BOARD),motherboard)
MCU = atmega168
BOARD_FLAGS = -DBOARD_MOTHERBOARD
BUILD = build/motherboard
else ifeq ($(BOARD),auprv1)
MCU = atmega88p
BOARD_FLAGS =
BUILD = build
else
$(error BOARD must be auprv1 or motherboard, not $(BOARD))
endif
F_CPU = 8000000UL
TARGET = $(BUILD)/RaspberryPower

CC = avr-gcc
OBJCOPY = avr-objcopy
OBJDUMP = avr-objdump
SIZE = avr-size

CFLAGS = -mmcu=$(MCU) -DF_CPU=$(F_CPU) $(BOARD_FLAGS) -Os -std=gnu99 -Wall -gdwarf-2 \
	-funsigned-char -funsigned-bitfields -fpack-struct -fshort-enums
LDFLAGS = -mmcu=$(MCU) -Wl,-Map=$(TARGET).map

OBJECTS = $(BUILD)/RaspberryPower.o $(BUILD)/serial.o

# .bin is what the Windows flashing tool takes, .hex is for avrdude.
all: $(TARGET).bin $(TARGET).hex $(TARGET).eep $(TARGET).lss
	$(SIZE) --mcu=$(MCU) $(TARGET).elf

$(BUILD):
	mkdir -p $(BUILD)

$(BUILD)/%.o: %.c helper.h serial.h | $(BUILD)
	$(CC) $(CFLAGS) -c $< -o $@

$(TARGET).elf: $(OBJECTS)
	$(CC) $(LDFLAGS) $(OBJECTS) -o $@

$(TARGET).bin: $(TARGET).elf
	$(OBJCOPY) -j .text -j .data -O binary $< $@

$(TARGET).hex: $(TARGET).elf
	$(OBJCOPY) -R .eeprom -R .fuse -R .lock -R .signature -O ihex $< $@

# EEPROM defaults; the firmware writes its own on first start, so this is
# only informational.
$(TARGET).eep: $(TARGET).elf
	-$(OBJCOPY) -j .eeprom --set-section-flags=.eeprom="alloc,load" \
		--change-section-lma .eeprom=0 --no-change-warnings -O ihex $< $@ || exit 0

$(TARGET).lss: $(TARGET).elf
	$(OBJDUMP) -h -S $< > $@

# Host tests: the firmware compiled unchanged with the host's gcc against
# tests/fake/ (registers as plain variables), see tests/firmware_test.c.
HOSTCC ?= cc
# Both boards' pin maps, whatever BOARD says.
test:
	mkdir -p build/motherboard
	$(HOSTCC) -std=gnu99 -Wall -Wno-unused-function -Wno-type-limits \
		-funsigned-char -Itests/fake $(TEST_FLAGS) \
		tests/firmware_test.c -o build/firmware_test -lm
	build/firmware_test
	$(HOSTCC) -std=gnu99 -Wall -Wno-unused-function -Wno-type-limits \
		-funsigned-char -Itests/fake -DBOARD_MOTHERBOARD $(TEST_FLAGS) \
		tests/firmware_test.c -o build/motherboard/firmware_test -lm
	build/motherboard/firmware_test

clean:
	rm -rf build

.PHONY: all clean test
