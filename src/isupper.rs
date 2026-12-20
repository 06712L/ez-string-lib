// SPDX-License-Identifier: MIT
use crate::c_char_and_u8::c_char_to_u8;
use ::std::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn ez_isupper(c: c_char) -> bool {
    matches!(c_char_to_u8(c), b'A'..=b'Z')
}
