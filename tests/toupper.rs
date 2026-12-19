// SPDX-License-Identifier: MIT
use ::libc::toupper;
use ez_string_lib::ez_str::ez_toupper;
use std::ffi::{c_char, c_int};

#[test]
fn convert_char_to_upper() {
    for c in 0u8..=u8::MAX {
        unsafe {
            assert_eq!(
                ez_toupper(c as c_char).cast_unsigned() as c_int,
                toupper(c as c_int),
                "c: {c}"
            );
        }
    }
}
