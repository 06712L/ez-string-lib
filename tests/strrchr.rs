// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::libc::{EINVAL, strrchr};
use ::std::ptr::null_mut;
use ez_string_lib::include::ez_strrchr;
mod test_lib;
use test_lib::test_str;

test_errno!(
    s_null,
    ez_strrchr(null_mut(), b'a'.cast_signed()),
    null_mut(),
    EINVAL
);

#[test]
fn str_rchr() {
    for s in test_str {
        for c in -128..=127 {
            set_errno(Errno(0));
            let ez_test = unsafe { ez_strrchr(s.as_ptr(), c) };
            assert_ne!(errno(), Errno(EINVAL), "s may be NULL");
            let std_test = unsafe { strrchr(s.as_ptr(), c.try_into().unwrap()) };
            assert_eq!(
                ez_test, std_test,
                "s: {:?}\nc: {c}\nez_test: {:p}\nstd_test: {:p}",
                s, ez_test, std_test
            );
        }
    }
}
