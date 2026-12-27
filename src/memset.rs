// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::{
    ffi::{c_char, c_void},
    ptr::null_mut,
};

#[unsafe(no_mangle)]
pub extern "C" fn ez_memset(s: *mut c_void, c: c_char, n: usize) -> *const c_void {
    if s.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    if n == 0 {
        return s;
    }
    unsafe {
        let mut s: *mut u8 = s.cast();
        let c = c as u8;
        for _ in 0..n {
            s.write(c);
            s = s.add(1);
        }
    }
    s
}
