// SPDX-License-Identifier: MIT
use crate::{ez_str::ez_isupper as isupper, lower_upper_diff::lower_upper_diff};
use ::std::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn ez_tolower(c: c_char) -> c_char {
    if unsafe { isupper(c) } {
        c + lower_upper_diff
    } else {
        c
    }
}
