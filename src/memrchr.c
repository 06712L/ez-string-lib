// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stddef.h>

void *ez_memrchr(const void *s, const char c, size_t n)
{
    if (s == NULL || n == 0) {
        errno = EINVAL;
        return NULL;
    }
    const unsigned char *us = (const unsigned char *)s + (n - 1);
    const unsigned char uc = (const unsigned char)c;
    for (; n > 0; n--) {
        if (*us == uc)
            return (char *)us;
        us--;
    }
    return NULL;
}
