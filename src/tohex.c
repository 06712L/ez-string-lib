// SPDX-License-Identifier: MIT
#include "endian.h"
#include "ez-string.h"
#include <errno.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

static char ctohex(unsigned char c)
{
    if (c & 0xF0)
        c >>= 4;
    if (c < 10)
        return '0' + c;
    else
        return 'a' + (c - 10);
}

char *ez_tohex(char *target, const void *src, const size_t width,
               const bool upper, const bool auto_realloc)
{
    if (src == NULL || width == 0 || (target == NULL && !auto_realloc)) {
        errno = EINVAL;
        return NULL;
    }
    if (auto_realloc) {
        const size_t w_d4 = width / 4;
        const size_t p1 = width % 4 != 0;
        // handle integer overflow
        if(w_d4 > SIZE_MAX - p1 - 1)
        {
            errno = EOVERFLOW;
            return NULL;
        }
        char *tmp_ptr = realloc(target, w_d4 + p1 + 1);
        if (tmp_ptr == NULL) {
            errno = ENOMEM;
            return NULL;
        }
        target = tmp_ptr;
    }

#ifdef ENDIAN_LE
    const unsigned char *src_ptr =
        (const unsigned char *)src + (width / 8 + (width % 8 != 0)) -
        1; // The movement distance includes the current byte
#define SRC_PTR_MOVE src_ptr--
#else
    const unsigned char *src_ptr = (const unsigned char *)src;
#define SRC_PTR_MOVE src_ptr++
#endif
    unsigned char *target_ptr = (unsigned char *)target;
    for (size_t tmp_width = width % 8; tmp_width <= width; tmp_width += 8) {
        if (tmp_width == 0)
            tmp_width = 8;
        for (unsigned char bitmask = (tmp_width >= 4) ? 0xF0 : 0xF; bitmask > 0;
             bitmask >>= 4) {
            const unsigned char tmp = (bitmask & *src_ptr);
            *target_ptr = (unsigned char)((upper) ? ez_toupper(ctohex(tmp))
                                                  : ctohex(tmp));
            target_ptr++;
        }
        SRC_PTR_MOVE;
    }
#undef SRC_PTR_MOVE
    *target_ptr = '\0';
    return target;
}
