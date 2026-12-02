// SPDX-License-Identifier: MIT
#include "errno-test.hpp"
#include "ez-string.h"
#include "test-lib.hpp"
#include <cerrno>
#include <cstdint>
#include <cstring>
#include <exception>
#include <gtest/gtest.h>
#include <vector>

TEST_F(ERRNO_TEST, memset_s_NULL)
{
    EXPECT_EQ(ez_string::ez_memset(nullptr, 1, 10), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, memset_n_zero)
{
    char s[1]{0};
    EXPECT_EQ(ez_string::ez_memset(s, 1, 0), s);
    EXPECT_EQ(errno, 0);
}

TEST(memset, normal)
{
    for (uint16_t c = 0; c <= UINT8_MAX; c++) {
        std::vector<char> ez_test;
        std::vector<char> std_test;
        try {
            ez_test.reserve(test_lib::max(c, static_cast<uint16_t>(1)));
            std_test.reserve(test_lib::max(c, static_cast<uint16_t>(1)));
        } catch (const std::exception &error) {
            FAIL() << "Memory alloc fail\n";
        }
        EXPECT_EQ(
            std::memcmp(
                ez_string::ez_memset(ez_test.data(), static_cast<char>(c), c),
                std::memset(std_test.data(), static_cast<unsigned char>(c), c),
                c),
            0)
            << "uc: " << c << "\n";
    }
}
