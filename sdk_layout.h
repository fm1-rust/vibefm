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
_Static_assert(VIBE_SDK_VERSION >= 31, "Use VIBE FM SDK 31 or later");
_Static_assert(sizeof(vibe_transport_info) == 64 && _Alignof(vibe_transport_info) == 8 &&
               offsetof(vibe_transport_info, has) == 0 &&
               offsetof(vibe_transport_info, playing) == 4 &&
               offsetof(vibe_transport_info, bpm) == 8 &&
               offsetof(vibe_transport_info, sig_num) == 12 &&
               offsetof(vibe_transport_info, sig_den) == 16 &&
               offsetof(vibe_transport_info, beat) == 24 &&
               offsetof(vibe_transport_info, bar_start) == 32 &&
               offsetof(vibe_transport_info, loop) == 40 &&
               offsetof(vibe_transport_info, loop_start) == 48 &&
               offsetof(vibe_transport_info, loop_end) == 56,
               "vibe_transport_info layout changed");
