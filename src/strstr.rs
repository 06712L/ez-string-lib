// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::std::{
    ffi::c_char,
    ptr::{null, null_mut},
};
use libc::EINVAL;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    let mut haystack: *const u8 = haystack.cast();
    let mut needle: *const u8 = needle.cast();
    if haystack == needle || unsafe { needle.read() } == b'\0' {
        return haystack.cast_mut().cast();
    }
    todo!("ez_strstr() is waiting for lazy me to start working");
}

fn streq(haystack: *const c_char, needle: *const c_char) -> bool {
    unsafe {
        let mut haystack: *const u8 = haystack.cast();
        let mut needle: *const u8 = needle.cast();
        loop {
            let n = needle.read();
            if n != haystack.read() {
                return false;
            }
            if n == b'\0' {
                return true;
            }
            haystack = haystack.add(1);
            needle = needle.add(1);
        }
    }
}
