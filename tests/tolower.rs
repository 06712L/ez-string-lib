// SPDX-License-Identifier: MIT
use ::libc::tolower;
use ez_string_lib::ez_str::ez_tolower;
use std::ffi::{c_char, c_int};

#[test]
fn convert_char_to_lower() {
    for c in 0u8..=u8::MAX {
        unsafe {
            assert_eq!(
                ez_tolower(c as c_char).cast_unsigned() as c_int,
                tolower(c as c_int),
                "c: {c}"
            );
        }
    }
}
