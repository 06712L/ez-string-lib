// SPDX-License-Identifier: MIT
use ::std::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn ez_islower(c: c_char) -> bool {
    matches!(c.cast_unsigned(), b'a'..=b'z')
}
