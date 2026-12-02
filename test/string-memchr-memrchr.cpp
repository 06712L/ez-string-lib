// SPDX-License-Identifier: MIT
#include "errno-test.hpp"
#include "ez-string.h"
#include "test-lib.hpp"
#include <cerrno>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <gtest/gtest.h>
#include <string>
#include <vector>

TEST_F(ERRNO_TEST, memchr_s_null)
{
    EXPECT_EQ(ez_string::ez_memchr(nullptr, 67, 3), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, memrchr_s_null)
{
    EXPECT_EQ(ez_string::ez_memrchr(nullptr, 67, 3), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, memchr_n_zero)
{
    std::string str = "oh no";
    EXPECT_EQ(ez_string::ez_memchr(nullptr, ' ', 0), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, memrchr_n_zero)
{
    std::string str = "oh no";
    EXPECT_EQ(ez_string::ez_memrchr(nullptr, ' ', 0), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST(memchr, find_in_string)
{
    for (const std::string &s : test_lib::test_string) {
        for (uint16_t c(0); c <= UINT8_MAX; c++) {
            const char *ez_test(static_cast<const char *>(ez_string::ez_memchr(
                s.c_str(), static_cast<char>(c), s.size() + 1)));
            const char *std_test(static_cast<const char *>(
                std::memchr(s.c_str(), static_cast<char>(c), s.size() + 1)));
            EXPECT_EQ(ez_test, std_test) << "s: [" << s << "]\n"
                                         << "c: [" << c << "]\n";
        }
    }
}

TEST(memrchr, find_in_string)
{
    for (const std::string &s : test_lib::test_string) {
        for (uint16_t c(0); c <= UINT8_MAX; c++) {
            const char *ez_test(static_cast<const char *>(ez_string::ez_memrchr(
                s.c_str(), static_cast<char>(c), s.size() + 1)));
            const char *std_test(std::strrchr(s.c_str(), static_cast<char>(c)));
            EXPECT_EQ(ez_test, std_test) << "s: [" << s << "]\n"
                                         << "c: [" << c << "]\n";
        }
    }
}

TEST(memchr, find_in_int16_array)
{
    for (int16_t num(-0x3ff); num < 0x3ff; num++) {
        std::vector<int16_t> arr(
            static_cast<std::size_t>(
                test_lib::min(test_lib::max(num, static_cast<int16_t>(1)),
                              static_cast<int16_t>(255))),
            num - 1);
        arr[arr.size() - 1] = num;
        for (uint16_t c(0); c <= UINT8_MAX; c++) {
            const char *ez_test(static_cast<const char *>(
                ez_string::ez_memchr(arr.data(), static_cast<char>(c),
                                     arr.size() * sizeof(int16_t))));
            const char *std_test(static_cast<const char *>(
                std::memchr(arr.data(), static_cast<char>(c),
                            arr.size() * sizeof(int16_t))));
            EXPECT_EQ(ez_test, std_test) << "num: [" << num << "]\n"
                                         << "arr size: " << arr.size() << '\n'
                                         << "c: [" << c << "]\n";
        }
    }
}

TEST(memrchr, find_in_uint8_array)
{
    for (uint16_t num(1); num <= UINT8_MAX; num++) {
        std::vector<uint8_t> arr(
            static_cast<std::size_t>(
                test_lib::min(test_lib::max(static_cast<uint16_t>(num),
                                            static_cast<uint16_t>(2)),
                              static_cast<uint16_t>(256))),
            static_cast<uint8_t>(test_lib::max(num - 1, 1)));
        arr[arr.size() - 2] = static_cast<uint8_t>(num);
        arr[arr.size() - 1] = '\0';
        for (uint16_t c(0); c <= UINT8_MAX; c++) {
            const char *ez_test(static_cast<const char *>(ez_string::ez_memrchr(
                arr.data(), static_cast<char>(c), arr.size())));
            const char *std_test(
                std::strrchr((char *)arr.data(), static_cast<char>(c)));
            EXPECT_EQ(ez_test, std_test) << "num: [" << num << "]\n"
                                         << "arr size: " << arr.size() << '\n'
                                         << "c: [" << c << "]\n";
        }
    }
}
