// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::ez_string_lib::ez_str::{ez_memcmp, ez_memcmp_error_code_EZ_MEMCMP_NULL};
use ::libc::{EINVAL, memcmp, strlen};
use ::std::{
    ffi::{c_int, c_void},
    ptr::null,
};
mod test_lib;
use test_lib::test_str;

const EMN: c_int = ez_memcmp_error_code_EZ_MEMCMP_NULL as c_int;

test_errno!(
    all_null,
    ez_memcmp(null(), null(), 67),
    EMN as c_int,
    EINVAL
);

test_errno!(
    mem1_null,
    ez_memcmp(null(), test_str[0].as_ptr().cast(), 1),
    EMN,
    EINVAL
);

test_errno!(
    mem2_null,
    ez_memcmp(test_str[0].as_ptr().cast(), null(), 1),
    EMN,
    EINVAL
);

#[test]
fn str_eq() {
    for str_ in test_str {
        let str_: *const c_void = str_.as_ptr().cast();
        let size = unsafe { strlen(str_.cast()) };
        set_errno(Errno(0));
        let ez_test = sign!(unsafe { ez_memcmp(str_, str_, size) });
        assert_eq!(errno(), Errno(0), "string may be NULL");
        let std_test = sign!(unsafe { memcmp(str_, str_, size) });
        assert_eq!(
            ez_test, std_test,
            "ez_test: {ez_test}\nstd_test: {std_test}"
        );
    }
}

#[test]
fn str_diff() {
    for str1 in test_str {
        let str1_p: *const c_void = str1.as_ptr().cast();
        for str2 in test_str {
            if str1.eq(str2) {
                continue;
            }
            let str2_p: *const c_void = str2.as_ptr().cast();
            let size = unsafe { min!(strlen(str1_p.cast()), strlen(str2_p.cast())) };
            set_errno(Errno(0));
            let ez_test = sign!(unsafe { ez_memcmp(str1_p, str2_p, size) });
            assert_eq!(errno(), Errno(0), "Either string may be NULL");
            let std_test = sign!(unsafe { memcmp(str1_p, str2_p, size) });
            assert_eq!(
                ez_test, std_test,
                "ez_test: {ez_test}\nstd_test: {std_test}"
            );
        }
    }
}

const WIDTH: usize = 2;

#[test]
fn u16_eq() {
    for i in u16::MIN..=u16::MAX {
        let i: *const c_void = (&raw const i).cast();
        set_errno(Errno(0));
        let ez_test = sign!(unsafe { ez_memcmp(i, i, WIDTH) });
        assert_eq!(errno(), Errno(0), "either ptr may be NULL");
        let std_test = sign!(unsafe { memcmp(i, i, WIDTH) });
        assert_eq!(
            ez_test,
            std_test,
            "i: {}\nez_test: {ez_test}\nstd_test: {std_test}",
            unsafe { (i as *const u16).read() }
        );
    }
}

#[test]
fn u16_diff() {
    for i in u16::MIN..=u16::MAX {
        for j in u16::MIN..=0x1ff {
            if i == j {
                continue;
            }
            let i: *const c_void = (&raw const i).cast();
            let j: *const c_void = (&raw const j).cast();
            set_errno(Errno(0));
            let ez_test = sign!(unsafe { ez_memcmp(i, j, WIDTH) });
            assert_eq!(errno(), Errno(0), "either ptr may be NULL");
            let std_test = sign!(unsafe { memcmp(i, j, WIDTH) });
            assert_eq!(
                ez_test,
                std_test,
                "i: {}\nj: {}\nez_test: {ez_test}\nstd_test: {std_test}",
                unsafe { (i as *const u16).read() },
                unsafe { (j as *const u16).read() }
            );
        }
    }
}
