// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::{
    ffi::{c_char, c_void},
    ptr::null_mut,
};

#[unsafe(no_mangle)]
pub extern "C" fn ez_memrchr(s: *const c_void, c: c_char, n: usize) -> *mut c_void {
    if s.is_null() || n == 0 {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    unsafe {
        let mut s: *const u8 = s.cast();
        s = s.add(n - 1);
        let c: u8 = c as u8;
        for _ in 0..n {
            if s.read() == c {
                return s.cast_mut().cast();
            }
            s = s.sub(1);
        }
        null_mut()
    }
}
