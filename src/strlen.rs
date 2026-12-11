// SPDX-License-Identifier: MIT
use errno::{Errno, set_errno};

const size_max_m1: usize = usize::MAX - 1;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strlen(str_: *const ::std::os::raw::c_char) -> usize {
    if str_.is_null() {
        set_errno(Errno(libc::EINVAL));
        return size_max_m1;
    }
    let mut ptr: *const u8 = str_ as *const u8;
    let mut len: usize = 0;
    while unsafe { *ptr } != '\0' as u8 {
        match len.checked_add(1) {
            Some(_) => {
                len += 1;
            }
            None => {
                set_errno(Errno(libc::EOVERFLOW));
                return size_max_m1;
            }
        }
        unsafe {
        ptr = ptr.add(1);
        }
    }
    len
}
