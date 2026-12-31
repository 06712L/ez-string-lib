// SPDX-License-Identifier: MIT
use ::libc::{EINVAL, memcpy, strlen};
use ::std::{
    ffi::{CStr, c_char},
    ptr::{null, null_mut},
};
use ez_string_lib::ez_str::ez_memcpy;
mod test_lib;
use test_lib::test_str;

test_errno!(
    all_null,
    ez_memcpy(null_mut(), null(), 67),
    null_mut(),
    EINVAL
);

test_errno!(
    target_null,
    ez_memcpy(null_mut(), b"Patience".as_ptr().cast(), 8),
    null_mut(),
    EINVAL
);

test_errno!(
    src_null,
    ez_memcpy(test_str[0].as_ptr().cast_mut().cast(), null(), 2),
    null_mut(),
    EINVAL
);

test_errno!(
    n_zero,
    ez_memcpy(
        test_str[0].as_ptr().cast_mut().cast(),
        test_str[1].as_ptr().cast(),
        0
    ),
    test_str[0].as_ptr().cast_mut().cast(),
    0
);

test_errno!(
    target_eq_src,
    ez_memcpy(
        test_str[0].as_ptr().cast_mut().cast(),
        test_str[0].as_ptr().cast(),
        0
    ),
    test_str[0].as_ptr().cast_mut().cast(),
    0
);

#[test]
fn str_copy_n_plus_one() {
    for str_ in test_str {
        let len = unsafe { strlen(str_.as_ptr()) + 1 };
        let size = len + 1;
        let mut ez_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        assert_ne!(
            unsafe { ez_memcpy(ez_test.as_mut_ptr().cast(), str_.as_ptr().cast(), len) },
            null_mut(),
            "str or ez_test may be NULL"
        );
        let mut std_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        unsafe {
            memcpy(std_test.as_mut_ptr().cast(), str_.as_ptr().cast(), len);
        }
        assert!(
            std_test.eq(&ez_test),
            "str: {:?}\nez_test: {:?}\nstd_test{:?}",
            str_,
            unsafe { CStr::from_ptr(ez_test.as_ptr()) },
            unsafe { CStr::from_ptr(std_test.as_ptr()) }
        );
    }
}

#[test]
fn str_all_copy() {
    for str_ in test_str {
        let len = unsafe { strlen(str_.as_ptr()) };
        let size = len + 1;
        let mut ez_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        assert_ne!(
            unsafe { ez_memcpy(ez_test.as_mut_ptr().cast(), str_.as_ptr().cast(), len) },
            null_mut(),
            "str or ez_test may be NULL"
        );
        let mut std_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        unsafe {
            memcpy(std_test.as_mut_ptr().cast(), str_.as_ptr().cast(), len);
        }
        assert!(
            std_test.eq(&ez_test),
            "str: {:?}, ez_test: {:?}, std_test{:?}",
            str_,
            unsafe { CStr::from_ptr(ez_test.as_ptr()) },
            unsafe { CStr::from_ptr(std_test.as_ptr()) }
        );
    }
}

#[test]
fn str_half_copy() {
    for str_ in test_str {
        let len = unsafe { strlen(str_.as_ptr()) } / 2;
        let size = len + 1;
        let mut ez_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        assert_ne!(
            unsafe { ez_memcpy(ez_test.as_mut_ptr().cast(), str_.as_ptr().cast(), len) },
            null_mut(),
            "str or ez_test may be NULL"
        );
        let mut std_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        unsafe {
            memcpy(std_test.as_mut_ptr().cast(), str_.as_ptr().cast(), len);
        }
        assert!(
            std_test.eq(&ez_test),
            "str: {:?}, ez_test: {:?}, std_test{:?}",
            str_,
            unsafe { CStr::from_ptr(ez_test.as_ptr()) },
            unsafe { CStr::from_ptr(std_test.as_ptr()) }
        );
    }
}

#[test]
fn u16_copy() {
    const N: usize = 2;
    for num in u16::MIN..=u16::MAX {
        let ez_test = unsafe {
            let mut n: u16 = 0;
            ez_memcpy((&raw mut n).cast(), (&raw const num).cast(), N);
            n
        };
        let std_test = unsafe {
            let mut n: u16 = 0;
            memcpy((&raw mut n).cast(), (&raw const num).cast(), N);
            n
        };
        assert_eq!(
            ez_test, std_test,
            "num: {num}, ez_test: {ez_test}, std_test: {std_test}"
        );
    }
}
