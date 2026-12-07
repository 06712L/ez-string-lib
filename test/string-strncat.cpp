#include "ez-string.h"
#include "test-lib.hpp"
#include "errno-test.hpp"
#include "gtest/gtest.h"
#include <cerrno>
#include <exception>
#include <memory>
#include <string>

TEST_F(ERRNO_TEST, strncat_all_null)
{
    EXPECT_EQ(ez_string::ez_strncat(nullptr, nullptr, 1, true, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, strncat_target_null)
{
    EXPECT_EQ(ez_string::ez_strncat(nullptr, "ow", 1, true, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, strncat_src_null)
{
    char str[5] = "me";
    EXPECT_EQ(ez_string::ez_strncat(str, nullptr, 1, true, false), nullptr);
    EXPECT_EQ(errno, EINVAL);
}

TEST_F(ERRNO_TEST, strncat_n_zero)
{
    char str[5] = "me";
    EXPECT_EQ(ez_string::ez_strncat(str, "ow", 0, true, false), str);
    EXPECT_EQ(errno, 0);
}

TEST(strncat, normal)
{
    for(const std::string &str1 : test_lib::test_string)
    {
        for(const std::string &str2 : test_lib::test_string)
        {
            if(str2.empty())
                continue;
            errno = 0;
            std::unique_ptr<char[], decltype(&free)> ez_test(ez_string::ez_strncat((char*)str1.c_str(), str2.c_str(), str2.size() / 2, false, true), free);
            EXPECT_EQ(errno, 0) << "ez_test failed\n";
            std::string std_test;
            try {
                std_test = str1;
                std_test.append(str2, 0, str2.size() / 2);
            } catch (std::exception &) {
                FAIL() << "Memory allocation failed\n";
            }
            EXPECT_STREQ(ez_test.get(), std_test.c_str());
        }
    }
}
