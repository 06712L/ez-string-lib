// SPDX-License-Identifier: MIT
use crate::{ez_str::ez_islower as islower, lower_upper_diff::lower_upper_diff};
use ::std::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn ez_toupper(c: c_char) -> c_char {
    if unsafe { islower(c) } {
        c - lower_upper_diff
    } else {
        c
    }
}
