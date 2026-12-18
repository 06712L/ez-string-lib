// SPDX-License-Identifier: MIT
use ::errno::{Errno, errno, set_errno};
use ::libc::{EINVAL, strstr};
use ::std::ptr::{null, null_mut};
use ez_string_lib::ez_str::ez_strstr;
mod test_lib;
use test_lib::test_str;

test_errno!(all_null, ez_strstr(null(), null()), null_mut(), EINVAL);

test_errno!(
    haystack_null,
    ez_strstr(null(), test_str[0].as_ptr()),
    null_mut(),
    EINVAL
);

test_errno!(
    needle_null,
    ez_strstr(test_str[0].as_ptr(), null()),
    null_mut(),
    EINVAL
);

test_errno!(
    haystack_null_char,
    ez_strstr(test_str[23].as_ptr(), test_str[0].as_ptr()),
    null_mut(),
    0
);

test_errno!(
    needle_null_char,
    ez_strstr(test_str[0].as_ptr(), test_str[23].as_ptr()),
    test_str[0].as_ptr().cast_mut(),
    0
);

test_errno!(
    haystack_eq_needle,
    ez_strstr(test_str[0].as_ptr(), test_str[0].as_ptr()),
    test_str[0].as_ptr().cast_mut(),
    0
);

#[test]
fn str_substr_a_char() {
    for haystack in test_str {
        for c in 0..=255 {
            let c: char = char::from_u32(c).unwrap();
            set_errno(Errno(0));
            let mut needle = String::new();
            needle.push(c);
            let ez_test = unsafe { ez_strstr(haystack.as_ptr(), needle.as_ptr().cast()) };
            assert_eq!(errno(), Errno(0), "str may be NULL");
            let std_test = unsafe { strstr(haystack.as_ptr(), needle.as_ptr().cast()) };
            assert_eq!(
                ez_test,
                std_test,
                "haystack: {:?}\nhaystack addr: {:p}\nc: {}",
                haystack,
                haystack.as_ptr(),
                c
            );
        }
    }
}

#[test]
fn str_substr_a_str() {
    for haystack in test_str {
        for needle in test_str {
            set_errno(Errno(0));
            let ez_test = unsafe { ez_strstr(haystack.as_ptr(), needle.as_ptr()) };
            assert_eq!(errno(), Errno(0), "haystack or needle may be NULL");
            let std_test = unsafe { strstr(haystack.as_ptr(), needle.as_ptr()) };
            assert_eq!(
                ez_test,
                std_test,
                "haystack: {:?}\nhaystack addr: {:p}\nneedle: {:?}",
                haystack,
                haystack.as_ptr(),
                needle
            );
        }
    }
}
