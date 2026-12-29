// SPDX-License-Identifier: MIT
use crate::{ez_str::ez_strnlen, strncpy::_strncpy};
use ::errno::{Errno, set_errno};
use ::libc::{EINVAL, ENOMEM, EOVERFLOW, malloc};
use ::std::{ffi::c_char, ptr::null_mut};

#[unsafe(no_mangle)]
pub extern "C" fn ez_strndup(str_: *mut c_char, mut n: usize) -> *mut c_char {
    if str_.is_null() {
        set_errno(Errno(EINVAL));
        return null_mut();
    }
    if n == 0 {
        return null_mut();
    }
    let result: *mut c_char = unsafe {
        let len = ez_strnlen(str_, n);
        n = if len < n { len } else { n };
        n = match n.checked_add(1) {
            Some(result) => result,
            None => {
                set_errno(Errno(EOVERFLOW));
                return null_mut();
            }
        };
        let ptr = malloc(n) as *mut c_char;
        if ptr.is_null() {
            set_errno(Errno(ENOMEM));
            return null_mut();
        }
        ptr
    };
    _strncpy(result, str_, n - 1)
}
