/**
 * @file ez-string.h
 * @author bananah2odev@gmail.com
 * @brief ez-string-lib header
 * @version 0.0.1
 * @date 2026-12-07
 *
 * @copyright Copyright (c) 2026 Xie
 *
 * SPDX-License-Identifier: MIT
 */

#ifndef EZ_STRING_H
#define EZ_STRING_H

#include <stdbool.h>
#include <stddef.h>

#ifdef __cplusplus
namespace ez_string
{
extern "C" {
#endif

// String vvv

/**
 * @brief get string length
 *
 * @param str string to measure
 * @return size_t string length
 * @retval (SIZE_MAX - 1) str is NULL; also set errno to EINVAL
 */
size_t ez_strlen(const char *str);

enum ez_strcmp_error_code {
	EZ_STRCMP_NULL = 256,
};
/**
 * @brief compare two strings
 *
 * @param str1 first string
 * @param str2 second string
 * @return int the difference between the first differing characters
 * @retval 0 the strings are equal
 * @retval 256 (EZ_STRCMP_NULL) either string is NULL; also set errno to EINVAL
 *
 * @see ez_memcmp()
 * @see EZ_STRCMP_NULL
 */
int ez_strcmp(const char *str1, const char *str2);

/**
 * @brief copy a string to the target
 *
 * @param target destination buffer
 * @param str source string
 * @return char* a pointer to the target
 * @retval NULL either argument is NULL; also set errno to EINVAL
 *
 * @note Always null-terminates the target string
 *
 * @see ez_memcpy()
 */
char *ez_strcpy(char *target, const char *str);

/**
 * @brief copy a limited number of characters from a string to the target
 *
 * @param target destination buffer
 * @param str source string
 * @param n up to n characters
 * @return char* a pointer to the target
 * @retval NULL target or str is NULL; also set errno to EINVAL
 *
 * @note if n is 0, return target and do nothing
 * @note if n is not 0, append a null terminator to the target string
 *
 * @see ez_memcpy()
 */
char *ez_strncpy(char *target, const char *str, size_t n);

/**
 * @brief locate a substring
 *
 * @param haystack string to search
 * @param needle the target string
 * @return char* the memory address of the first occurrence of the substring in
 * haystack
 * @retval NULL substring not found; errno is unchanged
 * @retval NULL either argument is NULL; also set errno to EINVAL
 *
 * @note if needle is an empty string or haystack and needle are the same
 * pointer, return haystack
 */
char *ez_strstr(const char *haystack, const char *needle);

/**
 * @brief locate a character in a string
 *
 * @param s string to search
 * @param c the target character
 * @return char* the memory address of the first occurrence of the character in
 * the string
 * @retval NULL character not found; errno is unchanged
 * @retval NULL s is NULL; also set errno to EINVAL
 *
 * @note if c is the null character, return the memory address of the end of the
 * string
 */
char *ez_strchr(const char *s, const char c);

/**
 * @brief locate the last occurrence of a character in a string
 *
 * @param s string to search
 * @param c the target character
 * @return char* the memory address of the last occurrence of the character in
 * the string
 * @retval NULL character not found; errno is unchanged
 * @retval NULL s is NULL; also set errno to EINVAL
 *
 * @note if c is the null character, return the memory address of the end of the
 * string
 */
char *ez_strrchr(const char *s, const char c);

/**
 * @brief duplicate a string
 *
 * @param str source string
 * @return char* the memory address of the allocated string
 * @retval NULL str is NULL; also set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 * @retval NULL integer overflow; also set errno to EOVERFLOW
 *
 * @see ez_strcpy()
 */
char *ez_strdup(const char *str);

/**
 * @brief duplicate a limited number of characters from a string
 *
 * @param str source string
 * @param n maximum number of characters to copy
 * @return char* the memory address of the allocated string
 * @retval NULL str is NULL; also set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 * @retval NULL integer overflow; also set errno to EOVERFLOW
 *
 * @note the allocated string is always null-terminated
 *
 * @see ez_strncpy()
 */
char *ez_strndup(const char *str, size_t n);

/**
 * @brief concatenate two strings
 *
 * @param target target string
 * @param src sourse string
 * @param in_place whether to modify the original string or create a new string
 * @param auto_realloc whether to automatically reallocate memory
 * @return char* a pointer of target string if in_place is true
 * @return char* a pointer of the allocated string
 * @retval NULL either argument is NULL; also set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 * @retval NULL integer overflow if auto_realloc is true; also set errno to
 * EOVERFLOW
 *
 * @note if src is empty string and target is not NULL, return a pointer to
 * target and do nothing
 * @note if in_place is false, auto_realloc is ignored
 * @warning if in_place is false, the returned string must be freed by the
 * caller
 * @warning if in_place is true and auto_realloc is false, the caller must
 * ensure that str has enough capacity
 * @warning if in_place is true and auto_realloc is true, the function does not
 * update the caller's pointer; the caller must use the returned pointer
 */
char *ez_strcat(char *target, const char *src, const bool in_place,
                const bool auto_realloc);

/**
 * @brief concatenate two strings
 *
 * @param target target string
 * @param src sourse string
 * @param n maximum number of src characters to concatenate
 * @param in_place whether to modify the original string or create a new string
 * @param auto_realloc whether to automatically reallocate memory
 * @return char* a pointer of target string if in_place is true
 * @return char* a pointer of the allocated string
 * @retval NULL either argument is NULL; also set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 * @retval NULL integer overflow if auto_realloc is true; also set errno to
 * EOVERFLOW
 *
 * @note if src is empty string and target is not NULL, return a pointer to
 * target and do nothing
 * @note if n is 0 and either argument is not NULL, return a pointer to target
 * and do nothing
 * @note if in_place is false, auto_realloc is ignored
 * @warning if in_place is false, the returned string must be freed by the
 * caller
 * @warning if in_place is true and auto_realloc is false, the caller must
 * ensure that str has enough capacity
 * @warning if in_place is true and auto_realloc is true, the function does not
 * update the caller's pointer; the caller must use the returned pointer
 */
char *ez_strncat(char *target, const char *src, size_t n, const bool in_place,
                 const bool auto_realloc);

typedef enum ez_strreplace_replace_mode {
	EZ_STRREPLACE_FIRST = 0,
	EZ_STRREPLACE_LAST = 1,
	EZ_STRREPLACE_ALL = 2,
} ez_strreplace_replace_mode;
/**
 * @brief replace a target string with a replacement string in a string
 *
 * @param str source string
 * @param target_str the target string
 * @param replace_str the replacement string
 * @param replace_mode choose which occurrence to replace
 * @param in_place whether to modify the original string or create a new string
 * @param auto_realloc whether to automatically reallocate memory
 * @return char* the resulting string
 * @retval NULL the target string was not found; errno is unchanged
 * @retval NULL an argument is invalid or target_str is an empty string; also
 * set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 * @retval NULL integer overflow if auto_realloc is true; also set errno to
 * EOVERFLOW
 *
 * @note if in_place is false, auto_realloc is ignored
 * @note the function always allocates memory, so the caller must always handle
 * allocation failure
 * @note if in_place is true, the function copies the resulting string to the
 * source string and then frees the resulting string
 * @note if str is an empty string and all other arguments are valid, the
 * results is considered not found rather than invalid argument
 * @note if replace_str is an empty string, the function treat it as a deletion
 * operation
 * @warning if in_place is false, the returned string must be freed by the
 * caller
 * @warning if in_place is true and auto_realloc is false, the caller must
 * ensure that str has enough capacity
 * @warning if in_place is true and auto_realloc is true, the function does not
 * update the caller's pointer; the caller must use the returned pointer
 *
 * @see EZ_STRREPLACE_FIRST
 * @see EZ_STRREPLACE_LAST
 * @see EZ_STRREPLACE_ALL
 */
char *ez_strreplace(char *str, const char *target_str, const char *replace_str,
                    const enum ez_strreplace_replace_mode replace_mode,
                    bool in_place, bool auto_realloc);

/**
 * @brief convert an uppercase ASCII character to lowercase
 *
 * @param c source character
 * @return char converted character
 *
 * @note if c is not an ASCII uppercase, return source character
 */
char ez_tolower(const char c);

/**
 * @brief convert a lowercase ASCII character to uppercase
 *
 * @param c source character
 * @return char converted character
 *
 * @note if c is not an ASCII lowercase, return source character
 */
char ez_toupper(const char c);

/**
 * @brief check whether an ASCII character is lowercase
 *
 * @param c source character
 * @return true is lowercase
 * @return false is uppercase or not letter
 */
bool ez_islower(const char c);

/**
 * @brief check whether an ASCII character is uppercase
 *
 * @param c source character
 * @return true is uppercase
 * @return false is lowercase or not letter
 */
bool ez_isupper(const char c);

/**
 * @brief convert a memory area to a binary string
 *
 * @param target target string
 * @param src source memory
 * @param width src bit width
 * @param auto_realloc whether to automatically reallocate memory
 * @return char* a pointer to target string
 * @retval NULL either argument is NULL or width is 0; also set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 * @retval NULL integer overflow if auto_realloc is true; also set errno to
 * EOVERFLOW
 *
 * @note if target is NULL but auto_realloc is true, allocate a new memory
 * @note output example(char 'A'): "01000001\0"
 * @warning if auto_realloc is true, the function does not
 * update the caller's pointer; the caller must use the returned pointer
 */
char *ez_tobin(char *target, const void *src, const size_t width,
               const bool auto_realloc);

/**
 * @brief convert a memory area to a hexadecimal string
 *
 * @param target target string
 * @param src source memory
 * @param width src bit width
 * @param upper use uppercase
 * @param auto_realloc whether to automatically reallocate memory
 * @return char* a pointer to target string
 * @retval NULL either argument is NULL or width is 0; also set errno to EINVAL
 * @retval NULL memory allocation failed; also set errno to ENOMEM
 *
 * @note if target is NULL but auto_realloc is true, allocate a new memory
 * @note output example(char 'A'): "41\0"
 * @warning if auto_realloc is true, the function does not
 * update the caller's pointer; the caller must use the returned pointer
 */
char *ez_tohex(char *target, const void *src, const size_t width,
               const bool upper, const bool auto_realloc);

// Memory vvv

enum ez_memcmp_error_code {
	EZ_MEMCMP_NULL = 256,
};
/**
 * @brief compare two memory areas
 *
 * @param mem1 first memory
 * @param mem2 second memory
 * @param n comparison amount
 * @return int the difference between the memory
 * @retval 0 the memorys are equal
 * @retval 0 n is 0, whether or not either memory is NULL; errno is unchanged
 * @retval 256 (EZ_MEMCMP_NULL) either memory is NULL; also set errno to EINVAL
 *
 * @note the function don't check null character, so ensure n is trustworthy
 *
 * @see ez_strcmp()
 * @see EZ_MEMCMP_NULL
 */
int ez_memcmp(const void *mem1, const void *mem2, size_t n);

/**
 * @brief fill memory with a character
 *
 * @param s target memory
 * @param c fill character
 * @param n filling amount
 * @return void* a pointer to s
 * @retval NULL s is NULL; also set errno to EINVAL
 *
 * @note if n is 0, return a pointer to s and do nothing
 */
void *ez_memset(void *s, const char c, size_t n);

/**
 * @brief copy a memory area to the target
 *
 * @param target destination buffer
 * @param src source memory
 * @param n number of bytes to copy
 * @return void* a pointer to target
 * @retval NULL either argument is NULL; also set errno to EINVAL
 *
 * @note if n is 0, return a pointer to target and do nothing
 *
 * @see ez_strcpy()
 * @see ez_strncpy()
 */
void *ez_memcpy(void *target, const void *src, size_t n);

/**
 * @brief locate a character in a memory area
 *
 * @param s memory to search
 * @param c the target character
 * @param n number of bytes to search
 * @return char* the memory address of the first occurrence of the character in
 * the memory
 * @retval NULL character not found; errno is unchanged
 * @retval NULL s is NULL or n is 0; also set errno to EINVAL
 */
void *ez_memchr(const void *s, const char c, size_t n);

/**
 * @brief locate a character in a memory area
 *
 * @param s memory to search
 * @param c the target character
 * @param n number of bytes to search
 * @return char* the memory address of the last occurrence of the character in
 * the memory
 * @retval NULL character not found; errno is unchanged
 * @retval NULL s is NULL or n is 0; also set errno to EINVAL
 */
void *ez_memrchr(const void *s, const char c, size_t n);

#ifdef __cplusplus
}
}
#endif

#endif
