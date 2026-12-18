// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::std::{
    ffi::c_char,
    ptr::null_mut,
};
use libc::EINVAL;
use STRQERESULTS::{EQ, NE, HAYSTACKEND};


#[unsafe(no_mangle)]
pub extern "C" fn ez_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    let mut haystack: *const u8 = haystack.cast();
    let needle: *const u8 = needle.cast();
    if haystack == needle || unsafe { needle.read() } == b'\0' {
        return haystack.cast_mut().cast();
    }
    if unsafe {haystack.read()} == b'\0' {
        return null_mut();
    }
    // PERF: Switch to two_way
    unsafe {
        loop {
            let result = streq(haystack, needle);
            match result {
                EQ => return haystack.cast_mut().cast(),
                NE => haystack = haystack.add(1),
                HAYSTACKEND => return null_mut()
            }
        }
    }
}

enum STRQERESULTS {
    EQ,
    NE,
    HAYSTACKEND
}
fn streq(haystack: *const u8, needle: *const u8) -> STRQERESULTS {
    unsafe {
        let mut haystack: *const u8 = haystack.cast();
        let mut needle: *const u8 = needle.cast();
        loop {
            let n = needle.read();
            let h = haystack.read();
            if n == b'\0' {
                return EQ;
            }
            if h == b'\0' {
                return HAYSTACKEND;
            }
            if n != h {
                return NE;
            }
            haystack = haystack.add(1);
            needle = needle.add(1);
        }
    }
}
