use ::std::ffi::c_char;
use crate::ez_str::ez_isupper as isupper;

const lower_upper_diff: c_char = (b'a' - b'A').cast_signed();

#[unsafe(no_mangle)]
pub extern "C" fn ez_tolower(c: c_char) -> c_char {
    if unsafe { isupper(c) } {
        c + lower_upper_diff
    }
    else {
        c
    }
}
