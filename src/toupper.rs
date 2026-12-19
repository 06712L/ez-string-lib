// SPDX-License-Identifier: MIT
use crate::ez_str::ez_islower as islower;
use ::std::ffi::c_char;

const lower_upper_diff: c_char = (b'a' - b'A').cast_signed();

#[unsafe(no_mangle)]
pub extern "C" fn ez_toupper(c: c_char) -> c_char {
    if unsafe { islower(c) } {
        c - lower_upper_diff
    } else {
        c
    }
}
