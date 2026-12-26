// SPDX-License-Identifier: MIT
use ::libc::isupper;
use ez_string_lib::ez_str::ez_isupper;
use std::ffi::c_int;

#[test]
fn char_whether_is_upper() {
    for c in 0..=u8::MAX {
        unsafe {
            assert_eq!(
                ez_isupper(c.cast_signed()),
                isupper(c as c_int) >= 1,
                "c: {c}"
            );
        }
    }
}
