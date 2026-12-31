// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::{ffi::c_void, ptr::null_mut};

#[unsafe(no_mangle)]
pub extern "C" fn ez_memcpy(target: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
    if target.is_null() || src.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    if n == 0 || target.cast_const() == src {
        return target;
    }
    unsafe {
        for i in 0..n {
            target
                .add(i)
                .cast::<u8>()
                .write(src.add(i).cast::<u8>().read());
        }
    }
    target
}
