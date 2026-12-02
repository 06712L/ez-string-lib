// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stddef.h>

void *ez_memcpy(void *target, const void *src, size_t n)
{
    if (target == NULL || src == NULL) {
        errno = EINVAL;
        return NULL;
    }
    if (n == 0)
        return target;

    const unsigned char *src_ptr = (unsigned char *)src;
    unsigned char *target_ptr = (unsigned char *)target;
    for (; n > 0; n--, src_ptr++, target_ptr++)
        *target_ptr = *src_ptr;
    return target;
}
