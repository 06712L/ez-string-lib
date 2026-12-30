// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::{ffi::c_char, ptr::null_mut};

#[unsafe(no_mangle)]
pub extern "C" fn ez_strncpy(target: *mut c_char, str_: *const c_char, n: usize) -> *mut c_char {
    if target.is_null() || str_.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    if n == 0 || target as *const c_char == str_ {
        return target;
    }
    _strncpy(target, str_, n)
}

pub fn _strncpy(target: *mut c_char, str_: *const c_char, n: usize) -> *mut c_char {
    unsafe {
        let mut target: *mut u8 = target.cast();
        let mut str_: *const u8 = str_.cast();
        for _ in 0..n {
            let c = str_.read();
            if c == b'\0' {
                break;
            }
            target.write(c);
            target = target.add(1);
            str_ = str_.add(1);
        }
        target.write(b'\0');
    }
    target
}
