/* The Rust callback ABI and buffer borrows rely on these SDK declarations. */
#include <stddef.h>
#include "vibe.h"
_Static_assert(sizeof(vibe_event) == 12 && _Alignof(vibe_event) == 4 &&
               offsetof(vibe_event, type) == 0 &&
               offsetof(vibe_event, id) == 1 && offsetof(vibe_event, down) == 2 &&
               offsetof(vibe_event, midi) == 3 && offsetof(vibe_event, value) == 8,
               "vibe_event layout changed");
_Static_assert(VIBE_SCREEN_W == 480 && VIBE_SCREEN_H == 320 && VIBE_MAX_BLOCK == 256,
               "VIBE FM buffer dimensions changed");
