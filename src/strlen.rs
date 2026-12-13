// SPDX-License-Identifier: MIT
use ::errno::{Errno, set_errno};
use ::std::os::raw::c_char;

const size_max_m1: usize = usize::MAX - 1;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strlen(str_: *const c_char) -> usize {
    if str_.is_null() {
        set_errno(Errno(libc::EINVAL));
        return size_max_m1;
    }
    unsafe {
        let mut ptr: *const u8 = str_.cast();
        let mut len: usize = 0;
        while ptr.read() != '\0' as u8 {
            len += 1;
            ptr = ptr.add(1);
        }
        len
    }
}
