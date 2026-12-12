// SPDX-License-Identifier: MIT
use ::libc::{EINVAL, strcpy, strlen};
use ::std::ffi::CStr;
use ::std::os::raw::c_char;
use ::std::ptr::{null, null_mut};
use ez_string_lib::include::ez_strcpy;
mod test_lib;
use test_lib::test_str;

test_errno!(all_null, ez_strcpy(null_mut(), null()), null_mut(), EINVAL);

test_errno!(
    target_null,
    ez_strcpy(null_mut(), test_str[0].as_ptr()),
    null_mut(),
    EINVAL
);

test_errno!(
    str_null,
    ez_strcpy(test_str[0].as_ptr() as *mut c_char, null()),
    null_mut(),
    EINVAL
);

#[test]
fn str_cpy() {
    for str_ in test_str {
        let size = unsafe { strlen(str_.as_ptr()) } + 1;
        let mut ez_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        assert_ne!(
            unsafe { ez_strcpy(ez_test.as_mut_ptr(), str_.as_ptr()) },
            null_mut(),
            "str or ez_test may be NULL"
        );
        let mut std_test: Box<[c_char]> = vec![0; size].into_boxed_slice();
        unsafe { strcpy(std_test.as_mut_ptr(), str_.as_ptr()) };
        assert!(
            std_test.eq(&ez_test),
            "str: {:?}\nez_test: {:?}\nstd_test{:?}",
            str_,
            unsafe { CStr::from_ptr(ez_test.as_ptr()) },
            unsafe { CStr::from_ptr(std_test.as_ptr()) }
        );
    }
}
