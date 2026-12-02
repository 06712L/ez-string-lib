// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdlib.h>

char *ez_tobin(char *target, const void *src, size_t n, const bool auto_realloc)
{
    if (src == NULL || n == 0 || (target == NULL && !auto_realloc)) {
        errno = EINVAL;
        return NULL;
    }
    if (auto_realloc) {
        char *tmp_ptr = realloc(target, 8 * n + 1);
        if (tmp_ptr == NULL) {
            errno = ENOMEM;
            return NULL;
        }
        target = tmp_ptr;
    }

    const unsigned char *src_ptr = (const unsigned char *)src;
    unsigned char *target_ptr = (unsigned char *)target;
    for (; n > 0; n--) {
        for (unsigned char bitmask = 0x80; bitmask > 0; bitmask >>= 1) {
            *target_ptr = (bitmask & *src_ptr) ? '1' : '0';
            target_ptr++;
        }
        src_ptr++;
    }
    *target_ptr = '\0';
    return target;
}
