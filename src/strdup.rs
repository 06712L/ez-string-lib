// SPDX-License-Identifier: MIT
use crate::{ez_str::ez_strlen, strcpy::_strcpy};
use ::errno::{Errno, set_errno};
use ::libc::{EINVAL, ENOMEM, EOVERFLOW, malloc};
use ::std::{ffi::c_char, ptr::null_mut};

#[unsafe(no_mangle)]
pub extern "C" fn ez_strdup(str_: *const c_char) -> *mut c_char {
    if str_.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    let result: *mut c_char = unsafe {
        let mut len = ez_strlen(str_);
        len = match len.checked_add(1) {
            Some(result) => result,
            None => {
                set_errno(Errno(EOVERFLOW));
                return null_mut();
            }
        };
        let ptr = malloc(len) as *mut c_char;
        if ptr.is_null() {
            set_errno(Errno(ENOMEM));
            return null_mut();
        }
        ptr
    };
    _strcpy(result, str_)
}
