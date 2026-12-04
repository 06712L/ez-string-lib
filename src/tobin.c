// SPDX-License-Identifier: MIT
#include "endian.h"
#include "ez-string.h"
#include <errno.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdlib.h>

char *ez_tobin(char *target, const void *src, size_t width,
               const bool auto_realloc)
{
    if (src == NULL || width == 0 || (target == NULL && !auto_realloc)) {
        errno = EINVAL;
        return NULL;
    }
    if (auto_realloc) {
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
    for (; width != 0; width -= (width >= 8) ? 8 : width) {
        for (unsigned char bitmask =
                 0x80 >> ((width >= 8) ? 0 : (unsigned char)(width & 0xFF));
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
