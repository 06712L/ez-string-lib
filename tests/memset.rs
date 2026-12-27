// SPDX-License-Identifier: MIT
use ::libc::{EINVAL, memset, strcmp};
use ::std::{ffi::c_char, ptr::null_mut};
use ez_string_lib::ez_str::ez_memset;
mod test_lib;
use test_lib::test_str;

test_errno!(s_null, ez_memset(null_mut(), 67, 5), null_mut(), EINVAL);

test_errno!(
    n_zero,
    ez_memset(test_str[0].as_ptr().cast_mut().cast(), 67, 0),
    test_str[0].as_ptr().cast_mut().cast(),
    0
);

#[test]
fn arr_64_set() {
    const SIZE: usize = 64;
    for c in u8::MIN..=u8::MAX {
        let c = c as c_char;
        let mut ez_test = Vec::with_capacity(SIZE);
        unsafe {
            ez_memset(ez_test.as_mut_ptr(), c, SIZE);
        }
        let mut std_test = Vec::with_capacity(SIZE);
        unsafe {
            memset(std_test.as_mut_ptr(), c.into(), SIZE);
        }
        assert!(
            unsafe { strcmp(ez_test.as_ptr().cast(), std_test.as_ptr().cast()) } == 0,
            "c: {c}, ez_test: {:?}, std_test: {:?}",
            ez_test,
            std_test
        );
    }
}
