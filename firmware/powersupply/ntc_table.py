#!/usr/bin/env python3
"""Prints NTC_ADC_TABLE for RaspberryPower.c (motherboard, NTC R44 on ADC7).

The divider: R32 (R_TOP) from 3.3 V to ADC7, the NTC from ADC7 to ground,
AVCC as reference, so ADC = 1024 * R_ntc / (R_ntc + R_TOP). The NTC follows
the B equation R = R25 * exp(B * (1/T - 1/298.15)).

R25 and B are assumptions until Marcus names the part (10 kOhm, B 3950).
Change them here, run `python3 ntc_table.py`, and paste the output.
"""
import math

R_TOP = 10000.0
R25 = 10000.0
B = 3950.0
FIRST_C = -40
LAST_C = 125
STEP_C = 5


def adc(celsius):
    r = R25 * math.exp(B * (1.0 / (celsius + 273.15) - 1.0 / 298.15))
    return round(1024.0 * r / (r + R_TOP))


values = [adc(c) for c in range(FIRST_C, LAST_C + 1, STEP_C)]
print(f"// R25 {R25:.0f} Ohm, B {B:.0f}, R_TOP {R_TOP:.0f} Ohm (ntc_table.py)")
print(f"#define NTC_FIRST_C ({FIRST_C})")
print(f"#define NTC_STEP_C {STEP_C}")
print(f"#define NTC_ENTRIES {len(values)}")
print("static const uint16_t NTC_ADC_TABLE[NTC_ENTRIES] PROGMEM = {")
for i in range(0, len(values), 8):
    print("    " + ", ".join(str(v) for v in values[i:i + 8]) + ",")
print("};")
