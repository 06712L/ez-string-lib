// SPDX-License-Identifier: MIT
#include "errno-test.hpp"
#include "ez-string.h"
#include "test-lib.hpp"
#include <cerrno>
#include <cstdint>
#include <cstdlib>
#include <exception>
#include <format>
#include <gtest/gtest.h>
#include <memory>
#include <string>

TEST_F(ERRNO_TEST, tohex_all_null)
{
    EXPECT_EQ(ez_string::ez_tohex(nullptr, nullptr, 1, false, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, tohex_src_null_auto_realloc_true)
{
    std::unique_ptr<char[], decltype(&free)> str(nullptr, free);
    EXPECT_EQ(ez_string::ez_tohex(str.get(), nullptr, 1, false, true), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, tohex_src_null_auto_realloc_false)
{
    char str[9]{0};
    EXPECT_EQ(ez_string::ez_tohex(str, nullptr, 1, false, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, tohex_target_null_auto_realloc_true)
{
    std::unique_ptr<char[], decltype(&free)> str(
        ez_string::ez_tohex(nullptr, "no", 24, false, true), free);
    EXPECT_NE(str.get(), nullptr);
    EXPECT_EQ(errno, 0);
}

TEST_F(ERRNO_TEST, tohex_target_null_auto_realloc_false)
{
    EXPECT_EQ(ez_string::ez_tohex(nullptr, "no", 3, false, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, tohex_n_zero)
{
    char str[24]{0};
    EXPECT_EQ(ez_string::ez_tohex(str, "no", 0, false, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST(tohex, int16_to_hex)
{
    for (int16_t i(INT16_MIN); i < INT16_MAX; i++) {
        errno = 0;
        std::unique_ptr<char[], decltype(&free)> ez_test(
            ez_string::ez_tohex(nullptr, &i, INT16_WIDTH, false, true), free);
        if (ez_test == nullptr && errno == ENOMEM) {
            FAIL() << "Memory alloc fail\n";
        }
        std::string std_test(std::format("{:04x}", static_cast<uint16_t>(i)));
        EXPECT_STREQ(ez_test.get(), std_test.c_str()) << "i: " << i << '\n';
    }
}

TEST(tohex, string_to_hex)
{
    for (const std::string &str : test_lib::test_string) {
        errno = 0;
        std::string ez_test;
        for (const char c : str) {
            std::unique_ptr<char[], decltype(&free)> tmp_ptr(
                ez_string::ez_tohex(nullptr, &c, UINT8_WIDTH, true, true),
                free);
            if (tmp_ptr == nullptr) {
                FAIL() << "Memory alloc fail\n";
            }
            try {
                ez_test += tmp_ptr.get();
            } catch (std::exception &) {
                FAIL() << "Memory alloc fail\n";
            }
        }
        try {
            ez_test += (std::format("{:02x}", '\0'));
            ez_test.push_back('\0');
        } catch (std::exception &) {
            FAIL() << "Memory alloc fail\n";
        }
        std::string std_test;
        for (const char c : str) {
            try {
                std_test +=
                    std::format("{:02X}", static_cast<unsigned char>(c));
            } catch (std::exception &) {
                FAIL() << "Memory alloc fail\n";
            }
        }
        try {
            std_test += (std::format("{:02X}", '\0'));
            std_test.push_back('\0');
        } catch (std::exception &) {
            FAIL() << "Memory alloc fail\n";
        }
        EXPECT_EQ(ez_test, std_test) << "str: [" << str << "]\n";
    }
}
