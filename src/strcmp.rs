// SPDX-License-Identifier: MIT
use crate::include::ez_strcmp_error_code_EZ_STRCMP_NULL as ESN;
use ::std::os::raw::{c_char, c_int};
use errno::{Errno, set_errno};
use libc::EINVAL;

#[unsafe(no_mangle)]
pub extern "C" fn ez_strcmp(str1: *const c_char, str2: *const c_char) -> c_int {
    if str1.is_null() || str2.is_null() {
        set_errno(Errno(EINVAL));
        return ESN as c_int;
    }
    return {
        let mut str1: *const u8 = str1.cast();
        let mut str2: *const u8 = str2.cast();
        unsafe {
            while (*str1 != b'\0' || *str2 != b'\0') && *str1 == *str2 {
                str1 = str1.add(1);
                str2 = str2.add(1);
            }
            *str1 as c_int - *str2 as c_int
        }
    };
}
