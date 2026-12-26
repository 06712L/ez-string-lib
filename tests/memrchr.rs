// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::libc::{EINVAL, memrchr};
use ::std::ptr::null_mut;
use ez_string_lib::ez_str::ez_memrchr;
use libc::strlen;
use std::ffi::{c_char, c_void};
mod test_lib;
use test_lib::test_str;

test_errno!(
    s_null,
    ez_memrchr(null_mut(), b'a'.cast_signed(), 67),
    null_mut(),
    EINVAL
);

test_errno!(
    n_zero,
    ez_memrchr(test_str[0].as_ptr().cast(), b'a'.cast_signed(), 0),
    null_mut(),
    EINVAL
);

#[test]
fn str_chr() {
    for s in test_str {
        for c in u8::MIN..=u8::MAX {
            let n = unsafe { max!(strlen(s.as_ptr()), 1) };
            set_errno(Errno(0));
            let ez_test = unsafe { ez_memrchr(s.as_ptr().cast(), c as c_char, n) };
            assert_ne!(errno(), Errno(EINVAL), "s may be NULL");
            let std_test = unsafe { memrchr(s.as_ptr().cast(), c.into(), n) };
            assert_eq!(
                ez_test, std_test,
                "s: {:?}\nc: {c}\nez_test: {:p}\nstd_test: {:p}",
                s, ez_test, std_test
            );
        }
    }
}

#[test]
fn u16_chr() {
    for s in u16::MIN..=u16::MAX {
        for c in u8::MIN..=u8::MAX {
            let s_p: *const c_void = (&raw const s).cast();
            let n = 2;
            set_errno(Errno(0));
            let ez_test = unsafe { ez_memrchr(s_p, c as c_char, n) };
            assert_ne!(errno(), Errno(EINVAL), "s may be NULL");
            let std_test = unsafe { memrchr(s_p, c.into(), n) };
            assert_eq!(
                ez_test, std_test,
                "s: {s}\nc: {c}\nez_test: {:p}\nstd_test: {:p}",
                ez_test, std_test
            );
        }
    }
}
