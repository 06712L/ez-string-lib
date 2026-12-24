// SPDX-License-Identifier: MIT
use ::std::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn ez_isupper(c: c_char) -> bool {
    matches!(c as u8, b'A'..=b'Z')
}
