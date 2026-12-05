// SPDX-License-Identifier: MIT
#ifndef ENDIAN_H
#define ENDIAN_H

#if defined(_MSC_VER) ||                                                       \
	(defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__)
#define ENDIAN_LE 1
#elif defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
#define ENDIAN_BE 1
#else
#error "Unsupported endian"
#endif

#endif
