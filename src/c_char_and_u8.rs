// SPDX-License-Identifier: MIT
use ::std::ffi::c_char;

#[inline(always)]
pub fn c_char_to_u8(c: c_char) -> u8 {
    c as u8
}
