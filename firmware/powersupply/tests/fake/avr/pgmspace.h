#include "../host_avr.h"
/* On the host, flash is ordinary memory. */
#define PROGMEM
#define pgm_read_word(address) (*(const uint16_t*)(address))
