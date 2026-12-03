// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stdbool.h>
#include <stddef.h>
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

char *ez_tohex(char *target, const void *src, size_t n, const bool upper,
               const bool auto_realloc)
{
    if (src == NULL || n == 0 || (target == NULL && !auto_realloc)) {
        errno = EINVAL;
        return NULL;
    }
    if (auto_realloc) {
        char *tmp_ptr = realloc(target, 2 * n + 1);
        if (tmp_ptr == NULL) {
            errno = ENOMEM;
            return NULL;
        }
        target = tmp_ptr;
    }

    const unsigned char *src_ptr = (const unsigned char *)src;
    unsigned char *target_ptr = (unsigned char *)target;
    for (; n > 0; n--) {
        for (unsigned char bitmask = 0xF0; bitmask > 0; bitmask >>= 4) {
            const unsigned char tmp = (bitmask & *src_ptr);
            *target_ptr = (unsigned char)((upper) ? ez_toupper(ctohex(tmp))
                                                  : ctohex(tmp));
            target_ptr++;
        }
        src_ptr++;
    }
    *target_ptr = '\0';
    return target;
}
