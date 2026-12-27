// SPDX-License-Identifier: MIT
use ::libc::{EINVAL, free, strcmp, strdup};
use ::std::{
    ffi::CStr,
    ptr::{null, null_mut},
};
use ez_string_lib::ez_str::ez_strdup;
mod test_lib;
use test_lib::test_str;

test_errno!(str_null, ez_strdup(null()), null_mut(), EINVAL);

#[test]
fn str_cpy() {
    for str_ in test_str {
        let ez_test = unsafe { ez_strdup(str_.as_ptr()) };
        if ez_test.is_null() {
            panic!("Allocation memory failed!");
        }
        let std_test = unsafe { strdup(str_.as_ptr()) };
        if std_test.is_null() {
            unsafe {
                free(ez_test.cast());
            }
            panic!("Allocation memory failed!");
        }
        assert!(
            unsafe { strcmp(ez_test, std_test) } == 0,
            "str: {:?}, ez_test: {:?}, std_test: {:?}",
            str_,
            unsafe { CStr::from_ptr(ez_test) },
            unsafe { CStr::from_ptr(std_test) }
        );
        unsafe {
            free(ez_test.cast());
            free(std_test.cast());
        }
    }
}
