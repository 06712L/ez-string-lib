// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::ez_string_lib::include::ez_strlen;
use ::libc::{EINVAL, strlen};
mod test_lib;

test_errno!(
    str_null,
    ez_strlen(std::ptr::null()),
    usize::MAX - 1,
    EINVAL
);

#[test]
fn str_len() {
    for str_ in test_lib::test_str {
        set_errno(Errno(0));
        let ez_test = unsafe { ez_strlen(str_.as_ptr() as *const i8) };
        assert_eq!(errno(), Errno(0), "string may be NULL");
        let std_test = unsafe { strlen(str_.as_ptr()) };
        assert_eq!(
            ez_test, std_test,
            "ez_test: {ez_test}\nstd_test: {std_test}"
        );
    }
}
