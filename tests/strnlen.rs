// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::ez_string_lib::ez_str::ez_strnlen;
use ::libc::{EINVAL, strnlen};
mod test_lib;
use test_lib::test_str;

test_errno!(
    str_null,
    ez_strnlen(std::ptr::null(), 5),
    usize::MAX - 1,
    EINVAL
);

test_errno!(maxlen_zero, ez_strnlen(test_str[0].as_ptr(), 0), 0, 0);

#[test]
fn str_maxlen_0_to_255() {
    for str_ in test_lib::test_str {
        for maxlen in 0..=255 {
            set_errno(Errno(0));
            let ez_test = unsafe { ez_strnlen(str_.as_ptr() as *const i8, maxlen) };
            assert_eq!(errno(), Errno(0), "string may be NULL");
            let std_test = unsafe { strnlen(str_.as_ptr(), maxlen) };
            assert_eq!(
                ez_test, std_test,
                "ez_test: {ez_test}, std_test: {std_test}"
            );
        }
    }
}
