// SPDX-License-Identifier: MIT
use crate::{c_char_and_u8::c_char_to_u8, ez_str::ez_strlen};
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::{ffi::c_char, ptr::null_mut};
use std::ptr::null;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strrchr(s: *const c_char, c: c_char) -> *mut c_char {
    if s.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    let c: u8 = c_char_to_u8(c);
    if c == b'\0' {
        return unsafe { s.cast_mut().add(ez_strlen(s)) };
    }
    unsafe {
        let mut s: *const u8 = s.cast();
        let mut last: *const u8 = null();
        loop {
            let sc: u8 = s.read();
            if sc == b'\0' {
                return last.cast_mut().cast();
            } else if sc == c {
                last = s;
            }
            s = s.add(1);
        }
    }
}
