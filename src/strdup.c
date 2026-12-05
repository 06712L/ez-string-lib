// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stdint.h>
#include <stdlib.h>

char *ez_strdup(const char *str)
{
    if (str == NULL) {
        errno = EINVAL;
        return NULL;
    }
    const size_t len = ez_strlen(str);
    // handle integer overflow
    if(len > SIZE_MAX - 1)
    {
        errno = EOVERFLOW;
        return NULL;
    }
    char *tmp_str = malloc(len + 1); // str + '\0'
    if (tmp_str == NULL) {
        errno = ENOMEM;
        return NULL;
    }

    return ez_strcpy(tmp_str, str);
}
