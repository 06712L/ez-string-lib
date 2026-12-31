// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::std::ffi::c_char;

const USIZE_MAX_M1: usize = usize::MAX - 1;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strlen(str_: *const c_char) -> usize {
    if str_.is_null() {
        set_errno(Errno(libc::EINVAL));
        return USIZE_MAX_M1;
    }
    unsafe {
        if str_.cast::<u8>().read() == b'\0' {
            return 0;
        }
        let mut ptr: *const u8 = str_.cast();
        let mut len: usize = 0;
        while ptr.read() != b'\0' {
            len += 1;
            ptr = ptr.add(1);
        }
        len
    }
}
