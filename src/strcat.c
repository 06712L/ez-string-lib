#include "ez-string.h"
#include <stdlib.h>
#include <stdint.h>
#include <stddef.h>
#include <errno.h>

char *ez_strcat(char *target, const char *src, const bool in_place, const bool auto_realloc)
{
    if(target == NULL || src == NULL)
    {
        errno = EINVAL;
        return NULL;
    }
    if(src[0] == '\0')
    {
        return target;
    }
    const size_t target_len = ez_strlen(target);
    if(auto_realloc)
    {
        const size_t src_len = ez_strlen(src);
        if(target_len > SIZE_MAX - src_len)
        {
            errno = EOVERFLOW;
            return NULL;
        }
        char *tmp_ptr = realloc(in_place ? target:NULL, target_len + src_len + 1);
        if(tmp_ptr == NULL)
        {
            errno = ENOMEM;
            return NULL;
        }
        target = tmp_ptr;
    }
    ez_strcpy(target + target_len, src);
    return target;
}
