#pragma once
#include <stdbool.h>
#include <stdint.h>

// One unfinished syllable, expressed in compatibility jamo. Zero means absent.
typedef struct {
    uint16_t lead, vowel, tail;
} Dubeol;

// US QWERTY position ('a'..'z'), uppercase indicates physical Shift.
// A nonzero return is the previous syllable the client must commit.
uint16_t dubeol_feed(Dubeol *s, char key);
uint16_t dubeol_mark(const Dubeol *s);
bool dubeol_erase(Dubeol *s);
