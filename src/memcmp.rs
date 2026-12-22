// SPDX-License-Identifier: MIT
use crate::ez_str::ez_memcmp_error_code_EZ_MEMCMP_NULL as EMN;
use ::errno::{Errno, set_errno};
use ::libc::EINVAL;
use ::std::ffi::{c_int, c_void};

#[unsafe(no_mangle)]
pub extern "C" fn ez_memcmp(mem1: *const c_void, mem2: *const c_void, n: usize) -> c_int {
    if mem1.is_null() || mem2.is_null() {
        set_errno(Errno(EINVAL));
        return EMN as c_int;
    }
    if n == 0 {
        return 0;
    }
    let mut mem1: *const u8 = mem1.cast();
    let mut mem2: *const u8 = mem2.cast();
    unsafe {
        for _ in 0..n {
            let m1 = mem1.read() as i16;
            let m2 = mem2.read() as i16;
            if m1 != m2 {
                return (m1 - m2) as c_int;
            }
            mem1 = mem1.add(1);
            mem2 = mem2.add(1);
        }
        0
    }
}
