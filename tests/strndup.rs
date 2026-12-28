// SPDX-License-Identifier: MIT
use ::libc::{EINVAL, free, strcmp, strlen, strndup};
use ::std::{
    ffi::CStr,
    ptr::{null, null_mut},
};
use ez_string_lib::ez_str::ez_strndup;
mod test_lib;
use test_lib::test_str;

test_errno!(str_null, ez_strndup(null(), 3), null_mut(), EINVAL);

test_errno!(n_zero, ez_strndup(test_str[0].as_ptr(), 0), null_mut(), 0);

#[test]
fn str_cpy_all() {
    for str_ in test_str {
        let n = unsafe { max!(strlen(str_.as_ptr()), 1) };
        let ez_test = unsafe { ez_strndup(str_.as_ptr(), n) };
        if ez_test.is_null() {
            panic!("Allocation memory failed!");
        }
        let std_test = unsafe { strndup(str_.as_ptr(), n) };
        if std_test.is_null() {
            unsafe {
                free(ez_test.cast());
            }
            panic!("Allocation memory failed!");
        }
        assert!(
            unsafe { strcmp(ez_test, std_test) } == 0,
            "str: {:?}, n: {n}, ez_test: {:?}, std_test: {:?}",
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

#[test]
fn str_cpy_half() {
    for str_ in test_str {
        let n = unsafe { max!(strlen(str_.as_ptr()) / 2, 1) };
        let ez_test = unsafe { ez_strndup(str_.as_ptr(), n) };
        if ez_test.is_null() {
            panic!("Allocation memory failed!");
        }
        let std_test = unsafe { strndup(str_.as_ptr(), n) };
        if std_test.is_null() {
            unsafe {
                free(ez_test.cast());
            }
            panic!("Allocation memory failed!");
        }
        assert!(
            unsafe { strcmp(ez_test, std_test) } == 0,
            "str: {:?}, n: {n}, ez_test: {:?}, std_test: {:?}",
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

#[test]
fn str_cpy_9999() {
    for str_ in test_str {
        let n = 9999;
        let ez_test = unsafe { ez_strndup(str_.as_ptr(), n) };
        if ez_test.is_null() {
            panic!("Allocation memory failed!");
        }
        let std_test = unsafe { strndup(str_.as_ptr(), n) };
        if std_test.is_null() {
            unsafe {
                free(ez_test.cast());
            }
            panic!("Allocation memory failed!");
        }
        assert!(
            unsafe { strcmp(ez_test, std_test) } == 0,
            "str: {:?}, n: {n}, ez_test: {:?}, std_test: {:?}",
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
