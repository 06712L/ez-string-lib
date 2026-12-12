// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::ez_string_lib::include::{ez_strcmp, ez_strcmp_error_code_EZ_STRCMP_NULL};
use ::libc::{EINVAL, strcmp};
use ::std::os::raw::c_int;
use ::std::ptr::null;
mod test_lib;
use test_lib::test_str;

const ESN: c_int = ez_strcmp_error_code_EZ_STRCMP_NULL as c_int;

test_errno!(all_null, ez_strcmp(null(), null()), ESN as c_int, EINVAL);

test_errno!(
    str1_null,
    ez_strcmp(test_str[0].as_ptr(), null()),
    ESN,
    EINVAL
);

test_errno!(
    str2_null,
    ez_strcmp(null(), test_str[0].as_ptr()),
    ESN,
    EINVAL
);

#[test]
fn str_eq() {
    for str_ in test_str {
        let str_ = str_.as_ptr();
        set_errno(Errno(0));
        let ez_test = sign!(unsafe { ez_strcmp(str_, str_) });
        assert_eq!(errno(), Errno(0), "string may be NULL");
        let std_test = sign!(unsafe { strcmp(str_, str_) });
        assert_eq!(
            ez_test, std_test,
            "ez_test: {ez_test}\nstd_test: {std_test}"
        );
    }
}

#[test]
fn str_diff() {
    for str1 in test_str {
        let str1_p = str1.as_ptr();
        for str2 in test_str {
            if str1.eq(str2) {
                continue;
            }
            let str2_p = str2.as_ptr();
            set_errno(Errno(0));
            let ez_test = sign!(unsafe { ez_strcmp(str1_p, str2_p) });
            assert_eq!(errno(), Errno(0), "Either string may be NULL");
            let std_test = sign!(unsafe { strcmp(str1_p, str2_p) });
            assert_eq!(
                ez_test, std_test,
                "ez_test: {ez_test}\nstd_test: {std_test}"
            );
        }
    }
}
