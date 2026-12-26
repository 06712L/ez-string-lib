// SPDX-License-Identifier: MIT
use ::libc::islower;
use ez_string_lib::ez_str::ez_islower;
use std::ffi::c_int;

#[test]
fn char_whether_is_lower() {
    for c in 0..=u8::MAX {
        unsafe {
            assert_eq!(
                ez_islower(c.cast_signed()),
                islower(c as c_int) >= 1,
                "c: {c}"
            );
        }
    }
}
