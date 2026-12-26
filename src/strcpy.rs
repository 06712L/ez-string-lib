// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::ffi::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strcpy(target: *mut c_char, str_: *const c_char) -> *mut c_char {
    if target.is_null() || str_.is_null() {
        set_errno(Errno(EINVAL));
        return ::std::ptr::null_mut();
    }
    _strcpy(target, str_)
}

#[inline]
pub fn _strcpy(target: *mut c_char, str_: *const c_char) -> *mut c_char {
    unsafe {
        let mut str_: *const u8 = str_.cast();
        let mut target: *mut u8 = target.cast(); 
        while str_.read() != b'\0' {
            target.write(str_.read());
            str_ = str_.add(1);
            target = target.add(1);
        }
        target.write(b'\0');
    }
    target as *mut c_char
}
