// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>

int ez_strcmp(const char *str1, const char *str2)
{
    if (str1 == NULL || str2 == NULL) {
        errno = EINVAL;
        return EZ_STRCMP_NULL;
    }
    const unsigned char *ptr1 = (const unsigned char *)str1;
    const unsigned char *ptr2 = (const unsigned char *)str2;
    while (*ptr1 != '\0' && *ptr2 != '\0' && *ptr1 == *ptr2)
        ptr1++, ptr2++;
    return *ptr1 - *ptr2;
}
