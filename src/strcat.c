// SPDX-License-Identifier: MIT
#include "ez-string.h"
#include <errno.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

char *ez_strcat(char *target, const char *src, const bool in_place,
                const bool auto_realloc)
{
	if (target == NULL || src == NULL) {
		errno = EINVAL;
		return NULL;
	}
	if (src[0] == '\0') {
		return target;
	}
	const size_t target_len = ez_strlen(target);
	if (auto_realloc) {
		const size_t src_len = ez_strlen(src);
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
	ez_strcpy(target + target_len, src);
	return target;
}
