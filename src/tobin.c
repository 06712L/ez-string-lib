// SPDX-License-Identifier: MIT
#include "endian.h"
#include "ez-string.h"
#include <errno.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

char *ez_tobin(char *target, const void *src, const size_t width,
               const bool auto_realloc)
{
    if (src == NULL || width == 0 || (target == NULL && !auto_realloc)) {
        errno = EINVAL;
        return NULL;
    }
    if (auto_realloc) {
        // handle integer overflow
        if(width > SIZE_MAX - 1)
        {
            errno = EOVERFLOW;
            return NULL;
        }
        char *tmp_ptr = realloc(target, width + 1);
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
        for (unsigned char bitmask =
                 0x80 >> ((tmp_width >= 8) ? 0 : 8 - tmp_width);
             bitmask > 0; bitmask >>= 1) {
            *target_ptr = (bitmask & *src_ptr) ? '1' : '0';
            target_ptr++;
        }
        SRC_PTR_MOVE;
    }
#undef SRC_PTR_MOVE
    *target_ptr = '\0';
    return target;
}
