// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::ffi::c_char;

const USIZE_MAX_M1: usize = usize::MAX - 1;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strnlen(str_: *const c_char, maxlen: usize) -> usize {
    if str_.is_null() {
        set_errno(Errno(EINVAL));
        return USIZE_MAX_M1;
    }
    if maxlen == 0 {
        return 0;
    }
    let mut str_: *const u8 = str_.cast();
    for len in 0..maxlen {
        unsafe {
            if str_.read() == b'\0' {
                return len;
            }
            str_ = str_.add(1);
        }
    }
    maxlen
}
