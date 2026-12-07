// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

char *ez_strncat(char *target, const char *src, size_t n, const bool in_place,
                 const bool auto_realloc)
{
	if (target == NULL || src == NULL) {
		errno = EINVAL;
		return NULL;
	}
	if (src[0] == '\0' || n == 0) {
		return target;
	}
	const size_t target_len = ez_strlen(target);
	if (auto_realloc) {
		size_t src_len = ez_strlen(src);
		src_len = src_len > n ? n : src_len;
		if (target_len > SIZE_MAX - src_len - 1) {
			errno = EOVERFLOW;
			return NULL;
		}
		char *tmp_ptr =
			realloc(in_place ? target : NULL, target_len + src_len + 1);
		if (tmp_ptr == NULL) {
			errno = ENOMEM;
			return NULL;
		}
		if (!in_place)
			ez_strcpy(tmp_ptr, target);
		target = tmp_ptr;
	}
	ez_strncpy(target + target_len, src, n);
	return target;
}
